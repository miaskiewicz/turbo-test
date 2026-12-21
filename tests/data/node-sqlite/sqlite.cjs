// node:sqlite (Node 22 LTS API). Also passes under `node --test`.
const testCase = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { DatabaseSync, StatementSync, constants } = require('node:sqlite');

const memory = (options) => (options ? new DatabaseSync(':memory:', options) : new DatabaseSync(':memory:'));
const thrown = (run) => {
  try {
    run();
  } catch (error) {
    return error;
  }
  throw new Error('expected a throw');
};
const plain = (value) => JSON.parse(JSON.stringify(value, (key, item) => (typeof item === 'bigint' ? `${item}n` : item)));

testCase('rows round trip through every value type', () => {
  const db = memory();
  db.exec('CREATE TABLE t(id INTEGER PRIMARY KEY, name TEXT, data BLOB, score REAL, note TEXT) STRICT');
  const insert = db.prepare('INSERT INTO t VALUES (?, ?, ?, ?, ?)');
  assert.deepEqual(insert.run(1, 'héllo 😀', new Uint8Array([0, 1, 255]), 1.5, null), { changes: 1, lastInsertRowid: 1 });
  assert.deepEqual(insert.run(2n, '', Buffer.from('bytes'), -0.25, 'x'), { changes: 1, lastInsertRowid: 2 });
  const rows = db.prepare('SELECT * FROM t ORDER BY id').all();
  assert.equal(rows.length, 2);
  assert.equal(Object.getPrototypeOf(rows[0]), null);
  assert.deepEqual(Object.keys(rows[0]), ['id', 'name', 'data', 'score', 'note']);
  assert.deepEqual({ ...rows[0] }, { id: 1, name: 'héllo 😀', data: new Uint8Array([0, 1, 255]), score: 1.5, note: null });
  assert.ok(rows[0].data instanceof Uint8Array);
  assert.equal(Buffer.isBuffer(rows[0].data), false);
  assert.equal(Buffer.from(rows[1].data).toString(), 'bytes');
  assert.equal(db.prepare('SELECT * FROM t WHERE id = ?').get(99), undefined);
  assert.deepEqual({ ...db.prepare('SELECT name FROM t').get() }, { name: 'héllo 😀' });
  assert.deepEqual(db.prepare('SELECT * FROM t WHERE 0').all(), []);
});

testCase('numbers bind as reals, bigints as integers, and the range limits hold', () => {
  const db = memory();
  const types = db.prepare('SELECT typeof(?) AS a, typeof(?) AS b, typeof(?) AS c, typeof(?) AS d, typeof(?) AS e');
  assert.deepEqual({ ...types.get(1, 'x', null, new Uint8Array(1), 2n) }, { a: 'real', b: 'text', c: 'null', d: 'blob', e: 'integer' });
  assert.deepEqual({ ...db.prepare('SELECT ? AS a, ? AS b').get(0.1 + 0.2, 5e-324) }, { a: 0.1 + 0.2, b: 5e-324 });
  assert.deepEqual({ ...db.prepare('SELECT ? AS a, ? AS b').get(Infinity, -Infinity) }, { a: Infinity, b: -Infinity });
  assert.equal(db.prepare('SELECT ? AS a').get(NaN).a, null);
  assert.ok(Object.is(db.prepare('SELECT ? AS v').get(-0).v, -0));
  const wide = db.prepare('SELECT 9007199254740993 AS big');
  const tooBig = thrown(() => wide.get());
  assert.equal(tooBig.code, 'ERR_OUT_OF_RANGE');
  assert.ok(tooBig instanceof RangeError);
  wide.setReadBigInts(true);
  assert.equal(wide.get().big, 9007199254740993n);
  assert.equal(db.prepare('SELECT 9007199254740991 AS safe').get().safe, 9007199254740991);
  const bound = db.prepare('SELECT ? AS v');
  bound.setReadBigInts(true);
  assert.equal(bound.get(2n ** 63n - 1n).v, 2n ** 63n - 1n);
  const overflow = thrown(() => bound.get(2n ** 63n));
  assert.equal(overflow.code, 'ERR_INVALID_ARG_VALUE');
  assert.ok(overflow instanceof TypeError);
});

testCase('readBigInts applies per database, per statement and to run()', () => {
  const db = memory({ readBigInts: true });
  db.exec('CREATE TABLE r(a)');
  const insert = db.prepare('INSERT INTO r VALUES (?)');
  assert.deepEqual(insert.run(5), { changes: 1n, lastInsertRowid: 1n });
  assert.equal(db.prepare('SELECT 7 AS n').get().n, 7n);
  const select = db.prepare('SELECT 7 AS n');
  select.setReadBigInts(false);
  assert.equal(select.get().n, 7);
  assert.deepEqual(memory().prepare('SELECT 1').run(), { changes: 0, lastInsertRowid: 0 });
});

