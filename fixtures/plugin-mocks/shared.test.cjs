const clock = require('jest-date-mock');
test('date constructors static functions advancing and clearing', () => {
  clock.advanceTo(1000);
  expect(Date.now()).toBe(1000);
  expect(+new Date()).toBe(1000);
  expect(+new Date(5)).toBe(5);
  expect(Date.UTC(1970,0,1)).toBe(0);
  expect(Date.parse('1970-01-01T00:00:00Z')).toBe(0);
  expect(clock.advanceBy(20)).toBe(1020);
  expect(new Date().toISOString()).toBe('1970-01-01T00:00:01.020Z');
  clock.advanceTo(); expect(Date.now()).toBe(0);
  clock.clear(); expect(Date.now()).toBeGreaterThan(1000000000);
  expect(typeof Date.current()).toBe('number');
});
test('date mocking leaves real timers working', async () => {
  clock.advanceTo(7);
  await new Promise(resolve => setTimeout(resolve, 1));
  expect(Date.now()).toBe(7);
  clock.clear();
});
test('local storage mock uses spies and package storage semantics', () => {
  require('jest-localstorage-mock');
  localStorage.clear(); localStorage.setItem.mockClear();
  localStorage.setItem('zero', 0); localStorage.setItem('empty', '');
  expect(localStorage.setItem).toHaveBeenCalledWith('zero', 0);
  expect(localStorage.getItem('zero')).toBe('0');
  expect(localStorage.getItem('empty')).toBe(null);
  expect(localStorage.__STORE__).toBe(localStorage);
  expect(localStorage.length).toBe(2);
  expect(localStorage.key(0)).toBe('zero');
  localStorage.removeItem('zero'); expect(localStorage.getItem('zero')).toBe(null);
  sessionStorage.setItem('session', 'yes');
  expect(localStorage.getItem('session')).toBe(null);
  localStorage.clear(); sessionStorage.clear();
  expect(localStorage.length).toBe(0);
});
test('jest fetch response queue reject reset and restore', async () => {
  const mock = require('jest-fetch-mock');
  const original = globalThis.fetch;
  mock.enableMocks(); mock.resetMocks();
  mock.mockResponseOnce('one', {status:201}).mockResponseOnce('two');
  expect((await fetch('http://example.test/a')).status).toBe(201);
  expect(await (await fetch('http://example.test/b')).text()).toBe('two');
  expect(mock.mock.calls).toHaveLength(2);
  mock.mockRejectOnce(new Error('offline'));
  await expect(fetch('http://example.test/c')).rejects.toThrow('offline');
  mock.resetMocks(); expect(mock.mock.calls).toHaveLength(0);
  mock.mockResponse(req => Promise.resolve({body:req.url, status:202}));
  expect(await (await fetch('http://example.test/d')).text()).toBe('http://example.test/d');
  mock.disableMocks(); expect(globalThis.fetch).toBe(original);
});
test('date invalid input and ordinary arguments keep upstream behavior', () => {
  clock.advanceTo('not-a-date'); expect(Number.isNaN(Date.now())).toBe(true);
  expect(() => new Date().toISOString()).toThrow();
  clock.advanceTo('2000-01-01T00:00:00Z'); expect(Date.now()).toBe(946684800000);
  expect(clock.advanceBy()).toBe(946684800000);
  expect(new Date(2001, 0, 2).getFullYear()).toBe(2001);
  clock.clear(); expect(Date.now()).toBeGreaterThan(1000000000);
});
test('storage coercion missing keys and spy reset remain package-specific', () => {
  localStorage.clear(); localStorage.setItem('x');
  expect(localStorage.x).toBe(''); expect(localStorage.getItem('missing')).toBe(null);
  expect(localStorage.key(99)).toBe(null);
  expect(()=>localStorage.setItem('key','reserved')).toThrow();
  expect(typeof localStorage.key).toBe('function');
  localStorage.setItem('x', {toString:()=> 'object'});
  expect(localStorage.getItem('x')).toBe('object');
  localStorage.setItem.mockClear(); expect(localStorage.getItem('x')).toBe('object');
  expect(localStorage.setItem).not.toHaveBeenCalled();
  expect(()=>expect(localStorage.setItem).toHaveBeenCalled()).toThrow();
  localStorage.clear();
});
test('jest fetch routes abort errors and response metadata', async () => {
  const mock = require('jest-fetch-mock');
  mock.resetMocks(); mock.enableMocks();
  mock.route('http://example.test/route', 'routed');
  expect(await (await fetch('http://example.test/route')).text()).toBe('routed');
  mock.mockResponseOnce('meta',{url:'http://example.test/final',counter:1});
  const response=await fetch('http://example.test/meta');
  expect(response.url).toBe('http://example.test/final'); expect(response.redirected).toBe(true);
  const controller=new AbortController(); controller.abort();
  await expect(fetch('http://example.test/abort',{signal:controller.signal})).rejects.toThrow();
  mock.mockResponseOnce('bad',{status:999});
  expect(()=>fetch('http://example.test/invalid')).toThrow();
  mock.resetMocks(); expect(mock.mock.calls).toHaveLength(0); mock.disableMocks();
});
test('fetch passthrough uses real local HTTP and restoration', async () => {
  const http = require('node:http');
  const server=http.createServer((request,response)=>{response.writeHead(200,{'content-type':'text/plain'});response.end('real-http');});
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  const url=`http://127.0.0.1:${server.address().port}/real`;
  const mock=require('jest-fetch-mock'); mock.disableMocks(); const original=globalThis.fetch;
  try {
    mock.resetMocks(); mock.enableMocks(); mock.dontMock();
    expect(await (await fetch(url)).text()).toBe('real-http');
    mock.mockIf(url,'mock-http');
    expect(await (await fetch(url)).text()).toBe('mock-http');
    mock.disableMocks(); expect(globalThis.fetch).toBe(original);
    expect(await (await fetch(url)).text()).toBe('real-http');
  } finally { mock.disableMocks(); await new Promise(resolve=>server.close(resolve)); }
});
