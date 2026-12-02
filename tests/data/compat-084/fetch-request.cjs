const testCase = globalThis.test || require('node:test');
const assert = require('node:assert/strict');
const http = require('node:http');
testCase('fetch preserves Request JSON bodies and explicitly undefined init fields', async () => {
  const server = http.createServer((request, response) => {
    const chunks = [];
    request.on('data', chunk => chunks.push(Buffer.from(chunk)));
    request.on('end', () => response.end(JSON.stringify({method:request.method, body:Buffer.concat(chunks).toString()})));
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const url = `http://127.0.0.1:${server.address().port}/`;
  try {
    for (const [label, make, options] of [
      ['direct', r => r, undefined],
      ['undefined init', r => r, {body:undefined}],
      ['copy', r => new Request(r), undefined],
      ['copy with headers', r => new Request(r, {headers:{'x-probe':'yes'}}), undefined],
      ['clone', r => r.clone(), undefined],
    ]) {
      const request = make(new Request(url, {method:'POST', body:'{"hello":"world"}'}));
      const actual = await (await fetch(request, options)).json();
      assert.deepEqual(actual, {method:'POST', body:'{"hello":"world"}'}, label);
    }
  } finally { await new Promise(resolve => server.close(resolve)); }
});
testCase('Request used as RequestInit retains the POST JSON body', async () => {
  const original = new Request('http://127.0.0.1/api/ledger/v2/demo', {method:'POST', headers:{'content-type':'application/json'}, body:'{"postings":[1]}'});
  const rewritten = new Request('http://127.0.0.1/v2/demo', original);
  assert.equal(rewritten.method, 'POST');
  assert.equal(rewritten.headers.get('content-type'), 'application/json');
  assert.equal(await rewritten.text(), '{"postings":[1]}');
});