testCase('binds positional and named parameters with every prefix, bare or not', () => {
  const db = memory();
  const named = db.prepare('SELECT :a AS a, @b AS b, $c AS c');
  assert.deepEqual({ ...named.get({ ':a': 1, '@b': 'two', $c: null }) }, { a: 1, b: 'two', c: null });
  assert.deepEqual({ ...named.get({ a: 1, b: 'two', c: Buffer.from('x') }) }, { a: 1, b: 'two', c: new Uint8Array([120]) });
  const mixed = db.prepare('SELECT ? AS first, :n AS n, ? AS second');
  assert.deepEqual({ ...mixed.get(1, 2) }, { first: 1, n: null, second: 2 });
  assert.deepEqual({ ...mixed.get({ n: 'named' }) }, { first: null, n: 'named', second: null });
  assert.deepEqual({ ...db.prepare('SELECT ?2 AS b, ?1 AS a').get('a', 'b') }, { b: 'b', a: 'a' });
  assert.deepEqual({ ...db.prepare('SELECT ? AS a').get() }, { a: null });
  const view = new DataView(new Uint8Array([7, 8]).buffer);
  assert.deepEqual(new Uint8Array(db.prepare('SELECT ? AS v').get(view).v), new Uint8Array([7, 8]));
  const slice = new Uint8Array([1, 2, 3, 4]).subarray(1, 3);
  assert.deepEqual(new Uint8Array(db.prepare('SELECT ? AS v').get(slice).v), new Uint8Array([2, 3]));
});

testCase('named parameter switches: bare names, unknown names, ambiguous names', () => {
  const db = memory();
  const strict = db.prepare('SELECT :a AS a');
  strict.setAllowBareNamedParameters(false);
  const missing = thrown(() => strict.get({ a: 1 }));
  assert.equal(missing.code, 'ERR_INVALID_STATE');
  assert.equal(missing.message, "Unknown named parameter 'a'");
  assert.equal(strict.get({ ':a': 1 }).a, 1);
  const unknown = db.prepare('SELECT :a AS a');
  assert.equal(thrown(() => unknown.get({ a: 1, z: 2 })).message, "Unknown named parameter 'z'");
  unknown.setAllowUnknownNamedParameters(true);
  assert.equal(unknown.get({ a: 1, z: 2 }).a, 1);
  const ambiguous = db.prepare('SELECT $k AS x, @k AS y');
  assert.equal(thrown(() => ambiguous.get({ k: 1 })).code, 'ERR_INVALID_STATE');
  assert.deepEqual({ ...ambiguous.get({ $k: 1, '@k': 2 }) }, { x: 1, y: 2 });
  assert.equal(thrown(() => strict.setAllowBareNamedParameters('yes')).code, 'ERR_INVALID_ARG_TYPE');
});

testCase('errors carry the codes Node gives them', () => {
  const db = memory();
  db.exec('CREATE TABLE u(k TEXT UNIQUE)');
  const insert = db.prepare('INSERT INTO u VALUES (?)');
  insert.run('x');
  const dup = thrown(() => insert.run('x'));
  assert.equal(dup.code, 'ERR_SQLITE_ERROR');
  assert.equal(dup.message, 'UNIQUE constraint failed: u.k');
  assert.equal(dup.errcode, 2067);
  assert.equal(dup.errstr, 'constraint failed');
  const syntax = thrown(() => db.exec('selec 1'));
  assert.deepEqual([syntax.code, syntax.errcode, syntax.errstr], ['ERR_SQLITE_ERROR', 1, 'SQL logic error']);
  assert.equal(syntax.message, 'near "selec": syntax error');
  assert.equal(thrown(() => db.prepare('selec 1')).code, 'ERR_SQLITE_ERROR');
  const range = thrown(() => db.prepare('SELECT ?').get(1, 2));
  assert.deepEqual([range.code, range.errcode], ['ERR_SQLITE_ERROR', 25]);
  const symbol = thrown(() => db.prepare('SELECT ?').get(Symbol('s')));
  assert.equal(symbol.code, 'ERR_INVALID_ARG_TYPE');
  assert.equal(symbol.message, 'Provided value cannot be bound to SQLite parameter 1.');
  assert.ok(symbol instanceof TypeError);
  assert.equal(thrown(() => db.exec(5)).code, 'ERR_INVALID_ARG_TYPE');
  assert.equal(thrown(() => db.prepare()).message, 'The "sql" argument must be a string.');
});

