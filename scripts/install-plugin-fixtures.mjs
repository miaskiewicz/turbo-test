// Install pinned oracle dependencies; never alter the root lockfile.
import { spawnSync } from 'node:child_process';
const required = ['tests/data/svgr_503', 'tests/data/plugin-transforms-oracle', 'test/fixtures/plugin-vue-serializers'];
const extra = ['fixtures/plugin-mocks', 'tests/plugin-deep-ws', 'tests/data/plugin_matchers', 'tests/data/plugin_canvas_axe_oracle', 'tests/data/reporter_plugins'];
for (const value of process.argv.slice(2)) {
  if (value !== '--all') throw new Error('Use npm run plugin-fixtures:install [-- --all]');
}
const npm = process.env.npm_execpath;
if (!npm) throw new Error('Run this helper through npm run plugin-fixtures:install');
for (const fixture of process.argv.includes('--all') ? [...required, ...extra] : required) {
  const result = spawnSync(process.execPath, [npm, 'ci', '--prefix', fixture, '--no-audit', '--no-fund'], { stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}
