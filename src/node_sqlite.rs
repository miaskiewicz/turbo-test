//! The engine behind `node:sqlite` (`DatabaseSync` / `StatementSync`): bundled SQLite through
//! rusqlite. `node_sqlite.js` speaks to it with one JSON request per call and gets one JSON
//! response (`call`); the V8 binding is `node_sqlite_native.rs`. Connections live in a
//! thread-local table (one worker thread per V8 isolate) until `close()` or `reset()`.
//!
//! Value cells cross the boundary losslessly: JSON `null`, strings and finite numbers are
//! themselves; integers, blobs and non-finite reals are tagged objects (`{"int": "…"}`,
//! `{"blob": "<base64>"}`, `{"real": "…"}`). JavaScript numbers are always sent as `{"real"}`
//! so that no float is rounded by a JSON parser.

use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::{
    config::DbConfig,
    fallible_iterator::FallibleIterator,
    types::{Value, ValueRef},
    Batch, Connection, OpenFlags, Row, Rows, Statement,
};
use serde_json::{json, Value as Json};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::CStr;
use std::mem::ManuallyDrop;
use std::ptr::NonNull;
use std::time::Duration;

/// 2^53 - 1: the largest integer a JavaScript number holds exactly.
const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// Everything this thread holds open. One value, so the drop order is defined: fields drop in
/// declaration order, hence the cursors always go before the connections they borrow.
struct Registry {
    cursors: RefCell<HashMap<u32, Cursor>>,
    // Boxed: an open cursor's statement points at its connection, which must not move.
    databases: RefCell<HashMap<u32, Box<Connection>>>,
    next_cursor: Cell<u32>,
    next_database: Cell<u32>,
}

thread_local! {
    static REGISTRY: Registry = Registry {
        cursors: RefCell::new(HashMap::new()),
        databases: RefCell::new(HashMap::new()),
        next_cursor: Cell::new(1),
        next_database: Cell::new(1),
    };
}

/// The next id after `next` that `in_use` does not hold, so a wrapped counter never replaces a
/// live entry (dropping a connection that cursors still borrow).
fn fresh_id(next: &Cell<u32>, in_use: impl Fn(u32) -> bool) -> u32 {
    loop {
        let id = next.get();
        next.set(id.wrapping_add(1).max(1));
        if !in_use(id) {
            return id;
        }
    }
}

/// Close every connection this thread still holds (cursors first: they borrow the connection).
pub fn reset() {
    REGISTRY.with(|registry| {
        registry.cursors.borrow_mut().clear();
        registry.databases.borrow_mut().clear();
    });
}

/// A statement being stepped one row at a time by `iterate()`.
///
/// `rows` borrows `statement`, which borrows its connection in `Registry::databases`; both
/// borrows are extended to `'static` in `open_cursor`. The statement is owned through a raw
/// pointer (`Box::into_raw`) so that nothing retags it after `rows` borrowed it, and `Drop`
/// drops `rows` first and frees the statement second.
struct Cursor {
    rows: ManuallyDrop<Rows<'static>>,
    statement: NonNull<Statement<'static>>,
    database: u32,
    big_ints: bool,
    /// The error a step failed with: Node steps again and fails the same way until `return()`.
    failure: Option<Fault>,
}

impl Drop for Cursor {
    fn drop(&mut self) {
        // SAFETY: `rows` is dropped exactly once, here, before the statement it borrows is freed;
        // `statement` came from `Box::into_raw` in `open_cursor` and is freed exactly once, here.
        unsafe {
            ManuallyDrop::drop(&mut self.rows);
            drop(Box::from_raw(self.statement.as_ptr()));
        }
    }
}

#[derive(Clone)]
/// An error as Node throws it: the JavaScript class, its `code` and message, and for a SQLite
/// failure its `errcode` / `errstr`.
struct Fault {
    class: &'static str,
    code: &'static str,
    message: String,
    sqlite: Option<(i32, String)>,
}

impl Fault {
    fn new(class: &'static str, code: &'static str, message: impl Into<String>) -> Fault {
        Fault {
            class,
            code,
            message: message.into(),
            sqlite: None,
        }
    }

    fn state(message: impl Into<String>) -> Fault {
        Fault::new("Error", "ERR_INVALID_STATE", message)
    }

    fn to_json(&self) -> Json {
        let mut fault = json!({"type": self.class, "code": self.code, "message": self.message});
        if let Some((errcode, errstr)) = &self.sqlite {
            fault["errcode"] = json!(errcode);
            fault["errstr"] = json!(errstr);
        }
        fault
    }
}

