use super::*;

fn send(request: Json) -> Json {
    serde_json::from_str(&call(&request.to_string())).unwrap()
}

fn open_memory() -> u64 {
    open_with(json!({}))
}

fn open_with(options: Json) -> u64 {
    let mut request = json!({"op": "open", "location": ":memory:", "foreignKeys": true});
    for (key, value) in options.as_object().unwrap() {
        request[key] = value.clone();
    }
    send(request)["ok"].as_u64().unwrap()
}

fn exec_ok(id: u64, sql: &str) {
    let reply = send(json!({"op": "exec", "id": id, "sql": sql}));
    assert_eq!(reply, json!({"ok": null}), "{sql}");
}

fn real(value: &str) -> Json {
    json!({"real": value})
}

fn statement(op: &str, id: u64, sql: &str, extra: Json) -> Json {
    let mut request = json!({"op": op, "id": id, "sql": sql, "bare": true});
    for (key, value) in extra.as_object().unwrap() {
        request[key] = value.clone();
    }
    send(request)
}

fn error_of(reply: &Json) -> (&str, &str, &str) {
    let error = &reply["error"];
    (
        error["type"].as_str().unwrap(),
        error["code"].as_str().unwrap(),
        error["message"].as_str().unwrap(),
    )
}

#[test]
fn rows_round_trip_with_column_names_and_every_value_type() {
    let id = open_memory();
    exec_ok(
        id,
        "CREATE TABLE t(a INTEGER PRIMARY KEY, b TEXT, c BLOB, d REAL)",
    );
    let inserted = statement(
        "run",
        id,
        "INSERT INTO t VALUES (?, ?, ?, ?)",
        json!({"positional": [real("1"), "héllo", {"blob": "AQID"}, real("1.5")]}),
    );
    assert_eq!(inserted["ok"]["changes"], "1");
    assert_eq!(inserted["ok"]["rowid"], "1");
    assert_eq!(inserted["ok"]["rows"], json!([]));
    let all = statement("all", id, "SELECT * FROM t", json!({}));
    assert_eq!(all["ok"]["columns"], json!(["a", "b", "c", "d"]));
    assert_eq!(
        all["ok"]["rows"],
        json!([[1, "héllo", {"blob": "AQID"}, 1.5]])
    );
}

#[test]
fn null_and_empty_blob_and_non_finite_reals_survive() {
    let id = open_memory();
    let reply = statement(
        "get",
        id,
        "SELECT ? a, ? b, ? c, ? d",
        json!({"positional": [null, {"blob": ""}, real("Infinity"), real("-Infinity")]}),
    );
    assert_eq!(
        reply["ok"]["rows"],
        json!([[null, {"blob": ""}, {"real": "Infinity"}, {"real": "-Infinity"}]])
    );
}

#[test]
fn numbers_are_bound_as_reals_and_nan_becomes_null() {
    let id = open_memory();
    let typed = statement(
        "get",
        id,
        "SELECT typeof(?)",
        json!({"positional": [real("1")]}),
    );
    assert_eq!(typed["ok"]["rows"], json!([["real"]]));
    let nan = statement(
        "get",
        id,
        "SELECT ? + 0",
        json!({"positional": [real("NaN")]}),
    );
    assert_eq!(nan["ok"]["rows"], json!([[null]]));
}

#[test]
fn integers_beyond_two_to_the_53_need_big_ints() {
    let id = open_memory();
    let sql = "SELECT 9007199254740993 AS big";
    let plain = statement("get", id, sql, json!({}));
    assert_eq!(
        error_of(&plain),
        (
            "RangeError",
            "ERR_OUT_OF_RANGE",
            "Value is too large to be represented as a JavaScript number: 9007199254740993"
        )
    );
    let wide = statement("get", id, sql, json!({"bigints": true}));
    assert_eq!(wide["ok"]["rows"], json!([[{"int": "9007199254740993"}]]));
    let small = statement("get", id, "SELECT 7", json!({"bigints": true}));
    assert_eq!(small["ok"]["rows"], json!([[{"int": "7"}]]));
    let negative = statement("get", id, "SELECT -9007199254740993", json!({}));
    assert_eq!(error_of(&negative).1, "ERR_OUT_OF_RANGE");
    let edge = statement("get", id, "SELECT 9007199254740991", json!({}));
    assert_eq!(edge["ok"]["rows"], json!([[9007199254740991_i64]]));
}

