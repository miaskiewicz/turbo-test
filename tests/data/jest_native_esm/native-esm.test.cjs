beforeEach(()=>jest.resetModules());
test('native ESM factory is async lazy cached and independent of require',async()=>{
 let calls=0; const factory=async()=>{calls++;await Promise.resolve();return{platform:()=> 'esm-fake'}};
 expect(jest.unstable_mockModule('node:os',factory)).toBe(jest);expect(calls).toBe(0);
 const a=await import('node:os'), b=await import('os');expect(a).toBe(b);expect(calls).toBe(1);
 expect(a.platform()).toBe('esm-fake');expect(a.default).toBeUndefined();expect(require('os').platform()).not.toBe('esm-fake');
 expect(Object.getPrototypeOf(a)).toBe(null);expect(Object.prototype.toString.call(a)).toBe('[object Module]');
 expect(()=>{Object.defineProperty(a,'platform',{value:()=> 'changed'})}).toThrow();
});
test('CJS factory does not override native builtin ESM',async()=>{
 jest.mock('node:path',()=>({basename:()=> 'cjs-fake'}));
 expect(require('path').basename('/a/file')).toBe('cjs-fake');expect((await import('node:path')).basename('/a/file')).toBe('file');
});
test('ESM factory overrides native relative CJS import but not require',async()=>{
 jest.unstable_mockModule('./target.cjs',()=>({value:'esm-relative'}));
 expect((await import('./target.cjs')).value).toBe('esm-relative');expect(require('./target.cjs').value).toBe('real-target');
});
test('factory throw rejects exact value and unused factories stay lazy',async()=>{
 let calls=0;jest.unstable_mockModule('node:util',()=>{calls++;throw 42});expect(calls).toBe(0);
 await expect(import('node:util')).rejects.toBe(42);await expect(import('node:util')).rejects.toBe(42);expect(calls).toBe(2);
});
test('virtual ESM factory works without creating a CJS virtual mock',async()=>{
 jest.unstable_mockModule('virtual-esm-only',()=>({answer:42}),{virtual:true});
 expect((await import('virtual-esm-only')).answer).toBe(42);expect(()=>require('virtual-esm-only')).toThrow();
});
test('unmock restores builtin ESM without changing CJS factory',async()=>{
 jest.mock('node:events',()=>({EventEmitter:'cjs-events'}));
 jest.unstable_mockModule('node:events',()=>({EventEmitter:'esm-events'}));
 expect((await import('node:events')).EventEmitter).toBe('esm-events');
 expect(jest.unstable_unmockModule('node:events')).toBe(jest);expect(typeof(await import('node:events')).EventEmitter).toBe('function');
 expect(require('events').EventEmitter).toBe('cjs-events');
});
test('resetModules retains ESM factory and reconstructs namespace',async()=>{
 let calls=0;jest.unstable_mockModule('node:assert',()=>({count:++calls}));const a=await import('node:assert');
 jest.resetModules();const b=await import('node:assert');expect(a.count).toBe(1);expect(b.count).toBe(2);expect(a).not.toBe(b);
});
test('native top-level await remains supported',async()=>{expect((await import('./tla.mjs')).value).toBe('tla-real')});
test('ESM factory requires a function',()=>{expect(()=>jest.unstable_mockModule('node:url',{})).toThrow('must be passed a mock factory')});
test('native module static dependencies use their ESM factory',async()=>{
 jest.unstable_mockModule('node:os',async()=>{await Promise.resolve();return{platform:()=> 'esm-static'}});
 expect((await import('./subject.mjs')).value).toBe('esm-static');
});
test('registered unused async factories are not executed',async()=>{
 let calls=0;jest.unstable_mockModule('node:crypto',async()=>{calls++;throw new Error('unused factory ran')});
 expect((await import('./unrelated.mjs')).value).toBe('unrelated-real');expect(calls).toBe(0);
});
test('native ESM traversal stops at a CommonJS require boundary',async()=>{
 let calls=0;jest.unstable_mockModule('node:os',async()=>{calls++;return{platform:()=> 'esm-boundary'}});
 jest.mock('node:os',()=>({platform:()=> 'cjs-boundary'}));
 expect((await import('./require-subject.mjs')).value).toBe('cjs-boundary');expect(calls).toBe(0);
});
test('native ESM transitive cycles retain static mock bindings',async()=>{
 jest.unstable_mockModule('node:os',async()=>{await Promise.resolve();return{platform:()=> 'esm-cycle'}});
 expect((await import('./cycle-a.mjs')).value).toBe('cycle:esm-cycle');
});
test('export getter errors reject the native import',async()=>{
 const error=new Error('ESM export getter failed');
 jest.unstable_mockModule('node:zlib',()=>({get value(){throw error}}));
 await expect(import('node:zlib')).rejects.toBe(error);
});

test('isolate cached ESM mock namespace uses module mock registry',async()=>{
 let calls=0;jest.unstable_mockModule('node:dns',()=>({count:++calls}));
 const outer=await import('node:dns');let inner;
 await jest.isolateModulesAsync(async()=>{inner=await import('node:dns')});
 expect(inner).toBe(outer);expect(calls).toBe(1);
});
test('isolate first ESM mock namespace remains global',async()=>{
 let calls=0;jest.unstable_mockModule('node:querystring',()=>({count:++calls}));
 let inner;await jest.isolateModulesAsync(async()=>{inner=await import('node:querystring')});
 const outer=await import('node:querystring');expect(inner).not.toBe(outer);expect(inner.count).toBe(1);expect(outer.count).toBe(2);expect(calls).toBe(2);
});