/// `sqlite3_errstr`: the generic text of a result code (Node's `errstr`).
fn error_string(code: i32) -> String {
    // SAFETY: sqlite3_errstr returns a pointer to a static, NUL-terminated string for any code.
    let text = unsafe { CStr::from_ptr(rusqlite::ffi::sqlite3_errstr(code)) };
    text.to_string_lossy().into_owned()
}

impl From<rusqlite::Error> for Fault {
    fn from(error: rusqlite::Error) -> Fault {
        let (code, message) = match &error {
            rusqlite::Error::SqliteFailure(failure, message) => (
                failure.extended_code,
                message.clone().unwrap_or_else(|| error.to_string()),
            ),
            // a prepare failure: `msg` is SQLite's own text, without the SQL and offset
            rusqlite::Error::SqlInputError { error, msg, .. } => (error.extended_code, msg.clone()),
            other => (rusqlite::ffi::SQLITE_ERROR, other.to_string()),
        };
        Fault {
            sqlite: Some((code, error_string(code))),
            ..Fault::new("Error", "ERR_SQLITE_ERROR", message)
        }
    }
}

fn text<'a>(request: &'a Json, key: &str) -> &'a str {
    request[key].as_str().unwrap_or("")
}

fn flag(request: &Json, key: &str) -> bool {
    request[key].as_bool().unwrap_or(false)
}

fn items<'a>(request: &'a Json, key: &str) -> &'a [Json] {
    request[key].as_array().map_or(&[], Vec::as_slice)
}

fn not_open() -> Fault {
    Fault::state("database is not open")
}

fn with_database<T>(
    request: &Json,
    work: impl FnOnce(&Connection) -> Result<T, Fault>,
) -> Result<T, Fault> {
    let id = request["id"].as_u64().unwrap_or(0) as u32;
    REGISTRY.with(|registry| match registry.databases.borrow().get(&id) {
        Some(database) => work(database),
        None => Err(not_open()),
    })
}

fn open_flags(read_only: bool) -> OpenFlags {
    let mode = if read_only {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    } else {
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE
    };
    mode | OpenFlags::SQLITE_OPEN_NO_MUTEX
}

fn configure(database: &Connection, request: &Json) -> Result<(), Fault> {
    // rusqlite waits 5 s on a locked database by default; Node waits only when asked to.
    let timeout = request["timeout"].as_u64().unwrap_or(0);
    database.busy_timeout(Duration::from_millis(timeout))?;
    database.set_db_config(
        DbConfig::SQLITE_DBCONFIG_ENABLE_FKEY,
        flag(request, "foreignKeys"),
    )?;
    let double_quotes = flag(request, "doubleQuotes");
    database.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, double_quotes)?;
    database.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, double_quotes)?;
    Ok(())
}

/// rusqlite appends the path to "unable to open database file"; Node reports SQLite's text.
fn open_fault(error: rusqlite::Error, location: &str) -> Fault {
    let mut fault = Fault::from(error);
    let suffix = format!(": {location}");
    if let Some(message) = fault.message.strip_suffix(&suffix).map(str::to_string) {
        fault.message = message;
    }
    fault
}

fn open(request: &Json) -> Result<Json, Fault> {
    let flags = open_flags(flag(request, "readOnly"));
    let location = text(request, "location");
    let database = Connection::open_with_flags(location, flags)
        .map_err(|error| open_fault(error, location))?;
    configure(&database, request)?;
    let id = REGISTRY.with(|registry| {
        let id = fresh_id(&registry.next_database, |id| {
            registry.databases.borrow().contains_key(&id)
        });
        registry
            .databases
            .borrow_mut()
            .insert(id, Box::new(database));
        id
    });
    Ok(json!(id))
}

fn close(request: &Json) -> Result<Json, Fault> {
    let id = request["id"].as_u64().unwrap_or(0) as u32;
    let closed = REGISTRY.with(|registry| {
        let mut cursors = registry.cursors.borrow_mut();
        cursors.retain(|_, cursor| cursor.database != id);
        registry.databases.borrow_mut().remove(&id)
    });
    closed.map(|_| Json::Null).ok_or_else(not_open)
}

fn exec(request: &Json) -> Result<Json, Fault> {
    with_database(request, |database| {
        database.execute_batch(text(request, "sql"))?;
        Ok(Json::Null)
    })
}