#[test]
fn big_int_parameters_bind_exactly_and_reject_overflow() {
    let id = open_memory();
    let max = statement(
        "get",
        id,
        "SELECT ?",
        json!({"positional": [{"int": "9223372036854775807"}], "bigints": true}),
    );
    assert_eq!(max["ok"]["rows"], json!([[{"int": "9223372036854775807"}]]));
    let over = statement(
        "get",
        id,
        "SELECT ?",
        json!({"positional": [{"int": "9223372036854775808"}]}),
    );
    assert_eq!(
        error_of(&over),
        (
            "TypeError",
            "ERR_INVALID_ARG_VALUE",
            "BigInt value is too large to bind."
        )
    );
}

#[test]
fn unbindable_values_name_their_parameter() {
    let id = open_memory();
    for value in [
        json!(true),
        json!(1.5),
        json!([1]),
        json!({"nope": "x"}),
        json!({}),
    ] {
        let reply = statement(
            "run",
            id,
            "SELECT ?, ?",
            json!({"positional": [null, value]}),
        );
        assert_eq!(
            error_of(&reply),
            (
                "TypeError",
                "ERR_INVALID_ARG_TYPE",
                "Provided value cannot be bound to SQLite parameter 2."
            )
        );
    }
    let bad_real = statement("run", id, "SELECT ?", json!({"positional": [real("abc")]}));
    assert_eq!(error_of(&bad_real).1, "ERR_INVALID_ARG_TYPE");
    let bad_blob = statement(
        "run",
        id,
        "SELECT ?",
        json!({"positional": [{"blob": "!!"}]}),
    );
    assert_eq!(error_of(&bad_blob).1, "ERR_INVALID_ARG_TYPE");
    let bad_tag = statement("run", id, "SELECT ?", json!({"positional": [{"int": 5}]}));
    assert_eq!(error_of(&bad_tag).1, "ERR_INVALID_ARG_VALUE");
}

#[test]
fn named_parameters_bind_with_any_prefix_and_bare() {
    let id = open_memory();
    let sql = "SELECT :a AS a, @b AS b, $c AS c";
    let prefixed = statement(
        "get",
        id,
        sql,
        json!({"named": [[":a", real("1")], ["@b", "two"], ["$c", null]]}),
    );
    assert_eq!(prefixed["ok"]["rows"], json!([[1.0, "two", null]]));
    let bare = statement(
        "get",
        id,
        sql,
        json!({"named": [["a", real("1")], ["b", "two"], ["c", "three"]]}),
    );
    assert_eq!(bare["ok"]["rows"], json!([[1.0, "two", "three"]]));
    let strict = statement(
        "get",
        id,
        sql,
        json!({"named": [["a", real("1")]], "bare": false}),
    );
    assert_eq!(
        error_of(&strict),
        ("Error", "ERR_INVALID_STATE", "Unknown named parameter 'a'")
    );
}

#[test]
fn unknown_named_parameters_throw_unless_allowed() {
    let id = open_memory();
    let named = json!({"named": [[":a", real("1")], ["zzz", real("2")]]});
    let refused = statement("get", id, "SELECT :a", named.clone());
    assert_eq!(error_of(&refused).2, "Unknown named parameter 'zzz'");
    let mut allowed = named;
    allowed["unknown"] = json!(true);
    let reply = statement("get", id, "SELECT :a", allowed);
    assert_eq!(reply["ok"]["rows"], json!([[1.0]]));
}

#[test]
fn ambiguous_bare_names_are_refused() {
    let id = open_memory();
    let reply = statement(
        "get",
        id,
        "SELECT $k, @k",
        json!({"named": [["k", real("1")]]}),
    );
    assert_eq!(
        error_of(&reply).2,
        "Cannot create bare named parameter 'k' because of conflicting names '$k' and '@k'."
    );
    let exact = statement(
        "get",
        id,
        "SELECT $k, @k",
        json!({"named": [["$k", real("1")], ["@k", real("2")]]}),
    );
    assert_eq!(exact["ok"]["rows"], json!([[1.0, 2.0]]));
}

