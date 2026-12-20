import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import path from 'node:path';
import fs from 'node:fs';

export function validateElement(element) {
  if (element.type !== 'main' || element.props['data-kind'] !== 'oracle' || element.props.children.type !== 'span' || element.props.children.props.children !== 'hello') throw new Error('React content mismatch');
  return { type: element.type, props: { 'data-kind': element.props['data-kind'], child: element.props.children.type, text: element.props.children.props.children } };
}

export function validateAlias(alias) {
  if (!alias || typeof alias.id !== 'string' || !alias.id.endsWith('/src/value.ts')) throw new Error('tsconfig path did not resolve');
  return alias.id;
}

export async function inspectServer(server, root) {
  try {
    const source = await server.ssrLoadModule('/react-source.tsx');
    const content = validateElement(source.element);
    const alias = await server.pluginContainer.resolveId('@lib/value', path.join(root, 'react-source.tsx'));
    return { ...content, alias: validateAlias(alias) };
  } finally { await server.close(); }
}

export async function runOracle(root) {
  const project = createRequire(path.join(root, 'package.json'));
  const { createServer } = await import(pathToFileURL(project.resolve('vite')));
  const { default: react } = await import(pathToFileURL(project.resolve('@vitejs/plugin-react')));
  const { default: swc } = await import(pathToFileURL(project.resolve('@vitejs/plugin-react-swc')));
  const { default: paths } = await import(pathToFileURL(project.resolve('vite-tsconfig-paths')));
  const results = [];
  for (const [name, plugin] of [['react-automatic', react()], ['react-classic', react({ jsxRuntime: 'classic' })], ['react-swc', swc()]]) {
    const server = await createServer({ root, configFile: false, plugins: [paths(), plugin], logLevel: 'silent', clearScreen: false, server: { middlewareMode: true, watch: null }, appType: 'custom' });
    results.push({ name, ...await inspectServer(server, root) });
  }
  return results;
}

export function saveResults(results, destination) {
  const text = JSON.stringify({ results }, null, 2) + '\n';
  if (destination) fs.writeFileSync(destination, text);
  return text;
}

export async function main(args) {
  const root = fs.realpathSync(path.resolve(args[0] || 'tests/data/plugin-transforms-oracle'));
  const results = await runOracle(root);
  process.stdout.write(saveResults(results, args[1]));
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) {
  main(process.argv.slice(2)).catch(error => {
    process.stderr.write(error.message + '\n');
    process.exitCode = 1;
  });
}
