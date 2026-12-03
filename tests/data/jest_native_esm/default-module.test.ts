jest.mock('node:os',()=>({platform:()=> 'cjs-default-module'}));
test('implicit TypeScript CommonJS dynamic import reads the CJS mock',async()=>{
 expect(require('node:os').platform()).toBe('cjs-default-module');
 expect((await import('node:os')).platform()).toBe('cjs-default-module');
});
test('implicit TypeScript CommonJS dynamic import does not activate the ESM factory',async()=>{
 let calls=0;jest.unstable_mockModule('node:path',()=>{calls++;return{basename:()=> 'esm-wrong'}});
 jest.mock('node:path',()=>({basename:()=> 'cjs-correct'}));
 expect((await import('node:path')).basename('input')).toBe('cjs-correct');expect(calls).toBe(0);
});