#[test]
fn positional_values_skip_named_parameters() {
    let id = open_memory();
    let reply = statement(
        "get",
        id,
        "SELECT ? AS a, :n AS n, ? AS b",
        json!({"named": [[":n", "named"]], "positional": ["first", "second"]}),
    );
    assert_eq!(reply["ok"]["rows"], json!([["first", "named", "second"]]));
}

#[test]
fn numbered_parameters_are_positional() {
    let id = open_memory();
    let reply = statement(
        "get",
        id,
        "SELECT ?2 AS b, ?1 AS a, ? AS c",
        json!({"positional": ["a", "b", "c"]}),
    );
    assert_eq!(reply["ok"]["rows"], json!([["b", "a", "c"]]));
}

#[test]
fn too_many_positional_values_are_a_sqlite_range_error() {
    let id = open_memory();
    let reply = statement("run", id, "SELECT ?", json!({"positional": ["a", "b"]}));
    let error = &reply["error"];
    assert_eq!(error["code"], "ERR_SQLITE_ERROR");
    assert_eq!(error["message"], "column index out of range");
    assert_eq!(error["errcode"], 25);
    assert_eq!(error["errstr"], "column index out of range");
}

#[test]
fn missing_values_bind_null() {
    let id = open_memory();
    let reply = statement("get", id, "SELECT ?, :n", json!({}));
    assert_eq!(reply["ok"]["rows"], json!([[null, null]]));
}

#[test]
fn constraint_failures_carry_the_extended_code() {
    let id = open_memory();
    exec_ok(id, "CREATE TABLE u(k TEXT UNIQUE)");
    let insert = "INSERT INTO u VALUES ('x')";
    assert_eq!(
        statement("run", id, insert, json!({}))["ok"]["changes"],
        "1"
    );
    let again = statement("run", id, insert, json!({}));
    assert_eq!(
        again["error"],
        json!({
            "type": "Error",
            "code": "ERR_SQLITE_ERROR",
            "message": "UNIQUE constraint failed: u.k",
            "errcode": 2067,
            "errstr": "constraint failed",
        })
    );
}

#[test]
fn syntax_errors_come_from_exec_and_prepare() {
    let id = open_memory();
    let exec = send(json!({"op": "exec", "id": id, "sql": "selec 1"}));
    assert_eq!(exec["error"]["message"], "near \"selec\": syntax error");
    assert_eq!(exec["error"]["errcode"], 1);
    assert_eq!(exec["error"]["errstr"], "SQL logic error");
    let prepare = send(json!({"op": "prepare", "id": id, "sql": "selec 1"}));
    assert_eq!(prepare["error"]["code"], "ERR_SQLITE_ERROR");
}

#[test]
fn prepare_reports_the_statement_with_unbound_values_as_null() {
    let id = open_memory();
    let reply = send(json!({"op": "prepare", "id": id, "sql": "SELECT ?, :n"}));
    assert_eq!(reply["ok"]["expanded"], "SELECT NULL, NULL");
}

#[test]
fn running_reports_the_expanded_sql_of_the_bound_values() {
    let id = open_memory();
    let reply = statement(
        "get",
        id,
        "SELECT ? a, :n b",
        json!({"positional": ["x"], "named": [[":n", real("2")]]}),
    );
    assert_eq!(reply["ok"]["expanded"], "SELECT 'x' a, 2.0 b");
}

#[test]
fn run_reports_changes_and_the_last_row_id() {
    let id = open_memory();
    exec_ok(id, "CREATE TABLE r(a); INSERT INTO r VALUES (1), (2), (3)");
    let update = statement("run", id, "UPDATE r SET a = a + 1 WHERE a > 1", json!({}));
    assert_eq!(update["ok"]["changes"], "2");
    assert_eq!(update["ok"]["rowid"], "3");
    let select = statement("run", id, "SELECT * FROM r", json!({}));
    assert_eq!(select["ok"]["rows"], json!([]), "run keeps no rows");
    assert_eq!(select["ok"]["changes"], "2", "a SELECT leaves the counters");
}

#[test]
fn get_stops_at_the_first_row_and_all_reads_every_row() {
    let id = open_memory();
    let sql = "SELECT 1 AS n UNION ALL SELECT 2 UNION ALL SELECT 3";
    let first = statement("get", id, sql, json!({}));
    assert_eq!(first["ok"]["rows"], json!([[1]]));
    let every = statement("all", id, sql, json!({}));
    assert_eq!(every["ok"]["rows"], json!([[1], [2], [3]]));
    let none = statement("get", id, "SELECT 1 WHERE 0", json!({}));
    assert_eq!(none["ok"]["rows"], json!([]));
    assert_eq!(none["ok"]["columns"], json!(["1"]));
}

