import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import path from 'node:path';
import fs from 'node:fs';
const root = path.resolve(process.argv[2] || 'tests/data/plugin-transforms-oracle');
const project = createRequire(path.join(root, 'package.json'));
const { createServer } = await import(pathToFileURL(project.resolve('vite')));
const { default: react } = await import(pathToFileURL(project.resolve('@vitejs/plugin-react')));
const { default: swc } = await import(pathToFileURL(project.resolve('@vitejs/plugin-react-swc')));
const { default: paths } = await import(pathToFileURL(project.resolve('vite-tsconfig-paths')));
const results = [];
for (const [name, plugin] of [['react-automatic', react()], ['react-classic', react({ jsxRuntime: 'classic' })], ['react-swc', swc()]]) {
  const server = await createServer({ root, configFile: false, plugins: [paths(), plugin], server: { middlewareMode: true }, appType: 'custom' });
  try {
    const source = await server.ssrLoadModule('/react-source.tsx');
    const element = source.element;
    if (element.type !== 'main' || element.props['data-kind'] !== 'oracle' || element.props.children.type !== 'span' || element.props.children.props.children !== 'hello') throw new Error('React content mismatch');
    const alias = await server.pluginContainer.resolveId('@lib/value', path.join(root, 'react-source.tsx'));
    if (!alias?.id.endsWith('/src/value.ts')) throw new Error('tsconfig path did not resolve');
    results.push({ name, type: element.type, props: { 'data-kind': element.props['data-kind'], child: element.props.children.type, text: element.props.children.props.children }, alias: alias.id });
  } finally { await server.close(); }
}
const text = JSON.stringify({ results }, null, 2) + '\n';
if (process.argv[3]) fs.writeFileSync(process.argv[3], text);
process.stdout.write(text);
