// Rebuild pinned matcher bundles and their license inventory.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { createRequire } from 'node:module';
const root = path.resolve(import.meta.dirname, '..');
const fixture = path.join(root, 'tests/data/plugin_matchers');
const require = createRequire(path.join(fixture, 'package.json'));
const esbuild = require('esbuild');
const out = path.join(root, 'vendor/plugin-matchers');
fs.mkdirSync(out, { recursive: true });
const specs = [
  ['dom', '@testing-library/jest-dom/matchers', 'expect.extend(p);'],
  ['extended', 'jest-extended', 'expect.extend(p);'],
  ['emotion', '@emotion/jest', 'expect.extend(p.matchers); for (const plugin of [plugins.DOMElement, plugins.DOMCollection]) expect.addSnapshotSerializer(plugin); Object.defineProperty(globalThis, "__ttPinnedEmotionSerializer", { value: p.createSerializer });'],
];
const packages = new Map();
const hash = (bytes) => crypto.createHash('sha256').update(bytes).digest('hex');
function packageRoot(input) {
  let directory = path.dirname(path.resolve(root, input));
  while (directory !== path.dirname(directory)) {
    const manifest = path.join(directory, 'package.json');
    if (fs.existsSync(manifest) && JSON.parse(fs.readFileSync(manifest)).name) return directory;
    directory = path.dirname(directory);
  }
  throw new Error(`Missing package root: ${input}`);
}
function recordPackage(directory) {
  const manifest = JSON.parse(fs.readFileSync(path.join(directory, 'package.json')));
  const key = `${manifest.name}@${manifest.version}`;
  if (packages.has(key)) return;
  const licenses = fs.readdirSync(directory).filter((name) => /^(license|licence|copying|notice)([.-]|$)/i.test(name));
  if (!licenses.length) throw new Error(`Missing license file: ${key}`);
  const text = licenses.map((name) => `${name}\n${fs.readFileSync(path.join(directory, name), 'utf8')}`).join('\n\n');
  const file = `${manifest.name.replaceAll('/', '__')}@${manifest.version}.txt`;
  fs.writeFileSync(path.join(out, 'licenses', file), text);
  packages.set(key, { name: manifest.name, version: manifest.version, license: manifest.license, licenseFile: `licenses/${file}`, licenseSha256: hash(text) });
}
fs.mkdirSync(path.join(out, 'licenses'), { recursive: true });
const bundles = [];
for (const [name, entry, install] of specs) {
  const extra = name === 'emotion' ? "import {plugins} from 'pretty-format';" : '';
  const source = `import * as p from '${entry}'; ${extra} const expect = globalThis.__ttPluginExpect || globalThis.expect; ${install}`;
  const built = await esbuild.build({
    absWorkingDir: root,
    stdin: { contents: source, resolveDir: fixture, sourcefile: `pinned-${name}.js` },
    bundle: true, format: 'iife', platform: 'browser', write: false, metafile: true,
    legalComments: 'inline', define: { 'process.env.NODE_ENV': '"test"' },
  });
  const text = `(() => {
const installed = globalThis.__ttPinnedMatcherInstalled ||= Object.create(null);
if (installed.${name}) return;
${built.outputFiles[0].text}
installed.${name} = true;
})();
`;
  fs.writeFileSync(path.join(out, `${name}.js`), text);
  for (const input of Object.keys(built.metafile.inputs).filter((file) => file.includes('node_modules/'))) recordPackage(packageRoot(input));
  bundles.push({ name, entry, file: `${name}.js`, sha256: hash(text), bytes: Buffer.byteLength(text) });
}
const inventory = { esbuild: require('esbuild/package.json').version, fixtureLockSha256: hash(fs.readFileSync(path.join(fixture, 'package-lock.json'))), bundles, packages: [...packages.values()].sort((a, b) => a.name.localeCompare(b.name)) };
fs.writeFileSync(path.join(out, 'inventory.json'), JSON.stringify(inventory, null, 2) + '\n');
fs.writeFileSync(path.join(out, 'THIRD_PARTY_LICENSES.txt'), inventory.packages.map((pkg) => `${pkg.name}@${pkg.version}\n${fs.readFileSync(path.join(out, pkg.licenseFile), 'utf8')}`).join('\n\n'));
console.log(`Built ${bundles.length} bundles; ${packages.size} licensed packages.`);
