'use strict';
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const binary = process.argv[2];
const chai = process.argv[3] || process.env.TURBO_CHAI;
if (!binary || !chai) throw new Error('Usage: node run-bridge.cjs /absolute/turbo-test /absolute/chai/index.js');
const project = fs.mkdtempSync(path.join(os.tmpdir(), 'tt-native-acceptance-'));
const packageDir = path.join(project, 'node_modules', 'legacy-native-fixture');
try {
  fs.mkdirSync(path.join(packageDir, 'build', 'Release'), { recursive: true });
  fs.copyFileSync(path.join(__dirname, 'index.cjs'), path.join(packageDir, 'index.cjs'));
  fs.copyFileSync(path.join(__dirname, 'build', 'Release', 'legacy_fixture.node'), path.join(packageDir, 'build', 'Release', 'legacy_fixture.node'));
  fs.writeFileSync(path.join(packageDir, 'package.json'), JSON.stringify({ name: 'legacy-native-fixture', version: '1.0.0', main: 'index.cjs' }));
  fs.writeFileSync(path.join(project, 'package.json'), '{"private":true}');
  fs.writeFileSync(path.join(project, 'vitest.config.ts'), "export default { test: { environment: 'node' } };\n");
  fs.copyFileSync(path.join(__dirname, 'bridge.test.js'), path.join(project, 'bridge.test.js'));
  const result = spawnSync(path.resolve(binary), ['--environment', 'node', '--jobs', '1', 'bridge.test.js'], {
    cwd: project,
    env: { ...process.env, TURBO_CHAI: path.resolve(chai), TURBO_LEGACY_ADDON_BRIDGE: '1', TURBO_LEGACY_ADDON_PACKAGES: 'legacy-native-fixture' },
    stdio: 'inherit',
    timeout: 60000,
  });
  if (result.error) throw result.error;
  process.exitCode = result.status === null ? 1 : result.status;
} finally {
  fs.rmSync(project, { recursive: true, force: true });
}
