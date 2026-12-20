// Rebuild pinned upstream code; handwritten runtime glue lives in src/plugin_*.js.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const DEFAULT_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SPECS = [
  ['dom', '@testing-library/jest-dom/matchers'],
  ['extended', 'jest-extended'],
  ['emotion', '@emotion/jest'],
];

export const hash = bytes => crypto.createHash('sha256').update(bytes).digest('hex');

export function packageRoot(input, root = DEFAULT_ROOT) {
  let directory = path.dirname(path.resolve(root, input));
  while (directory !== path.dirname(directory)) {
    const manifest = path.join(directory, 'package.json');
    if (fs.existsSync(manifest) && JSON.parse(fs.readFileSync(manifest)).name) return directory;
    directory = path.dirname(directory);
  }
  throw new Error(`Missing package root: ${input}`);
}

export function recordPackage(directory, packages, out) {
  const manifest = JSON.parse(fs.readFileSync(path.join(directory, 'package.json')));
  const key = `${manifest.name}@${manifest.version}`;
  if (packages.has(key)) return;
  const licenses = fs.readdirSync(directory).filter(name => /^(license|licence|copying|notice)([.-]|$)/i.test(name));
  if (!licenses.length) throw new Error(`Missing license file: ${key}`);
  const text = licenses.map(name => `${name}\n${fs.readFileSync(path.join(directory, name), 'utf8')}`).join('\n\n');
  const file = `${manifest.name.replaceAll('/', '__')}@${manifest.version}.txt`;
  fs.writeFileSync(path.join(out, 'licenses', file), text);
  packages.set(key, {
    name: manifest.name, version: manifest.version, license: manifest.license,
    licenseFile: `licenses/${file}`, licenseSha256: hash(text),
  });
}

export function entrySource(name, entry) {
  const extra = name === 'emotion' ? "import {plugins} from 'pretty-format';" : '';
  const argument = name === 'emotion' ? 'plugins' : 'undefined';
  return `import * as p from '${entry}'; ${extra} globalThis.__ttExtendPinnedMatchers('${name}', p, ${argument});`;
}

export function wrapBundle(name, payload) {
  return `globalThis.__ttLoadPinnedMatcher('${name}', () => {\n${payload}\n});\n`;
}

async function buildBundle(root, fixture, out, packages, esbuild, name, entry) {
  const built = await esbuild.build({
    absWorkingDir: root,
    stdin: { contents: entrySource(name, entry), resolveDir: fixture, sourcefile: `pinned-${name}.js` },
    bundle: true, format: 'iife', platform: 'browser', write: false, metafile: true,
    legalComments: 'inline', define: { 'process.env.NODE_ENV': '"test"' },
  });
  const text = wrapBundle(name, built.outputFiles[0].text);
  fs.writeFileSync(path.join(out, `${name}.js`), text);
  for (const input of Object.keys(built.metafile.inputs).filter(file => file.includes('node_modules/'))) {
    recordPackage(packageRoot(input, root), packages, out);
  }
  return { name, entry, file: `${name}.js`, sha256: hash(text), bytes: Buffer.byteLength(text) };
}

export async function generate(root) {
  const fixture = path.join(root, 'tests/data/plugin_matchers');
  const require = createRequire(path.join(fixture, 'package.json'));
  const esbuild = require('esbuild');
  const out = path.join(root, 'vendor/plugin-matchers');
  fs.mkdirSync(path.join(out, 'licenses'), { recursive: true });
  const packages = new Map();
  const bundles = [];
  for (const [name, entry] of SPECS) bundles.push(await buildBundle(root, fixture, out, packages, esbuild, name, entry));
  const inventory = {
    esbuild: require('esbuild/package.json').version,
    fixtureLockSha256: hash(fs.readFileSync(path.join(fixture, 'package-lock.json'))),
    bundles, packages: [...packages.values()].sort((a, b) => a.name.localeCompare(b.name)),
  };
  fs.writeFileSync(path.join(out, 'inventory.json'), JSON.stringify(inventory, null, 2) + '\n');
  const notices = inventory.packages.map(pkg => `${pkg.name}@${pkg.version}\n${fs.readFileSync(path.join(out, pkg.licenseFile), 'utf8')}`).join('\n\n');
  fs.writeFileSync(path.join(out, 'THIRD_PARTY_LICENSES.txt'), notices);
  return inventory;
}

export async function runCli(argv, moduleUrl, defaultRoot = DEFAULT_ROOT) {
  if (path.resolve(argv[1] || '') !== fileURLToPath(moduleUrl)) return false;
  const root = argv[2] ? path.resolve(argv[2]) : defaultRoot;
  const inventory = await generate(root);
  console.log(`Built ${inventory.bundles.length} bundles; ${inventory.packages.length} licensed packages.`);
  return true;
}

await runCli(process.argv, import.meta.url);
