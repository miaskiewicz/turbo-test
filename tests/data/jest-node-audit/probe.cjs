const fs = require('node:fs');
const path = require('node:path');
const expectedPath = path.join(__dirname, 'expected.json');
const expected = fs.existsSync(expectedPath) ? JSON.parse(fs.readFileSync(expectedPath, 'utf8')) : null;
module.exports = (name, operation) => test(name, async () => {
  const actual = JSON.parse(JSON.stringify(await operation()));
  fs.appendFileSync(path.join(__dirname, 'observed.ndjson'), JSON.stringify({name, actual}) + '\n');
  if (expected) expect(actual).toStrictEqual(expected[name]);
});
module.exports.error = async operation => {
  try { await operation(); return null; }
  catch (error) { return {name:error.name, code:error.code || null}; }
};