/// The first statement of `sql`, as Node prepares it: text after it is ignored.
fn first_statement<'a>(database: &'a Connection, sql: &str) -> Result<Statement<'a>, Fault> {
    let first = Batch::new(database, sql).next()?;
    first.ok_or_else(|| {
        Fault::new(
            "TypeError",
            "ERR_INVALID_ARG_VALUE",
            "The SQL query contains no statements.",
        )
    })
}

fn prepare(request: &Json) -> Result<Json, Fault> {
    with_database(request, |database| {
        let statement = first_statement(database, text(request, "sql"))?;
        Ok(json!({"expanded": statement.expanded_sql()}))
    })
}

fn in_transaction(request: &Json) -> Result<Json, Fault> {
    with_database(request, |database| Ok(json!(!database.is_autocommit())))
}

fn columns(request: &Json) -> Result<Json, Fault> {
    with_database(request, |database| {
        let statement = first_statement(database, text(request, "sql"))?;
        let types = statement.columns();
        let described = statement.columns_with_metadata();
        let columns = described.iter().zip(&types).map(|(column, declared)| {
            json!({
                "column": column.origin_name(),
                "database": column.database_name(),
                "name": column.name(),
                "table": column.table_name(),
                "type": declared.decl_type(),
            })
        });
        Ok(Json::Array(columns.collect()))
    })
}

fn unbindable(index: usize) -> Fault {
    Fault::new(
        "TypeError",
        "ERR_INVALID_ARG_TYPE",
        format!("Provided value cannot be bound to SQLite parameter {index}."),
    )
}

fn parse_integer(digits: &str) -> Result<Value, Fault> {
    digits.parse::<i64>().map(Value::Integer).map_err(|_| {
        Fault::new(
            "TypeError",
            "ERR_INVALID_ARG_VALUE",
            "BigInt value is too large to bind.",
        )
    })
}

/// The SQLite value for one encoded JavaScript argument, bound to parameter `index`.
fn to_value(cell: &Json, index: usize) -> Result<Value, Fault> {
    let tagged = cell.as_object().and_then(|object| object.iter().next());
    match (cell, tagged) {
        (Json::Null, _) => Ok(Value::Null),
        (Json::String(string), _) => Ok(Value::Text(string.clone())),
        (_, Some((tag, digits))) => tagged_value(tag, digits.as_str().unwrap_or(""), index),
        _ => Err(unbindable(index)),
    }
}

fn tagged_value(tag: &str, digits: &str, index: usize) -> Result<Value, Fault> {
    match tag {
        "int" => parse_integer(digits),
        "real" => digits
            .parse::<f64>()
            .map(Value::Real)
            .map_err(|_| unbindable(index)),
        "blob" => STANDARD
            .decode(digits)
            .map(Value::Blob)
            .map_err(|_| unbindable(index)),
        _ => Err(unbindable(index)),
    }
}

fn bind_value(statement: &mut Statement<'_>, index: usize, cell: &Json) -> Result<(), Fault> {
    statement.raw_bind_parameter(index, to_value(cell, index)?)?;
    Ok(())
}

/// The parameter's name, unless it is anonymous: `?` has none, and `?NNN` is positional too.
fn parameter_name<'a>(statement: &'a Statement<'_>, index: usize) -> Option<&'a str> {
    statement
        .parameter_name(index)
        .filter(|name| !name.starts_with('?'))
}

/// Node's "bare" names: each named parameter without its prefix character.
fn bare_names(statement: &Statement<'_>) -> Result<HashMap<String, usize>, Fault> {
    let mut names = HashMap::new();
    for index in 1..=statement.parameter_count() {
        let Some(full) = parameter_name(statement, index) else {
            continue;
        };
        let bare: String = full.chars().skip(1).collect();
        if let Some(earlier) = names.insert(bare.clone(), index) {
            let first = parameter_name(statement, earlier).unwrap_or("");
            return Err(Fault::state(format!(
                "Cannot create bare named parameter '{bare}' because of conflicting names '{first}' and '{full}'."
            )));
        }
    }
    Ok(names)
}

/// The index a named key binds to: the key as written, else (when allowed) without its prefix.
fn named_index(
    statement: &Statement<'_>,
    key: &str,
    bare: &mut Option<HashMap<String, usize>>,
    allow_bare: bool,
) -> Result<Option<usize>, Fault> {
    if let Some(index) = statement.parameter_index(key)? {
        return Ok(Some(index));
    }
    if !allow_bare {
        return Ok(None);
    }
    if bare.is_none() {
        *bare = Some(bare_names(statement)?);
    }
    Ok(bare.as_ref().and_then(|names| names.get(key)).copied())
}

