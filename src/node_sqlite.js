// node:sqlite (Node 22 LTS API: DatabaseSync, StatementSync, constants), over the engine in
// node_sqlite.rs. Every call is one JSON request and one JSON response (`__ttSqlite`).
const __sqlite = (() => {
  const OPTION_DEFAULTS = {
    open: true,
    readOnly: false,
    enableForeignKeyConstraints: true,
    enableDoubleQuotedStringLiterals: false,
    allowExtension: false,
    readBigInts: false,
    returnArrays: false,
    allowBareNamedParameters: true,
    allowUnknownNamedParameters: false,
  };
  const UNBINDABLE = { unbindable: true };
  const CONSTRUCT = Symbol('construct');
  const states = new WeakMap();

  function fail(type, code, message) {
    throw makeError({ type, code, message });
  }
  function makeError({ type, code, message, errcode, errstr }) {
    const error = new globalThis[type](message);
    error.code = code;
    if (errcode !== undefined) Object.assign(error, { errcode, errstr });
    return error;
  }
  function nativeCall(request) {
    const reply = JSON.parse(globalThis.__ttSqlite(JSON.stringify(request)));
    if (reply.error) throw makeError(reply.error);
    return reply.ok;
  }
  // Booleans and ArrayBuffers bind from Node 24.21 / 26.8, `undefined` from Node 26.10; Node 22
  // refuses them all. `--node-features` is read at each use (turbo-test#453).
  const nodeAtLeast = (version) => (globalThis.__ttNodeFeatures || 22) >= version;
  const invalidState = (message) => fail('Error', 'ERR_INVALID_STATE', message);
  const argumentType = (message) => fail('TypeError', 'ERR_INVALID_ARG_TYPE', message);

  // ---- JavaScript values to the engine's cells, and back ----
  function blobCell(buffer, offset, length) {
    return { blob: globalThis.Buffer.from(buffer, offset, length).toString('base64') };
  }
  function encodeObject(value) {
    if (value === null) return null;
    if (ArrayBuffer.isView(value)) return blobCell(value.buffer, value.byteOffset, value.byteLength);
    if (nodeAtLeast(24) && value instanceof ArrayBuffer) return blobCell(value, 0, value.byteLength);
    return UNBINDABLE;
  }
  const ENCODERS = {
    number: (value) => ({ real: Object.is(value, -0) ? '-0' : String(value) }),
    bigint: (value) => ({ int: String(value) }),
    string: (value) => value,
    boolean: (value) => (nodeAtLeast(24) ? { int: value ? '1' : '0' } : UNBINDABLE),
    undefined: () => (nodeAtLeast(26) ? null : UNBINDABLE),
    object: encodeObject,
  };
  const encode = (value) => (ENCODERS[typeof value] || (() => UNBINDABLE))(value);

  const REVIVERS = {
    int: BigInt,
    real: Number,
    blob: (base64) => Uint8Array.from(globalThis.Buffer.from(base64, 'base64')),
  };
  function revive(cell) {
    if (cell === null || typeof cell !== 'object') return cell;
    const [[tag, text]] = Object.entries(cell);
    return REVIVERS[tag](text);
  }
  function shapeRow(columns, cells, asArray) {
    const values = cells.map(revive);
    if (asArray) return values;
    const row = Object.create(null);
    columns.forEach((name, index) => { row[name] = values[index]; });
    return row;
  }

  // The first argument is the named-parameter object unless it is a value that binds as a blob.
  function isNamedObject(value) {
    if (value === null || typeof value !== 'object' || ArrayBuffer.isView(value)) return false;
    return !(nodeAtLeast(24) && value instanceof ArrayBuffer);
  }
  function splitArguments(args) {
    if (!isNamedObject(args[0])) return { named: [], positional: args.map(encode) };
    const named = Object.keys(args[0]).map((key) => [key, encode(args[0][key])]);
    return { named, positional: args.slice(1).map(encode) };
  }

  // ---- DatabaseSync options and arguments ----
  function booleanOption(options, key) {
    const value = options[key];
    if (value === undefined) return OPTION_DEFAULTS[key];
    if (typeof value !== 'boolean') argumentType(`The "options.${key}" argument must be a boolean.`);
    return value;
  }
  function timeoutOption(options) {
    if (options.timeout === undefined) return 0;
    if (!Number.isInteger(options.timeout)) argumentType('The "options.timeout" argument must be an integer.');
    return options.timeout;
  }
  // Like Node, an `options` that is passed at all must be an object, `undefined` included.
  function readOptions(passed, options) {
    if (passed && (options === null || typeof options !== 'object')) {
      argumentType('The "options" argument must be an object.');
    }
    const source = passed ? options : {};
    const settings = { timeout: timeoutOption(source) };
    for (const key of Object.keys(OPTION_DEFAULTS)) settings[key] = booleanOption(source, key);
    return settings;
  }
  function locationOf(path) {
    let text = null;
    if (typeof path === 'string') text = path;
    else if (path instanceof URL) text = globalThis.__fileURLToPath(path);
    else if (ArrayBuffer.isView(path)) text = globalThis.Buffer.from(path.buffer, path.byteOffset, path.byteLength).toString();
    if (text === null || text.includes('\0')) {
      argumentType('The "path" argument must be a string, Uint8Array, or URL without null bytes.');
    }
    return text;
  }
  function requireSql(sql) {
    if (typeof sql !== 'string') argumentType('The "sql" argument must be a string.');
  }
  function requireBoolean(value, name) {
    if (typeof value !== 'boolean') argumentType(`The "${name}" argument must be a boolean.`);
    return value;
  }
  function openState(database, message = 'database is not open') {
    const state = states.get(database);
    if (!state.id) invalidState(message);
    return state;
  }

  class StatementSync {
    #database;
    #sql;
    #expanded;
    #flags;

    constructor(token, database, sql, expanded) {
      if (token !== CONSTRUCT) fail('Error', 'ERR_ILLEGAL_CONSTRUCTOR', 'Illegal constructor');
      const { readBigInts, returnArrays, allowBareNamedParameters, allowUnknownNamedParameters } = states.get(database);
      this.#database = database;
      this.#sql = sql;
      this.#expanded = expanded;
      this.#flags = { readBigInts, returnArrays, allowBareNamedParameters, allowUnknownNamedParameters };
    }
    #execute(op, args) {
      const { id } = openState(this.#database, 'statement has been finalized');
      const flags = this.#flags;
      const reply = nativeCall({
        op, id, sql: this.#sql, ...splitArguments(args),
        bare: flags.allowBareNamedParameters, unknown: flags.allowUnknownNamedParameters, bigints: flags.readBigInts,
      });
      this.#expanded = reply.expanded;
      return reply;
    }
    #counter(text) {
      return this.#flags.readBigInts ? BigInt(text) : Number(text);
    }
    get sourceSQL() {
      openState(this.#database, 'statement has been finalized');
      return this.#sql;
    }
    get expandedSQL() {
      openState(this.#database, 'statement has been finalized');
      return this.#expanded;
    }
    setAllowBareNamedParameters(enabled) {
      this.#flags.allowBareNamedParameters = requireBoolean(enabled, 'allowBareNamedParameters');
    }
    setAllowUnknownNamedParameters(enabled) {
      this.#flags.allowUnknownNamedParameters = requireBoolean(enabled, 'allowUnknownNamedParameters');
    }
    setReadBigInts(enabled) {
      this.#flags.readBigInts = requireBoolean(enabled, 'readBigInts');
    }
    setReturnArrays(enabled) {
      this.#flags.returnArrays = requireBoolean(enabled, 'returnArrays');
    }
    columns() {
      const { id } = openState(this.#database, 'statement has been finalized');
      return nativeCall({ op: 'columns', id, sql: this.#sql }).map((column) => Object.assign(Object.create(null), {
        column: column.column, database: column.database, name: column.name, table: column.table, type: column.type,
      }));
    }
    run(...args) {
      const reply = this.#execute('run', args);
      return { changes: this.#counter(reply.changes), lastInsertRowid: this.#counter(reply.rowid) };
    }
    get(...args) {
      const { columns, rows } = this.#execute('get', args);
      return rows.length ? shapeRow(columns, rows[0], this.#flags.returnArrays) : undefined;
    }
    all(...args) {
      const { columns, rows } = this.#execute('all', args);
      return rows.map((cells) => shapeRow(columns, cells, this.#flags.returnArrays));
    }
    iterate(...args) {
      const { cursor, columns } = this.#execute('iterate', args);
      return new StatementSyncIterator(CONSTRUCT, this.#database, cursor, columns, this.#flags.returnArrays);
    }
  }

  // Node's iterator results have no prototype.
  const iteratorResult = (value, done) => Object.assign(Object.create(null), { done, value });
  // Rows are stepped one `next()` at a time; the engine keeps the statement behind `cursor`.
  const IteratorBase = globalThis.Iterator || Object;
  class StatementSyncIterator extends IteratorBase {
    #database;
    #cursor;
    #columns;
    #asArray;
    #finished = false;

    constructor(token, database, cursor, columns, asArray) {
      super();
      if (token !== CONSTRUCT) fail('Error', 'ERR_ILLEGAL_CONSTRUCTOR', 'Illegal constructor');
      this.#database = database;
      this.#cursor = cursor;
      this.#columns = columns;
      this.#asArray = asArray;
    }
    next() {
      openState(this.#database, 'statement has been finalized');
      if (this.#finished) return iteratorResult(null, true);
      // A failed step leaves the iterator active: the next call fails the same way.
      const reply = nativeCall({ op: 'next', cursor: this.#cursor });
      this.#finished = Boolean(reply.done);
      if (reply.done) return iteratorResult(null, true);
      return iteratorResult(shapeRow(this.#columns, reply.row, this.#asArray), false);
    }
    return() {
      openState(this.#database, 'statement has been finalized');
      if (!this.#finished) nativeCall({ op: 'finish', cursor: this.#cursor });
      this.#finished = true;
      return iteratorResult(null, true);
    }
    [Symbol.iterator]() {
      return this;
    }
  }

  class DatabaseSync {
    constructor(path, options) {
      const location = locationOf(path);
      const settings = readOptions(arguments.length > 1, options);
      states.set(this, { id: 0, location, ...settings });
      if (settings.open) this.open();
    }
    get isOpen() {
      return states.get(this).id !== 0;
    }
    get isTransaction() {
      return nativeCall({ op: 'transaction', id: openState(this).id });
    }
    location() {
      const { location } = openState(this);
      return location === ':memory:' ? null : location;
    }
    open() {
      const state = states.get(this);
      if (state.id) invalidState('database is already open');
      state.id = nativeCall({
        op: 'open', location: state.location, readOnly: state.readOnly, timeout: state.timeout,
        foreignKeys: state.enableForeignKeyConstraints, doubleQuotes: state.enableDoubleQuotedStringLiterals,
      });
    }
    close() {
      const state = openState(this);
      nativeCall({ op: 'close', id: state.id });
      state.id = 0;
    }
    exec(sql) {
      const { id } = openState(this);
      requireSql(sql);
      nativeCall({ op: 'exec', id, sql });
    }
    prepare(sql) {
      const { id } = openState(this);
      requireSql(sql);
      const { expanded } = nativeCall({ op: 'prepare', id, sql });
      return new StatementSync(CONSTRUCT, this, sql, expanded);
    }
    [Symbol.dispose]() {
      if (states.get(this).id) this.close();
    }
  }

  const constants = {
    SQLITE_CHANGESET_OMIT: 0,
    SQLITE_CHANGESET_REPLACE: 1,
    SQLITE_CHANGESET_ABORT: 2,
    SQLITE_CHANGESET_DATA: 1,
    SQLITE_CHANGESET_NOTFOUND: 2,
    SQLITE_CHANGESET_CONFLICT: 3,
    SQLITE_CHANGESET_CONSTRAINT: 4,
    SQLITE_CHANGESET_FOREIGN_KEY: 5,
  };
  return { DatabaseSync, StatementSync, constants };
})();
// What `require('node:sqlite')` returns: Node prints its ExperimentalWarning on each load,
// here once per file (a file's loads share one `__loop.gen`).
const __sqliteWarned = { generation: -1 };
function __sqliteLoad() {
  if (__sqliteWarned.generation !== __loop.gen) {
    __sqliteWarned.generation = __loop.gen;
    process.emitWarning('SQLite is an experimental feature and might change at any time', 'ExperimentalWarning');
  }
  return __sqlite;
}
