import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../', import.meta.url));
const require = createRequire(import.meta.url);
const ts = require('typescript');
const tsDir = path.dirname(require.resolve('typescript/package.json'));
const helper = fs.readFileSync(path.join(root, 'src/tsc_source_maps.js'), 'utf8');
const worker = helper + '\n' + fs.readFileSync(path.join(root, 'src/tsc_worker.js'), 'utf8');
const runner = fs.readFileSync(path.join(root, 'src/runner.rs'), 'utf8');
const fallbackBody = runner.slice(runner.indexOf('fn tsc_transform_source_with_kind(')).split('const SCRIPT: &str = r#"', 2)[1].split('\n"#;', 1)[0];
const fallback = helper + '\n' + fallbackBody;

function transform(file, source, kind, mapped, persistent) {
  const options = { encoding: 'utf8', env: { ...process.env, __TT_TSC_COVERAGE: String(mapped) } };
  if (!persistent) return execFileSync(process.execPath, ['-e', fallback, tsDir, file, kind], { ...options, input: source });
  const body = JSON.stringify({ file, moduleKind: kind, src: source });
  const output = execFileSync(process.execPath, ['-e', worker, tsDir], { ...options, input: Buffer.byteLength(body) + '\n' + body });
  const newline = output.indexOf('\n');
  assert.equal(Buffer.byteLength(output.slice(newline + 1)), Number(output.slice(0, newline)));
  const response = JSON.parse(output.slice(newline + 1));
  assert.equal(response.error, undefined);
  return response.code;
}
function assertOriginalPositions(code, source) {
  const encoded = code.match(/sourceMappingURL=data:application\/json;base64,([^\s]+)/)?.[1];
  assert.ok(encoded, 'requested metadata map is absent');
  const map = JSON.parse(Buffer.from(encoded, 'base64').toString('utf8'));
  assert.deepEqual(map.sourcesContent, [source]);
  const segments = [...ts.decodeMappings(map.mappings)];
  for (const token of ['if (yes)', 'return this.value', 'return -100']) {
    const position = ts.computeLineAndCharacterOfPosition(ts.computeLineStarts(source), source.indexOf(token));
    assert.ok(segments.some(segment => segment.sourceLine === position.line && segment.sourceCharacter === position.character), `${token} lost its original position`);
  }
}
function fixture(source, check) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'turbo-test-metadata-map-'));
  try {
    fs.writeFileSync(path.join(dir, 'tsconfig.json'), JSON.stringify({ compilerOptions: { module: 'CommonJS', experimentalDecorators: true, emitDecoratorMetadata: true, target: 'ES2021' } }));
    const file = path.join(dir, 'service.ts');
    fs.writeFileSync(file, source);
    check(file, dir);
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
}
const body = "Reflect.metadata = (key, value) => (target) => { target[key] = value; }; function tag(target: Function) {}\n@tag\nexport class Service { constructor(public value: Shape) {} branch(yes: boolean) { if (yes) { return this.value.value; } else { return -100; } } } export function parameterType() { return Service['design:paramtypes']?.[0]; }\n";
for (const kind of ['commonjs', 'esm']) {
  test(`${kind} metadata maps compose same-line namespace edits in both compiler paths`, () => {
    const source = "import { Shape } from './types'; " + body;
    fixture(source, file => {
      const persistent = transform(file, source, kind, true, true);
      assert.equal(persistent, transform(file, source, kind, true, false));
      assertOriginalPositions(persistent, source);
    });
  });
  test(`${kind} metadata maps preserve collapsed import lines and UTF-16 columns`, () => {
    const source = "const emoji = '🦊'; import {\r\n Shape,\r\n} from './types';\r\n" + body;
    fixture(source, file => assertOriginalPositions(transform(file, source, kind, true, true), source));
  });
}
test('ordinary metadata emit has no map and preserves runtime constructor metadata', () => {
  const source = "import { Shape } from './types'; " + body;
  fixture(source, (file, dir) => {
    const code = transform(file, source, 'commonjs', false, true);
    assert.doesNotMatch(code, /sourceMappingURL/);
    fs.writeFileSync(path.join(dir, 'types.js'), 'module.exports = {};');
    fs.writeFileSync(path.join(dir, 'service.cjs'), code);
    execFileSync(process.execPath, ['-e', "const s=require(process.argv[1]),a=require('node:assert/strict');a.equal(s.parameterType(),Object);a.equal(new s.Service({value:42}).branch(true),42);", path.join(dir, 'service.cjs')]);
  });
});
