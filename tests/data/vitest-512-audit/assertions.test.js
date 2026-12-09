import * as V from 'vitest';
import {probe,assertion,error} from './probe.js';
const {expect,vi}=V;
probe('assert.throw-empty-string',()=>assertion(()=>expect(()=>{throw Error('boom');}).toThrow('')));
probe('assert.strict-sparse-arrays',()=>[assertion(()=>expect([,]).toEqual([undefined])),assertion(()=>expect([,]).toStrictEqual([undefined]))]);
probe('assert.error-cause',()=>[assertion(()=>expect(new Error('x',{cause:1})).toEqual(new Error('x',{cause:2}))),assertion(()=>expect(new Error('x',{cause:1})).toEqual(new Error('x',{cause:1})))]);
probe('assert.schema-synchronous',()=>{const schema={'~standard':{version:1,vendor:'audit',validate:value=>typeof value==='number'?{value}:{issues:[{message:'number'}]}}};return [assertion(()=>expect(3).toEqual(expect.schemaMatching(schema))),assertion(()=>expect('3').toEqual(expect.schemaMatching(schema)))];});
probe('assert.custom-asymmetric',()=>{expect.extend({toBeAuditEven:value=>({pass:value%2===0,message:()=> 'not even'})});return [assertion(()=>expect(4).toBeAuditEven()),assertion(()=>expect({n:4}).toEqual({n:expect.toBeAuditEven()}))];});
probe('assert.createExpect-local-count',context=>{const local=V.createExpect(context.task);local(1).toBe(1);return {count:local.getState().assertionCalls,different:local!==expect};});
probe('assert.poll-signal',async()=>{let kind;await expect.poll(({signal})=>{kind=signal instanceof AbortSignal;return 42;},{timeout:100,interval:1}).toBe(42);return kind;});
probe('assert.poll-pending-deadline',async()=>{let signal;const failed=await error(()=>expect.poll(context=>{signal=context.signal;return new Promise(()=>{});},{timeout:25,interval:1}).toBe(1));return {failed:failed!==null,aborted:signal?.aborted};});
probe('assert.poll-eventual',async()=>{let calls=0;await expect.poll(()=>++calls,{interval:1,timeout:100}).toBeGreaterThan(2);return calls;});
probe('assert.poll-async-matcher',async()=>{expect.extend({async toBeAsyncAudit(value){await Promise.resolve();return {pass:value===42,message:()=> 'not42'};}});await expect.poll(()=>42,{interval:1,timeout:100}).toBeAsyncAudit();return true;});
probe('assert.map-set-deep',()=>[assertion(()=>expect(new Map([[{x:1},{n:2}]])).toEqual(new Map([[{x:1},{n:2}]]))),assertion(()=>expect(new Set([{x:1}])).toEqual(new Set([{x:1}])))]);
probe('assert.subset-symbol',()=>{const key=Symbol.for('audit');return assertion(()=>expect({[key]:42,x:1}).toMatchObject({[key]:42}));});
probe('assert.promise-error-identity',async()=>{const e=Error('same');await expect(Promise.reject(e)).rejects.toBe(e);return true;});
probe('assert.soft-api',()=>typeof expect.soft);
probe('assert.poll-late-callback-deadline',async()=>({rejected:await error(()=>expect.poll(()=>new Promise(resolve=>setTimeout(()=>resolve(42),40)),{timeout:10,interval:1}).toBe(42))!==null}));
probe('assert.createExpect-global-count',context=>{const before=expect.getState().assertionCalls,local=V.createExpect(context.task);local(1).toBe(1);return {local:local.getState().assertionCalls,global:expect.getState().assertionCalls-before};});
probe('assert.createExpect-count-negation',context=>{const local=V.createExpect(context.task);local(1).not.toBe(2);return local.getState().assertionCalls;});
probe('assert.createExpect-custom-count',context=>{const local=V.createExpect(context.task);local.extend({toBeLocalAudit:n=>({pass:n===1,message:()=> 'not one'})});local(1).toBeLocalAudit();return local.getState().assertionCalls;});
probe('assert.poll-success-signal-not-aborted',async()=>{let signal;await expect.poll(c=>{signal=c.signal;return 1;},{timeout:50}).toBe(1);return signal.aborted;});
probe('assert.poll-retry-exception',async()=>{let n=0;await expect.poll(()=>{if(++n<2)throw Error('retry');return 1;},{timeout:100,interval:1}).toBe(1);return n;});
probe('assert.async-proxy-properties',async()=>{const promise=expect(Promise.resolve(1)).resolves.toBe(1);const tag=Object.prototype.toString.call(promise);let calls=0;await promise.finally(()=>calls++);return [tag,calls];});
probe('assert.createExpect-set-state',context=>{const local=V.createExpect(context.task);local.setState({extra:'own'});local.hasAssertions();local.assertions(1);local(1).toBe(1);return [local.getState().extra,local.getState().isExpectingAssertions,local.getState().expectedAssertionsNumber];});
probe('assert.async-failure-stack',()=>error(()=>expect(Promise.resolve(1)).resolves.toBe(2)));
probe('assert.async-rejected-instead-of-resolved',()=>error(()=>expect(Promise.reject(Error('sentinel'))).resolves.toBe(1)));
probe('assert.async-resolved-instead-of-rejected',()=>error(()=>expect(Promise.resolve(1)).rejects.toBe(1)));
probe('assert.async-primitive-throw',()=>{expect.extend({toThrowPrimitive(){throw 'primitive';}});return error(()=>expect(Promise.resolve(1)).resolves.toThrowPrimitive());});
probe('assert.throw-missing-error',()=>[assertion(()=>expect(()=>{}).toThrow('error')),assertion(()=>expect(()=>{}).not.toThrow('error'))]);
probe('assert.async-error-without-stack',async()=>{const RealError=Error;vi.stubGlobal('Error',class extends RealError{constructor(...args){super(...args);delete this.stack;}});expect.extend({toThrowStackless(){throw new Error('stackless sentinel');}});try{return await error(()=>expect(Promise.resolve(1)).resolves.toThrowStackless());}finally{vi.unstubAllGlobals();}});

probe('bench.matcher-surface',()=>['toBeFasterThan','toBeSlowerThan'].map(name=>[typeof expect[name],typeof expect.not[name],typeof expect(1)[name]]));
for(const method of ['toBeFasterThan','toBeSlowerThan']) {
 for(const row of [{a:1,b:2},{a:2,b:1},{a:1,b:1},{a:1,b:2,delta:0.75},{a:2,b:1,delta:2}]) {
  probe('bench.matcher-'+method+'-'+JSON.stringify(row),()=>{
   const actual={latency:{mean:row.a},throughput:{mean:1000/row.a}},expected={latency:{mean:row.b},throughput:{mean:1000/row.b}};
   const check=fn=>{try{fn();return 'pass';}catch(error){return [error.name,error.message];}};
   return [check(()=>expect(actual)[method](expected,{delta:row.delta})),check(()=>expect(actual).not[method](expected,{delta:row.delta})),expect[method](expected,{delta:row.delta}).asymmetricMatch(actual),expect.not[method](expected,{delta:row.delta}).asymmetricMatch(actual)];
  });
 }
 for(const actual of [null,{}, {latency:{mean:'bad'}}]) probe('bench.matcher-invalid-'+method+'-'+JSON.stringify(actual),()=>error(()=>expect(actual)[method]({latency:{mean:1}})));
 probe('bench.matcher-invalid-expected-'+method,()=>error(()=>expect({latency:{mean:1}})[method](null)));
}
