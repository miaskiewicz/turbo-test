const realNextTick=process.nextTick, realQueueMicrotask=queueMicrotask;
afterEach(()=>{jest.useRealTimers()});
test('fake nextTick callback exceptions propagate from runAllTicks',()=>{
 jest.useFakeTimers();const sentinel=new Error('tick sentinel');process.nextTick(()=>{throw sentinel});expect(()=>jest.runAllTicks()).toThrow(sentinel);
});
test('fake queueMicrotask callback exceptions propagate from runAllTicks',()=>{
 jest.useFakeTimers();const sentinel=new Error('microtask sentinel');queueMicrotask(()=>{throw sentinel});expect(()=>jest.runAllTicks()).toThrow(sentinel);
});
test('runAllTimers drains queued ticks before advancing timers',()=>{
 jest.useFakeTimers();const log=[];setTimeout(()=>log.push('timer'),0);process.nextTick(()=>log.push('tick'));jest.runAllTimers();expect(log).toEqual(['tick','timer']);
});
test('fake jobs share FIFO ordering and nextTick arguments',()=>{
 jest.useFakeTimers();const log=[];queueMicrotask(()=>log.push('micro'));process.nextTick((a,b)=>{log.push(a+b);queueMicrotask(()=>log.push('nested'))},2,3);jest.runAllTicks();expect(log).toEqual(['micro',5,'nested']);
});
test('fake job count includes both microtask APIs and empties on drain',()=>{
 jest.useFakeTimers();process.nextTick(()=>{});queueMicrotask(()=>{});expect(jest.getTimerCount()).toBe(2);jest.runAllTicks();expect(jest.getTimerCount()).toBe(0);
});
test('throwing job preserves the queue for a later explicit drain',()=>{
 jest.useFakeTimers();const log=[],sentinel=new Error('retained');process.nextTick(()=>{log.push('bad');throw sentinel});queueMicrotask(()=>log.push('later'));
 expect(()=>jest.runAllTicks()).toThrow(sentinel);expect(jest.getTimerCount()).toBe(2);expect(log).toEqual(['bad']);
 expect(()=>jest.runAllTicks()).toThrow(sentinel);expect(log).toEqual(['bad','bad']);jest.clearAllTimers();expect(jest.getTimerCount()).toBe(0);
});
test('clearAllTimers drops fake jobs without running them',()=>{
 jest.useFakeTimers();const log=[];process.nextTick(()=>log.push('tick'));queueMicrotask(()=>log.push('micro'));jest.clearAllTimers();jest.runAllTicks();expect(log).toEqual([]);expect(jest.getTimerCount()).toBe(0);
});
test('useRealTimers restores function identities and drops queued fake jobs',async()=>{
 jest.useFakeTimers();expect(process.nextTick).not.toBe(realNextTick);expect(queueMicrotask).not.toBe(realQueueMicrotask);
 const log=[];process.nextTick(()=>log.push('tick'));queueMicrotask(()=>log.push('micro'));jest.useRealTimers();expect(process.nextTick).toBe(realNextTick);expect(queueMicrotask).toBe(realQueueMicrotask);await Promise.resolve();expect(log).toEqual([]);
});
test('doNotFake leaves real jobs out of runAllTicks',()=>{
 jest.useFakeTimers({doNotFake:['nextTick','queueMicrotask']});expect(process.nextTick).toBe(realNextTick);expect(queueMicrotask).toBe(realQueueMicrotask);
 const log=[];process.nextTick(()=>log.push('tick'));queueMicrotask(()=>log.push('micro'));jest.runAllTicks();expect(log).toEqual([]);
});
for(const method of ['advanceTimersByTime','runAllTimers','runOnlyPendingTimers','advanceTimersToNextTimer'])test(method+' drains jobs with no timers',()=>{
 jest.useFakeTimers();const log=[];process.nextTick(()=>log.push('tick'));queueMicrotask(()=>log.push('micro'));jest[method](method.includes('ByTime')?0:undefined);expect(log).toEqual(['tick','micro']);
});
for(const method of ['advanceTimersByTimeAsync','runAllTimersAsync','runOnlyPendingTimersAsync','advanceTimersToNextTimerAsync'])test(method+' drains jobs with no timers',async()=>{
 jest.useFakeTimers();const log=[];process.nextTick(()=>log.push('tick'));queueMicrotask(()=>log.push('micro'));await jest[method](method.includes('ByTime')?0:undefined);expect(log).toEqual(['tick','micro']);
});
for(const method of ['advanceTimersByTimeAsync','runAllTimersAsync','runOnlyPendingTimersAsync','advanceTimersToNextTimerAsync'])test(method+' preserves promise/fake-job/timer phases',async()=>{
 jest.useFakeTimers();const log=[];process.nextTick(()=>log.push('tick'));queueMicrotask(()=>log.push('micro'));Promise.resolve().then(()=>log.push('promise'));setTimeout(()=>log.push('timer'),0);await jest[method](method.includes('ByTime')?0:undefined);
 expect(log).toEqual(method==='advanceTimersToNextTimerAsync'?['promise','timer','tick','micro']:['promise','tick','micro','timer']);
});
test('timer callback fake jobs run before the next timer',()=>{
 jest.useFakeTimers();const log=[];setTimeout(()=>{log.push('first');queueMicrotask(()=>log.push('micro'));process.nextTick(()=>log.push('tick'))},0);setTimeout(()=>log.push('second'),0);jest.runAllTimers();expect(log).toEqual(['first','micro','tick','second']);
});
test('primitive job throws retain their value',()=>{
 jest.useFakeTimers();let got='missing';process.nextTick(()=>{throw 42});try{jest.runAllTicks()}catch(error){got=error}expect(got).toBe(42);
});
test('advance aborts on an initial job failure before running timers',()=>{
 jest.useFakeTimers({now:0});let fired=false;const sentinel=new Error('initial job');process.nextTick(()=>{throw sentinel});setTimeout(()=>{fired=true},5);expect(()=>jest.advanceTimersByTime(10)).toThrow(sentinel);expect(fired).toBe(false);expect(Date.now()).toBe(0);
});