#[test]
fn text_with_invalid_utf8_is_read_lossily() {
    let id = open_memory();
    let reply = statement("get", id, "SELECT CAST(x'ff41' AS TEXT)", json!({}));
    assert_eq!(reply["ok"]["rows"], json!([["\u{fffd}A"]]));
}

#[test]
fn execution_errors_surface_while_stepping() {
    let id = open_memory();
    let reply = statement("all", id, "SELECT abs(-9223372036854775807 - 1)", json!({}));
    assert_eq!(reply["error"]["message"], "integer overflow");
}

#[test]
fn foreign_keys_follow_the_option() {
    let schema = "CREATE TABLE p(id INTEGER PRIMARY KEY); \
                  CREATE TABLE c(p REFERENCES p(id)); INSERT INTO c VALUES (9)";
    let enforced = open_memory();
    let refused = send(json!({"op": "exec", "id": enforced, "sql": schema}));
    assert_eq!(refused["error"]["message"], "FOREIGN KEY constraint failed");
    let relaxed = open_with(json!({"foreignKeys": false}));
    exec_ok(relaxed, schema);
}

#[test]
fn double_quoted_strings_follow_the_option() {
    let strict = open_memory();
    let refused = statement("get", strict, "SELECT \"word\"", json!({}));
    assert!(refused["error"]["message"]
        .as_str()
        .unwrap()
        .contains("no such column"));
    let lenient = open_with(json!({"doubleQuotes": true}));
    let accepted = statement("get", lenient, "SELECT \"word\"", json!({}));
    assert_eq!(accepted["ok"]["rows"], json!([["word"]]));
}

#[test]
fn transactions_are_visible() {
    let id = open_memory();
    let state = || send(json!({"op": "transaction", "id": id}))["ok"].clone();
    assert_eq!(state(), json!(false));
    exec_ok(id, "BEGIN");
    assert_eq!(state(), json!(true));
    exec_ok(id, "COMMIT");
    assert_eq!(state(), json!(false));
}

#[test]
fn columns_describe_origin_and_declared_type() {
    let id = open_memory();
    exec_ok(id, "CREATE TABLE cols(a INTEGER, b TEXT)");
    let reply =
        send(json!({"op": "columns", "id": id, "sql": "SELECT a, b AS x, 1 + 1 AS y FROM cols"}));
    assert_eq!(
        reply["ok"],
        json!([
            {"column": "a", "database": "main", "name": "a", "table": "cols", "type": "INTEGER"},
            {"column": "b", "database": "main", "name": "x", "table": "cols", "type": "TEXT"},
            {"column": null, "database": null, "name": "y", "table": null, "type": null},
        ])
    );
}

