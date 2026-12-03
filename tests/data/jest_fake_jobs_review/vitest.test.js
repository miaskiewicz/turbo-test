import {vi,test,expect,afterEach} from 'vitest';
const realNextTick=process.nextTick,realQueueMicrotask=queueMicrotask;
afterEach(()=>vi.useRealTimers());
test('Vitest default leaves nextTick and queueMicrotask real',()=>{
 vi.useFakeTimers();expect(process.nextTick).toBe(realNextTick);expect(queueMicrotask).toBe(realQueueMicrotask);const log=[];process.nextTick(()=>log.push('tick'));queueMicrotask(()=>log.push('micro'));vi.runAllTicks();expect(log).toEqual([]);
});
test('Vitest explicit job selectors queue and count both kinds',()=>{
 vi.useFakeTimers({toFake:['nextTick','queueMicrotask']});const log=[];process.nextTick(()=>log.push('tick'));queueMicrotask(()=>log.push('micro'));expect(vi.getTimerCount()).toBe(2);expect(vi.runAllTicks()).toBe(vi);expect(log).toEqual(['tick','micro']);expect(vi.getTimerCount()).toBe(0);
});
test('Vitest explicit fake jobs preserve thrown value',()=>{
 vi.useFakeTimers({toFake:['nextTick','queueMicrotask']});const sentinel=new Error('fake job');let got;queueMicrotask(()=>{throw sentinel});try{vi.runAllTicks()}catch(error){got=error}expect(got).toBe(sentinel);
});
test('Vitest clear/restore discards only fake jobs',async()=>{
 vi.useFakeTimers({toFake:['nextTick','queueMicrotask']});const log=[];queueMicrotask(()=>log.push('old'));vi.clearAllTimers();vi.runAllTicks();expect(log).toEqual([]);process.nextTick(()=>log.push('later'));vi.useRealTimers();expect(process.nextTick).toBe(realNextTick);expect(queueMicrotask).toBe(realQueueMicrotask);await Promise.resolve();expect(log).toEqual([]);
});