test('automatic nextAsync mode also delivers fake jobs without timers',async()=>{
 jest.useFakeTimers();jest.setTimerTickMode({mode:'nextAsync'});const value=await new Promise(resolve=>process.nextTick(resolve,42));expect(value).toBe(42);jest.setTimerTickMode({mode:'manual'});
});

test('legacy nextTick faking keeps queueMicrotask real and propagates strict tick errors',()=>{
 jest.useFakeTimers({legacyFakeTimers:true});expect(process.nextTick).not.toBe(realNextTick);expect(queueMicrotask).toBe(realQueueMicrotask);
 const log=[];process.nextTick(value=>log.push(value),42);jest.runAllTicks();expect(log).toEqual([42]);
 const sentinel=new Error('legacy tick');process.nextTick(()=>{throw sentinel});process.nextTick(()=>log.push('later'));expect(()=>jest.runAllTicks()).toThrow(sentinel);expect(jest.getTimerCount()).toBe(1);jest.runAllTicks();expect(log).toEqual([42,'later']);
});
test('legacy runAllTimers drains ticks around timers and clearAllTimers preserves ticks',()=>{
 jest.useFakeTimers({legacyFakeTimers:true});const log=[];process.nextTick(()=>log.push('tick'));setTimeout(()=>{log.push('first');process.nextTick(()=>log.push('nested tick'))},0);setTimeout(()=>log.push('second'),1);jest.runAllTimers();expect(log).toEqual(['tick','first','nested tick','second']);
 process.nextTick(()=>log.push('retained'));jest.clearAllTimers();jest.runAllTicks();expect(log).toEqual(['tick','first','nested tick','second','retained']);
});
test('legacy ticks still deliver asynchronously and real timer restoration keeps selectors',async()=>{
 jest.useFakeTimers({legacyFakeTimers:true});expect(await new Promise(resolve=>process.nextTick(resolve,42))).toBe(42);jest.useRealTimers();expect(process.nextTick).toBe(realNextTick);expect(queueMicrotask).toBe(realQueueMicrotask);
});
