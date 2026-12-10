'use strict';
function state(){return {calls:[],contexts:[],instances:[],invocationCallOrder:[],results:[]}}
test('Jest direct mocks use mockConstructor function name independent of implementation',()=>{function named(a,b){return a+b}expect(jest.fn().name).toBe('mockConstructor');const mock=jest.fn(named);expect(mock.name).toBe('mockConstructor');expect(mock.length).toBe(2);mock.mockName('label');expect(mock.name).toBe('mockConstructor');expect(mock.getMockName()).toBe('label')});
test('Jest spy function name does not replace mock label or original restoration',()=>{const object={method(){return 1}},original=object.method;const spy=jest.spyOn(object,'method');expect(spy.name).toBe('mockConstructor');expect(spy.getMockName()).toBe('jest.fn()');spy.mockRestore();expect(object.method).toBe(original);expect(object.method.name).toBe('method')});
test('Jest generated mock retains source function name',()=>{const mock=jest.createMockFromModule('node:path').basename;expect(mock.name).toBe('basename');expect(mock.getMockName()).toBe('jest.fn()')});
test('Jest mock descriptor exposes getter and setter',()=>{const mock=jest.fn();const descriptor=Object.getOwnPropertyDescriptor(mock,'mock');expect(typeof descriptor.get).toBe('function');expect(typeof descriptor.set).toBe('function');expect(descriptor.enumerable).toBe(true);expect(descriptor.configurable).toBe(false)});
test('assigning valid standard Jest state preserves object and call records',()=>{const mock=jest.fn(x=>x+1),replacement=state();replacement.marker=42;mock.mock=replacement;expect(mock.mock).toBe(replacement);expect(mock(3)).toBe(4);expect(mock.mock).toBe(replacement);expect(replacement.calls).toEqual([[3]]);expect(replacement.contexts).toEqual([undefined]);expect(replacement.results).toEqual([{type:'return',value:4}]);expect(mock.mock.lastCall).toEqual([3]);expect(replacement.marker).toBe(42);expect(Object.hasOwn(replacement,'settledResults')).toBe(false)});
test('assigned state records thrown identity and returned Promise without settledResults field',async()=>{const sentinel=Error('sentinel'),promise=Promise.resolve(2),replacement=state(),mock=jest.fn().mockImplementationOnce(()=>{throw sentinel}).mockReturnValueOnce(promise);mock.mock=replacement;expect(()=>mock()).toThrow(sentinel);expect(mock()).toBe(promise);await promise;expect(replacement.results).toEqual([{type:'throw',value:sentinel},{type:'return',value:promise}]);expect(Object.hasOwn(replacement,'settledResults')).toBe(false)});
test('clearing assigned state replaces it without modifying retained history',()=>{const replacement=state(),mock=jest.fn(x=>x);mock.mock=replacement;mock(1);mock.mockClear();expect(mock.mock).not.toBe(replacement);expect(replacement.calls).toEqual([[1]]);expect(mock.mock.calls).toEqual([]);mock(2);expect(replacement.calls).toEqual([[1]]);expect(mock.mock.lastCall).toEqual([2])});
test('assigning another mock state shares history until one mock clears',()=>{const a=jest.fn(x=>x),b=jest.fn(x=>x+1);a(1);b.mock=a.mock;expect(b(2)).toBe(3);expect(a.mock).toBe(b.mock);expect(a.mock.calls).toEqual([[1],[2]]);b.mockClear();expect(a.mock.calls).toEqual([[1],[2]]);expect(b.mock.calls).toEqual([])});
test('state replacement inside implementation completes only prior incomplete record',()=>{const replacement=state();let previous;const mock=jest.fn(()=>{previous=mock.mock;mock.mock=replacement;expect(previous.results[0].type).toBe('incomplete');return 42});expect(mock()).toBe(42);expect(mock.mock).toBe(replacement);expect(replacement.results).toEqual([]);expect(previous.results).toEqual([{type:'return',value:42}])});
test('Jest strict call wrappers preserve absent null primitive and explicit global receivers',()=>{const mock=jest.fn(function(){'use strict';return this});expect(mock()).toBeUndefined();expect(mock.call(null)).toBe(null);expect(mock.call(2)).toBe(2);expect(mock.call(globalThis)).toBe(globalThis);expect(mock.mock.contexts).toEqual([undefined,null,2,globalThis]);expect(mock.mock.instances).toEqual([undefined,null,2,globalThis])});
test('Jest spy implementation preserves null and primitive receiver values',()=>{const original=function(){'use strict';return this},object={method:original};const spy=jest.spyOn(object,'method'),implementation=spy.getMockImplementation();expect(implementation()).toBeUndefined();expect(implementation.call(null)).toBe(null);expect(implementation.call(2)).toBe(2);expect(spy.call(null)).toBe(null);expect(spy.call(2)).toBe(2);spy.mockRestore();expect(object.method).toBe(original)});
test('Jest argument-specific dispatch preserves exact receivers',()=>{const mock=jest.fn(function(){'use strict';return this}),branch=mock.whenCalledWith('x').mockImplementation(function(){'use strict';return this});expect(mock.call(null,'x')).toBe(null);expect(mock.call(2,'x')).toBe(2);expect(mock.call(globalThis,'x')).toBe(globalThis);expect(branch.mock.contexts).toEqual([null,2,globalThis]);expect(mock.call(null,'fallback')).toBe(null)});
test('assigned state records allocated constructor receiver',()=>{const replacement=state();const mock=jest.fn(function(value){this.value=value});mock.mock=replacement;const instance=new mock(42);expect(instance.value).toBe(42);expect(mock.mock).toBe(replacement);expect(replacement.instances).toEqual([instance]);expect(replacement.contexts).toEqual([instance]);expect(replacement.results).toEqual([{type:'return',value:undefined}])});
test('assigned state updates seeded lastCall and preserves unrelated fields',()=>{const replacement={...state(),calls:[[1]],lastCall:['stale'],marker:42};const mock=jest.fn(x=>x);mock.mock=replacement;expect(mock.mock.lastCall).toEqual([1]);mock(2);expect(mock.mock.lastCall).toEqual([2]);expect(replacement.marker).toBe(42)});
test('Jest mock state has standard keys before and after the first call',()=>{const mock=jest.fn();expect(Object.keys(mock.mock)).toEqual(['calls','contexts','instances','invocationCallOrder','results']);mock(1);expect(Object.keys(mock.mock)).toEqual(['calls','contexts','instances','invocationCallOrder','results','lastCall']);expect(mock.mock.lastCall).toEqual([1]);mock.mockClear();expect(Object.keys(mock.mock)).toEqual(['calls','contexts','instances','invocationCallOrder','results'])});
test('Jest mock does not attach a settlement observer to returned Promise',async()=>{const promise=Promise.resolve(42),then=promise.then;let observers=0;promise.then=function(...args){observers++;return Reflect.apply(then,this,args)};const mock=jest.fn(()=>promise);expect(mock()).toBe(promise);expect(observers).toBe(0);expect(await promise).toBe(42)});

test('Jest fresh and cleared state arrays have independent writable data descriptors', () => {
  const keys = ['calls', 'contexts', 'instances', 'invocationCallOrder', 'results'];
  const a = jest.fn(value => value), b = jest.fn();
  const before = a.mock;
  function check(state) {
    expect(Reflect.ownKeys(state)).toEqual(keys);
    expect(new Set(keys.map(key => state[key])).size).toBe(keys.length);
    for (const key of keys) {
      expect(Object.getOwnPropertyDescriptor(state, key)).toEqual({
        value: [], writable: true, enumerable: true, configurable: true,
      });
    }
  }
  check(before);
  check(b.mock);
  for (const key of keys) expect(before[key]).not.toBe(b.mock[key]);
  a(42);
  expect(Object.getOwnPropertyDescriptor(a.mock, 'lastCall')).toEqual({
    value: [42], writable: true, enumerable: true, configurable: true,
  });
  a.mockClear();
  check(a.mock);
  for (const key of keys) expect(a.mock[key]).not.toBe(before[key]);
  expect(before.calls).toEqual([[42]]);
  expect(before.results).toEqual([{type: 'return', value: 42}]);
  a.mockReset();
  check(a.mock);
  expect(a()).toBeUndefined();
});
