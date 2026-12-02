const testCase = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

testCase('an open filesystem watcher keeps timers paced against the OS', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'watch-pacing-'));
  const watched = path.join(dir, 'watched');
  const start = path.join(dir, 'start');
  const end = path.join(dir, 'end');
  fs.writeFileSync(watched, 'x');
  const watcher = fs.watch(watched, () => {});
  try {
    fs.writeFileSync(start, 'x');
    await new Promise(resolve => setTimeout(resolve, 150));
    fs.writeFileSync(end, 'x');
    // Filesystem timestamps use host time, independent of the test timer clock.
    const elapsed = fs.statSync(end).mtimeMs - fs.statSync(start).mtimeMs;
    assert.ok(elapsed >= 100, `watch deadline advanced before OS time: ${elapsed}ms`);
  } finally {
    watcher.close();
    fs.rmSync(dir, {recursive:true, force:true});
  }
});