fn bind_named(statement: &mut Statement<'_>, request: &Json) -> Result<(), Fault> {
    let mut bare = None;
    for pair in items(request, "named") {
        let key = pair[0].as_str().unwrap_or("");
        let index = named_index(statement, key, &mut bare, flag(request, "bare"))?;
        match index {
            Some(index) => bind_value(statement, index, &pair[1])?,
            None if flag(request, "unknown") => {}
            None => return Err(Fault::state(format!("Unknown named parameter '{key}'"))),
        }
    }
    Ok(())
}

/// Anonymous values fill the parameters that have no name, in order.
fn bind_positional(statement: &mut Statement<'_>, request: &Json) -> Result<(), Fault> {
    let mut index = 1;
    for cell in items(request, "positional") {
        while parameter_name(statement, index).is_some() {
            index += 1;
        }
        bind_value(statement, index, cell)?;
        index += 1;
    }
    Ok(())
}

fn out_of_range(value: i64) -> Fault {
    Fault::new(
        "RangeError",
        "ERR_OUT_OF_RANGE",
        format!("Value is too large to be represented as a JavaScript number: {value}"),
    )
}

fn integer_cell(value: i64, big_ints: bool) -> Result<Json, Fault> {
    if big_ints {
        return Ok(json!({"int": value.to_string()}));
    }
    if value.unsigned_abs() > MAX_SAFE_INTEGER {
        return Err(out_of_range(value));
    }
    Ok(json!(value))
}

fn real_cell(value: f64) -> Json {
    match serde_json::Number::from_f64(value) {
        Some(number) => Json::Number(number),
        None if value > 0.0 => json!({"real": "Infinity"}),
        None => json!({"real": "-Infinity"}),
    }
}

fn cell(value: ValueRef<'_>, big_ints: bool) -> Result<Json, Fault> {
    match value {
        ValueRef::Null => Ok(Json::Null),
        ValueRef::Integer(integer) => integer_cell(integer, big_ints),
        ValueRef::Real(real) => Ok(real_cell(real)),
        ValueRef::Text(bytes) => Ok(json!(String::from_utf8_lossy(bytes))),
        ValueRef::Blob(bytes) => Ok(json!({"blob": STANDARD.encode(bytes)})),
    }
}

fn read_row(row: &Row<'_>, big_ints: bool) -> Result<Json, Fault> {
    let cells = (0..row.as_ref().column_count())
        .map(|column| cell(row.get_ref(column)?, big_ints))
        .collect::<Result<Vec<_>, Fault>>()?;
    Ok(Json::Array(cells))
}

/// Step the statement: `get` stops after the first row, `run` reads none, `all` keeps every row.
fn step(statement: &mut Statement<'_>, request: &Json) -> Result<Vec<Json>, Fault> {
    let operation = text(request, "op");
    let mut kept = Vec::new();
    let mut rows = statement.raw_query();
    while let Some(row) = rows.next()? {
        if operation != "run" {
            kept.push(read_row(row, flag(request, "bigints"))?);
        }
        if operation == "get" {
            break;
        }
    }
    Ok(kept)
}

/// `run`, `get` and `all`: bind, step, and report the rows with the connection's counters.
fn column_names(statement: &Statement<'_>) -> Vec<String> {
    let names = statement.column_names();
    names.into_iter().map(String::from).collect()
}

fn bind_all(statement: &mut Statement<'_>, request: &Json) -> Result<(), Fault> {
    bind_named(statement, request)?;
    bind_positional(statement, request)
}

fn query(request: &Json) -> Result<Json, Fault> {
    with_database(request, |database| {
        let mut statement = first_statement(database, text(request, "sql"))?;
        bind_all(&mut statement, request)?;
        let expanded = statement.expanded_sql();
        let names = column_names(&statement);
        let rows = step(&mut statement, request)?;
        drop(statement);
        Ok(json!({
            "expanded": expanded,
            "columns": names,
            "rows": rows,
            "changes": database.changes().to_string(),
            "rowid": database.last_insert_rowid().to_string(),
        }))
    })
}