testCase('constructor arguments are validated like Node', () => {
  for (const bad of [5, undefined, null, {}, 'a\0b']) {
    const error = thrown(() => new DatabaseSync(bad));
    assert.equal(error.code, 'ERR_INVALID_ARG_TYPE');
    assert.ok(error.message.startsWith('The "path" argument must be'));
  }
  for (const options of [{ open: 'x' }, { readOnly: 1 }, { enableForeignKeyConstraints: 'y' }, { returnArrays: null }]) {
    const error = thrown(() => new DatabaseSync(':memory:', options));
    assert.equal(error.code, 'ERR_INVALID_ARG_TYPE');
    assert.match(error.message, /^The "options\.\w+" argument must be a boolean\.$/);
  }
  assert.equal(thrown(() => new DatabaseSync(':memory:', { timeout: 1.5 })).message, 'The "options.timeout" argument must be an integer.');
  assert.equal(thrown(() => new DatabaseSync(':memory:', 5)).message, 'The "options" argument must be an object.');
  assert.equal(thrown(() => new DatabaseSync(':memory:', undefined)).code, 'ERR_INVALID_ARG_TYPE');
  const illegal = thrown(() => new StatementSync());
  assert.equal(illegal.code, 'ERR_ILLEGAL_CONSTRUCTOR');
});

testCase('open, close and statement lifetime', () => {
  const db = new DatabaseSync(':memory:', { open: false });
  assert.equal(db.isOpen, false);
  assert.equal(thrown(() => db.exec('SELECT 1')).code, 'ERR_INVALID_STATE');
  db.open();
  assert.equal(db.isOpen, true);
  assert.equal(thrown(() => db.open()).message, 'database is already open');
  const statement = db.prepare('SELECT 1 AS one');
  assert.equal(statement.get().one, 1);
  db.close();
  assert.equal(db.isOpen, false);
  assert.equal(thrown(() => db.close()).message, 'database is not open');
  assert.equal(thrown(() => db.prepare('SELECT 1')).message, 'database is not open');
  for (const use of [() => statement.get(), () => statement.run(), () => statement.sourceSQL, () => statement.columns()]) {
    const error = thrown(use);
    assert.deepEqual([error.code, error.message], ['ERR_INVALID_STATE', 'statement has been finalized']);
  }
  const disposable = memory();
  disposable[Symbol.dispose]();
  assert.equal(disposable.isOpen, false);
  disposable[Symbol.dispose]();
});

testCase('iterate and returnArrays shape the rows', () => {
  const db = memory();
  const select = db.prepare('SELECT 1 AS a, 2 AS b UNION ALL SELECT 3, 4');
  const iterator = select.iterate();
  assert.equal(typeof iterator.next, 'function');
  assert.deepEqual([...iterator].map((row) => ({ ...row })), [{ a: 1, b: 2 }, { a: 3, b: 4 }]);
  assert.deepEqual([...db.prepare('SELECT 1 AS a WHERE 0').iterate()], []);
  select.setReturnArrays(true);
  assert.deepEqual(select.all(), [[1, 2], [3, 4]]);
  assert.deepEqual(select.get(), [1, 2]);
  assert.deepEqual([...select.iterate()], [[1, 2], [3, 4]]);
  assert.deepEqual(memory({ returnArrays: true }).prepare('SELECT 5').all(), [[5]]);
  assert.deepEqual({ ...db.prepare('SELECT 1 AS a, 2 AS a').get() }, { a: 2 });
});

testCase('iterate steps lazily, fails on next() and releases the statement on return()', () => {
  const db = memory();
  db.exec('CREATE TABLE lazy(a); INSERT INTO lazy VALUES (1), (2), (3)');
  const select = db.prepare('SELECT a FROM lazy ORDER BY a');
  const iterator = select.iterate();
  assert.equal(Object.prototype.toString.call(iterator), '[object Iterator]');
  assert.equal(iterator[Symbol.iterator](), iterator);
  const first = iterator.next();
  assert.deepEqual([first.done, first.value.a], [false, 1]);
  assert.equal(thrown(() => db.exec('DROP TABLE lazy')).code, 'ERR_SQLITE_ERROR');
  assert.deepEqual({ ...iterator.return('r') }, { done: true, value: null });
  assert.deepEqual({ ...iterator.next() }, { done: true, value: null });
  db.exec('CREATE TABLE other(a)');
  for (const row of select.iterate()) {
    assert.equal(row.a, 1);
    break;
  }
  db.exec('DROP TABLE lazy');
  const failing = db.prepare('SELECT abs(-9223372036854775807 - 1) AS v').iterate();
  assert.equal(thrown(() => failing.next()).code, 'ERR_SQLITE_ERROR');
  assert.equal(thrown(() => failing.next()).code, 'ERR_SQLITE_ERROR');
  assert.deepEqual({ ...failing.return() }, { done: true, value: null });
  assert.equal(thrown(() => db.prepare('SELECT ?').iterate(Symbol('s'))).code, 'ERR_INVALID_ARG_TYPE');
  assert.equal(thrown(() => new select.constructor()).code, 'ERR_ILLEGAL_CONSTRUCTOR');
  const closing = db.prepare('SELECT 1 AS one').iterate();
  db.close();
  assert.equal(thrown(() => closing.next()).message, 'statement has been finalized');
  assert.equal(thrown(() => closing.return()).message, 'statement has been finalized');
});