#[test]
fn files_persist_across_connections_and_read_only_refuses_writes() {
    let path = std::env::temp_dir().join(format!("tt-sqlite-{}.db", std::process::id()));
    let location = path.to_str().unwrap();
    let writer = open_with(json!({"location": location}));
    exec_ok(writer, "CREATE TABLE f(a); INSERT INTO f VALUES (42)");
    assert_eq!(send(json!({"op": "close", "id": writer}))["ok"], Json::Null);
    let reader = open_with(json!({"location": location, "readOnly": true}));
    let read = statement("get", reader, "SELECT a FROM f", json!({}));
    assert_eq!(read["ok"]["rows"], json!([[42]]));
    let write = send(json!({"op": "exec", "id": reader, "sql": "INSERT INTO f VALUES (1)"}));
    assert_eq!(
        write["error"]["message"],
        "attempt to write a readonly database"
    );
    assert_eq!(write["error"]["errcode"], 8);
    assert_eq!(send(json!({"op": "close", "id": reader}))["ok"], Json::Null);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn opening_a_missing_file_read_only_fails() {
    let reply = send(json!({
        "op": "open", "location": "/nonexistent-dir/none.db", "readOnly": true
    }));
    assert_eq!(reply["error"]["message"], "unable to open database file");
    assert_eq!(reply["error"]["errcode"], 14);
}

#[test]
fn a_busy_timeout_applies_only_when_asked_for() {
    let path = std::env::temp_dir().join(format!("tt-sqlite-busy-{}.db", std::process::id()));
    let location = path.to_str().unwrap();
    let holder = open_with(json!({"location": location}));
    exec_ok(holder, "CREATE TABLE b(a); BEGIN EXCLUSIVE");
    let waiter = open_with(json!({"location": location, "timeout": 1}));
    let blocked = send(json!({"op": "exec", "id": waiter, "sql": "SELECT * FROM b"}));
    assert_eq!(blocked["error"]["message"], "database is locked");
    assert_eq!(blocked["error"]["errcode"], 5);
    for id in [waiter, holder] {
        assert_eq!(send(json!({"op": "close", "id": id}))["ok"], Json::Null);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn closed_and_unknown_databases_are_invalid_state() {
    let id = open_memory();
    assert_eq!(send(json!({"op": "close", "id": id}))["ok"], Json::Null);
    for request in [
        json!({"op": "close", "id": id}),
        json!({"op": "exec", "id": id, "sql": "SELECT 1"}),
        json!({"op": "all", "id": id, "sql": "SELECT 1"}),
        json!({"op": "exec", "sql": "SELECT 1"}),
    ] {
        let reply = send(request);
        assert_eq!(
            error_of(&reply),
            ("Error", "ERR_INVALID_STATE", "database is not open")
        );
    }
}

#[test]
fn reset_closes_every_connection() {
    let id = open_memory();
    reset();
    assert_eq!(
        error_of(&send(json!({"op": "exec", "id": id, "sql": "SELECT 1"}))).1,
        "ERR_INVALID_STATE"
    );
}

#[test]
fn malformed_and_unknown_requests_are_reported() {
    let garbage: Json = serde_json::from_str(&call("{")).unwrap();
    assert_eq!(garbage["error"]["code"], "ERR_INVALID_STATE");
    let unknown = send(json!({"op": "vacuum"}));
    assert_eq!(
        unknown["error"]["message"],
        "unknown sqlite operation 'vacuum'"
    );
}

#[test]
fn only_the_first_statement_is_prepared() {
    let id = open_memory();
    let reply = statement("all", id, "SELECT 1 AS a; SELECT 2 AS b", json!({}));
    assert_eq!(reply["ok"]["columns"], json!(["a"]));
    assert_eq!(reply["ok"]["rows"], json!([[1]]));
    let prepared = send(json!({"op": "prepare", "id": id, "sql": "-- note\nSELECT 3; garbage"}));
    assert_eq!(prepared["ok"]["expanded"], "-- note\nSELECT 3;");
}

#[test]
fn sql_without_a_statement_is_refused() {
    let id = open_memory();
    for sql in ["", "   ", "-- just a comment"] {
        for request in [
            json!({"op": "prepare", "id": id, "sql": sql}),
            json!({"op": "columns", "id": id, "sql": sql}),
            json!({"op": "all", "id": id, "sql": sql}),
        ] {
            assert_eq!(
                error_of(&send(request)),
                (
                    "TypeError",
                    "ERR_INVALID_ARG_VALUE",
                    "The SQL query contains no statements."
                ),
                "{sql:?}"
            );
        }
    }
}

#[test]
fn errors_without_a_sqlite_failure_are_still_sqlite_errors() {
    let reply = send(json!({"op": "open", "location": "a\u{0}b"}));
    assert_eq!(reply["error"]["code"], "ERR_SQLITE_ERROR");
    assert_eq!(reply["error"]["errcode"], 1);
    assert_eq!(reply["error"]["errstr"], "SQL logic error");
}

fn start(id: u64, sql: &str, extra: Json) -> Json {
    statement("iterate", id, sql, extra)["ok"].clone()
}

fn pull(cursor: &Json) -> Json {
    send(json!({"op": "next", "cursor": cursor}))
}

#[test]
fn a_cursor_steps_one_row_at_a_time_until_done() {
    let id = open_memory();
    let started = start(
        id,
        "SELECT ? AS n UNION ALL SELECT 2",
        json!({"positional": ["x"]}),
    );
    assert_eq!(started["columns"], json!(["n"]));
    assert_eq!(started["expanded"], "SELECT 'x' AS n UNION ALL SELECT 2");
    let cursor = &started["cursor"];
    assert_eq!(pull(cursor)["ok"], json!({"row": ["x"]}));
    assert_eq!(pull(cursor)["ok"], json!({"row": [2]}));
    assert_eq!(pull(cursor)["ok"], json!({"done": true}));
    assert_eq!(error_of(&pull(cursor)).1, "ERR_INVALID_STATE");
}

#[test]
fn a_cursor_reads_big_ints_when_asked_and_reports_step_errors() {
    let id = open_memory();
    let wide = start(id, "SELECT 9007199254740993", json!({"bigints": true}));
    assert_eq!(
        pull(&wide["cursor"])["ok"],
        json!({"row": [{"int": "9007199254740993"}]})
    );
    let narrow = start(id, "SELECT 9007199254740993", json!({}));
    let failed = pull(&narrow["cursor"]);
    assert_eq!(error_of(&failed).1, "ERR_OUT_OF_RANGE");
    assert_eq!(
        pull(&narrow["cursor"]),
        failed,
        "it fails the same way again"
    );
    let finished = send(json!({"op": "finish", "cursor": narrow["cursor"]}));
    assert_eq!(finished["ok"], Json::Null);
    assert_eq!(error_of(&pull(&narrow["cursor"])).1, "ERR_INVALID_STATE");
}

#[test]
fn binding_errors_surface_when_the_cursor_is_created() {
    let id = open_memory();
    let reply = statement(
        "iterate",
        id,
        "SELECT ?",
        json!({"positional": [{"nope": 1}]}),
    );
    assert_eq!(error_of(&reply).1, "ERR_INVALID_ARG_TYPE");
}

#[test]
fn an_open_cursor_holds_its_table_until_finished() {
    let id = open_memory();
    exec_ok(id, "CREATE TABLE held(a); INSERT INTO held VALUES (1), (2)");
    let started = start(id, "SELECT a FROM held", json!({}));
    assert_eq!(pull(&started["cursor"])["ok"], json!({"row": [1]}));
    let drop_sql = json!({"op": "exec", "id": id, "sql": "DROP TABLE held"});
    assert_eq!(
        send(drop_sql.clone())["error"]["message"],
        "database table is locked"
    );
    let finished = send(json!({"op": "finish", "cursor": started["cursor"]}));
    assert_eq!(finished["ok"], Json::Null);
    assert_eq!(send(drop_sql)["ok"], Json::Null);
    let again = send(json!({"op": "finish", "cursor": started["cursor"]}));
    assert_eq!(again["ok"], Json::Null, "finishing twice is harmless");
}

#[test]
fn closing_or_resetting_a_database_drops_its_cursors() {
    let first = open_memory();
    let second = open_memory();
    let on_first = start(first, "SELECT 1 UNION ALL SELECT 2", json!({}));
    let on_second = start(second, "SELECT 1 UNION ALL SELECT 2", json!({}));
    assert_eq!(send(json!({"op": "close", "id": first}))["ok"], Json::Null);
    assert_eq!(error_of(&pull(&on_first["cursor"])).1, "ERR_INVALID_STATE");
    assert_eq!(pull(&on_second["cursor"])["ok"], json!({"row": [1]}));
    reset();
    assert_eq!(error_of(&pull(&on_second["cursor"])).1, "ERR_INVALID_STATE");
}

#[test]
fn ids_that_wrap_around_skip_the_ones_in_use() {
    let first = open_memory();
    let cursor = start(first, "SELECT 1 UNION ALL SELECT 2", json!({}))["cursor"].clone();
    REGISTRY.with(|registry| {
        registry.next_database.set(first as u32);
        registry.next_cursor.set(cursor.as_u64().unwrap() as u32);
    });
    let second = open_memory();
    assert_ne!(second, first);
    let other = start(second, "SELECT 5", json!({}))["cursor"].clone();
    assert_ne!(other, cursor);
    assert_eq!(
        pull(&cursor)["ok"],
        json!({"row": [1]}),
        "the first cursor survives"
    );
    assert_eq!(pull(&other)["ok"], json!({"row": [5]}));
    REGISTRY.with(|registry| registry.next_database.set(u32::MAX));
    let last = open_memory();
    let wrapped = open_memory();
    assert_eq!(
        (last, wrapped),
        (u32::MAX as u64, 3),
        "0 is never an id, and 1 and 2 are taken"
    );
}