fn open_cursor(statement: Statement<'_>, database: u32, big_ints: bool) -> Cursor {
    let statement = NonNull::from(Box::leak(Box::new(statement))).cast::<Statement<'static>>();
    // SAFETY: the statement is heap-allocated and owned through `statement` alone (freed in
    // `Cursor::drop`), so it neither moves nor is retagged while `rows` borrows it. The extended
    // lifetimes never outlive their referents: a cursor lives only in `Registry::cursors`, its
    // connection is boxed in `Registry::databases`, `close` and `reset` drop every cursor before
    // the connection, and `Registry` declares `cursors` before `databases`, so thread teardown
    // drops them in that order too. `Cursor::drop` drops `rows` before freeing the statement.
    let rows = unsafe { (*statement.as_ptr()).raw_query() };
    Cursor {
        rows: ManuallyDrop::new(rows),
        statement,
        database,
        big_ints,
        failure: None,
    }
}

/// `iterate`: bind the statement and keep it, unstepped, behind a cursor id.
fn iterate(request: &Json) -> Result<Json, Fault> {
    let database = request["id"].as_u64().unwrap_or(0) as u32;
    with_database(request, |connection| {
        let mut statement = first_statement(connection, text(request, "sql"))?;
        bind_all(&mut statement, request)?;
        let (expanded, columns) = (statement.expanded_sql(), column_names(&statement));
        let cursor = open_cursor(statement, database, flag(request, "bigints"));
        let id = REGISTRY.with(|registry| {
            let id = fresh_id(&registry.next_cursor, |id| {
                registry.cursors.borrow().contains_key(&id)
            });
            registry.cursors.borrow_mut().insert(id, cursor);
            id
        });
        Ok(json!({"cursor": id, "expanded": expanded, "columns": columns}))
    })
}

fn step_cursor(cursor: &mut Cursor) -> Result<Option<Json>, Fault> {
    let big_ints = cursor.big_ints;
    match cursor.rows.next()? {
        Some(row) => Ok(Some(read_row(row, big_ints)?)),
        None => Ok(None),
    }
}

/// `next`: one more row, `{"done": true}` (the cursor is then gone), or the error of a failed step
/// (the cursor stays, and fails the same way again).
fn next(request: &Json) -> Result<Json, Fault> {
    let id = request["cursor"].as_u64().unwrap_or(0) as u32;
    REGISTRY.with(|registry| {
        let mut cursors = registry.cursors.borrow_mut();
        let cursor = cursors.get_mut(&id).ok_or_else(not_open)?;
        let stepped = match &cursor.failure {
            Some(failure) => Err(failure.clone()),
            None => step_cursor(cursor),
        };
        if let Err(failure) = &stepped {
            cursor.failure = Some(failure.clone());
        }
        if matches!(stepped, Ok(None)) {
            cursors.remove(&id);
        }
        Ok(match stepped? {
            Some(row) => json!({"row": row}),
            None => json!({"done": true}),
        })
    })
}

/// `finish`: drop a cursor, which resets its statement.
fn finish(request: &Json) -> Result<Json, Fault> {
    let id = request["cursor"].as_u64().unwrap_or(0) as u32;
    REGISTRY.with(|registry| registry.cursors.borrow_mut().remove(&id));
    Ok(Json::Null)
}

type Operation = fn(&Json) -> Result<Json, Fault>;

const OPERATIONS: &[(&str, Operation)] = &[
    ("open", open),
    ("close", close),
    ("exec", exec),
    ("prepare", prepare),
    ("transaction", in_transaction),
    ("columns", columns),
    ("run", query),
    ("get", query),
    ("all", query),
    ("iterate", iterate),
    ("next", next),
    ("finish", finish),
];

fn dispatch(request: &Json) -> Result<Json, Fault> {
    let operation = text(request, "op");
    match OPERATIONS.iter().find(|(name, _)| *name == operation) {
        Some((_, handler)) => handler(request),
        None => Err(Fault::state(format!(
            "unknown sqlite operation '{operation}'"
        ))),
    }
}

/// One request in, one response out: `{"ok": …}` or `{"error": {type, code, message, …}}`.
pub fn call(request: &str) -> String {
    let outcome = serde_json::from_str::<Json>(request)
        .map_err(|error| Fault::state(error.to_string()))
        .and_then(|parsed| dispatch(&parsed));
    match outcome {
        Ok(value) => json!({"ok": value}),
        Err(fault) => json!({"error": fault.to_json()}),
    }
    .to_string()
}

#[cfg(test)]
#[path = "node_sqlite_tests.rs"]
mod tests;