testCase('files persist, readOnly refuses writes, and location() reports the path', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'tt-sqlite-'));
  const file = path.join(dir, 'app.db');
  try {
    const writer = new DatabaseSync(file);
    assert.equal(writer.location(), file);
    writer.exec('CREATE TABLE f(a); INSERT INTO f VALUES (42)');
    writer.close();
    const reader = new DatabaseSync(file, { readOnly: true });
    assert.equal(reader.prepare('SELECT a FROM f').get().a, 42);
    const refused = thrown(() => reader.exec('INSERT INTO f VALUES (1)'));
    assert.equal(refused.code, 'ERR_SQLITE_ERROR');
    assert.equal(refused.message, 'attempt to write a readonly database');
    reader.close();
    assert.equal(new DatabaseSync(Buffer.from(file)).prepare('SELECT a FROM f').get().a, 42);
    assert.equal(new DatabaseSync(new URL(`file://${file}`)).prepare('SELECT a FROM f').get().a, 42);
    const missing = thrown(() => new DatabaseSync(path.join(dir, 'none', 'x.db'), { readOnly: true }));
    assert.deepEqual([missing.code, missing.message, missing.errcode], ['ERR_SQLITE_ERROR', 'unable to open database file', 14]);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
  assert.equal(memory().location(), null);
});

testCase('statements expose their SQL, columns and transaction state', () => {
  const db = memory();
  db.exec('CREATE TABLE c(a INTEGER, b TEXT)');
  const statement = db.prepare('SELECT a, b AS x, 1 + 1 AS y FROM c WHERE a = :a AND b = :n');
  assert.equal(statement.sourceSQL, 'SELECT a, b AS x, 1 + 1 AS y FROM c WHERE a = :a AND b = :n');
  assert.equal(statement.expandedSQL, 'SELECT a, b AS x, 1 + 1 AS y FROM c WHERE a = NULL AND b = NULL');
  statement.all({ a: 7, n: 'q' });
  assert.equal(statement.expandedSQL, "SELECT a, b AS x, 1 + 1 AS y FROM c WHERE a = 7.0 AND b = 'q'");
  assert.deepEqual(plain(statement.columns()), [
    { column: 'a', database: 'main', name: 'a', table: 'c', type: 'INTEGER' },
    { column: 'b', database: 'main', name: 'x', table: 'c', type: 'TEXT' },
    { column: null, database: null, name: 'y', table: null, type: null },
  ]);
  assert.equal(db.isTransaction, false);
  db.exec('BEGIN');
  assert.equal(db.isTransaction, true);
  db.exec('COMMIT');
  assert.equal(db.isTransaction, false);
});

testCase('database options: foreign keys and double-quoted strings', () => {
  const schema = 'CREATE TABLE p(id INTEGER PRIMARY KEY); CREATE TABLE k(p REFERENCES p(id)); INSERT INTO k VALUES (9)';
  assert.equal(thrown(() => memory().exec(schema)).message, 'FOREIGN KEY constraint failed');
  memory({ enableForeignKeyConstraints: false }).exec(schema);
  assert.equal(thrown(() => memory().prepare('SELECT "word" AS w')).code, 'ERR_SQLITE_ERROR');
  assert.equal(memory({ enableDoubleQuotedStringLiterals: true }).prepare('SELECT "word" AS w').get().w, 'word');
});

testCase('the module surface', () => {
  const sqlite = require('node:sqlite');
  assert.equal(sqlite.DatabaseSync, DatabaseSync);
  assert.equal('default' in sqlite, false);
  assert.equal(constants.SQLITE_CHANGESET_ABORT, 2);
  assert.equal(constants.SQLITE_CHANGESET_FOREIGN_KEY, 5);
  assert.ok(memory().prepare('SELECT 1') instanceof StatementSync);
  // like every `node:`-only module, the bare name is a package lookup
  assert.equal(thrown(() => require('sqlite')).code, 'MODULE_NOT_FOUND');
});
