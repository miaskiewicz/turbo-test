import {vi, test, expect} from 'vitest';
import createFetchMock from 'vitest-fetch-mock';
import routes from '@fetch-mock/vitest';
test('vitest fetch mock queue reject reset and restore', async () => {
 const original=globalThis.fetch; const mock=createFetchMock(vi);
 mock.enableMocks(); mock.mockResponseOnce('ok',{status:201});
 expect((await fetch('http://example.test/a')).status).toBe(201);
 expect(mock.mock.calls).toHaveLength(1);
 mock.mockRejectOnce(new Error('offline')); await expect(fetch('http://example.test/b')).rejects.toThrow('offline');
 mock.resetMocks(); expect(mock.mock.calls).toHaveLength(0);
 mock.disableMocks(); expect(globalThis.fetch).toBe(original);
});
test('fetch-mock routes matching call history reset and restore', async()=>{
 const original=globalThis.fetch;
 routes.route('http://example.test/a',{status:201,body:{ok:true}},{name:'a'}).mockGlobal();
 expect(await (await fetch('http://example.test/a')).json()).toEqual({ok:true});
 expect(routes.callHistory.called('a')).toBe(true);
 await expect(fetch('http://example.test/missing')).rejects.toThrow();
 routes.mockClear(); expect(routes.callHistory.calls()).toHaveLength(0);
 routes.mockRestore(); expect(globalThis.fetch).toBe(original);
});
