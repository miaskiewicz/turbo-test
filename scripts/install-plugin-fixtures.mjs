// Install pinned oracle dependencies; never alter the root lockfile.
import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
const required = ['tests/data/svgr_503', 'tests/data/plugin-transforms-oracle', 'test/fixtures/plugin-vue-serializers'];
const extra = ['fixtures/plugin-mocks', 'tests/plugin-deep-ws', 'tests/data/plugin_matchers', 'tests/data/plugin_canvas_axe_oracle', 'tests/data/reporter_plugins'];
export function fixturePaths(args) {
  for (const value of args) {
    if (value !== '--all') throw new Error('Use npm run plugin-fixtures:install [-- --all]');
  }
  return args.includes('--all') ? [...required, ...extra] : required;
}
export function installFixtures(npm, args, run = spawnSync) {
  if (!npm) throw new Error('Run this helper through npm run plugin-fixtures:install');
  for (const fixture of fixturePaths(args)) {
    const result = run(process.execPath, [npm, 'ci', '--prefix', fixture, '--no-audit', '--no-fund'], { stdio: 'inherit' });
    if (result.error) throw result.error;
    if (result.status !== 0) {
      const error = new Error('Pinned fixture install failed: ' + fixture);
      error.exitCode = result.status ?? 1;
      throw error;
    }
  }
}
export function runCli(npm, args) {
  try { installFixtures(npm, args); }
  catch (error) { console.error(error.message); process.exitCode = error.exitCode ?? 1; }
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  runCli(process.env.npm_execpath, process.argv.slice(2));
}
