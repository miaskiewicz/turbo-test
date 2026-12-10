test('Vitest direct and spy function names remain original framework names',()=>{function named(a,b){return a+b}expect(vi.fn(named).name).toBe('Mock');const object={method(){}};const spy=vi.spyOn(object,'method');expect(spy.name).toBe('method');spy.mockRestore()});
test('Vitest mock property remains readonly data',()=>{const mock=vi.fn(),before=mock.mock,descriptor=Object.getOwnPropertyDescriptor(mock,'mock');expect(descriptor.value).toBe(before);expect(descriptor.writable).toBe(false);expect(descriptor.get).toBeUndefined();expect(descriptor.set).toBeUndefined();expect(Reflect.set(mock,'mock',{})).toBe(false);expect(mock.mock).toBe(before)});
test('Vitest bare null primitive and explicit global receivers remain exact',()=>{const mock=vi.fn(function(){'use strict';return this});expect(mock()).toBeUndefined();expect(mock.call(null)).toBe(null);expect(mock.call(2)).toBe(2);expect(mock.call(globalThis)).toBe(globalThis);expect(mock.mock.contexts).toEqual([undefined,null,2,globalThis])});
test('Vitest state keeps settlement data and eager lastCall getter',()=>{const mock=vi.fn();expect(Object.keys(mock.mock)).toEqual(['calls','contexts','instances','invocationCallOrder','settledResults','results','lastCall']);mock(1);expect(mock.mock.lastCall).toEqual([1]);expect(mock.mock.settledResults).toEqual([{type:'fulfilled',value:undefined}])});
test('Vitest continues observing Promise settlements',async()=>{const promise=Promise.resolve(42),then=promise.then;let observers=0;promise.then=function(...args){observers++;return Reflect.apply(then,this,args)};const mock=vi.fn(()=>promise);expect(mock()).toBe(promise);expect(observers).toBe(1);await promise;expect(mock.mock.settledResults).toEqual([{type:'fulfilled',value:42}])});

test('Vitest state descriptors and arrays stay independent across clear and reset', () => {
  const mock = vi.fn(value => value), other = vi.fn();
  const state = mock.mock;
  const keys = ['calls', 'contexts', 'instances', 'invocationCallOrder', 'settledResults', 'results'];
  const descriptor = Object.getOwnPropertyDescriptor(state, 'lastCall');
  expect(typeof descriptor.get).toBe('function');
  expect(descriptor.set).toBeUndefined();
  expect(descriptor.enumerable).toBe(true);
  expect(descriptor.configurable).toBe(true);
  expect(new Set(keys.map(key => state[key])).size).toBe(keys.length);
  for (const key of keys) expect(state[key]).not.toBe(other.mock[key]);
  mock(42);
  expect(descriptor.get()).toEqual([42]);
  mock.mockClear();
  expect(mock.mock).toBe(state);
  expect(descriptor.get()).toBeUndefined();
  expect(state.settledResults).toEqual([]);
  mock.mockReset();
  expect(mock.mock).toBe(state);
  expect(mock()).toBeUndefined();
});
