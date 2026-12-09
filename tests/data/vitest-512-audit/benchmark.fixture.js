import {test,expect} from 'vitest';
import {record,error} from './probe.js';
function probe(name,operation){test(name,async({bench,task,signal})=>record(name,await operation({bench,task,signal})));}
const options={time:1,iterations:3,warmup:false};
probe('bench.loader-keeps-event-intrinsics',async({bench})=>{
 const event=globalThis.Event,target=globalThis.EventTarget;
 globalThis.Event=undefined;globalThis.EventTarget=undefined;
 try{return (await bench('intrinsics',()=>1).run(options)).state;}
 finally{globalThis.Event=event;globalThis.EventTarget=target;}
});
probe('bench.measured-run',async({bench,task})=>{
 let calls=0;const fn=()=>{calls++;};
 const registration=bench('add',fn),result=await registration.run(options);
 return {name:result.name,state:result.state,calls:calls>=3,latency:typeof result.latency.mean,throughput:typeof result.throughput.mean,recorded:task.benchmarks.length,fn:registration.fn===fn};
});
probe('bench.event-brands',async({bench})=>{
 let brands;
 await bench('brands',{beforeAll(){const target=this;brands=[this instanceof EventTarget];this.addEventListener('complete',event=>brands.push(event instanceof Event,event.target===target));}},()=>1).run(options);
 return brands;
});
probe('bench.options-identity',async({bench})=>{const fnOptions={beforeEach(){}};const registration=bench('configured',fnOptions,()=>1);await registration.run(options);return registration.fnOpts===fnOptions;});
probe('bench.bad-options-order',({bench})=>error(()=>bench('bad',()=>1,{})));
probe('bench.missing-function',({bench})=>error(()=>bench('bad',{})));
probe('bench.throwing-function',({bench})=>error(()=>bench('error',()=>{throw new RangeError('sentinel');}).run(options)));
probe('bench.async-function',async({bench})=>{let called=0;const result=await bench('async',async()=>{await Promise.resolve();called++;}).run(options);return [result.state,called>=3];});
probe('bench.compare',async({bench,task})=>{const result=await bench.compare(bench('one',()=>1),bench('two',()=>2),options);return [result.get('one').name,result.get('two').state,task.benchmarks.at(-1).tasks.map(item=>item.rank),await error(()=>result.get('missing'))];});
probe('bench.compare-arity',({bench})=>error(()=>bench.compare(bench('one',()=>1))));
probe('bench.compare-invalid-registration',({bench})=>error(()=>bench.compare({},bench('one',()=>1),options)));
probe('bench.baseline-function',async({bench,task})=>{const baseline={latency:{mean:1},throughput:{mean:1000},period:1,totalTime:2};const result=await bench.from('stored',()=>baseline).run();return [result===baseline,task.benchmarks.at(-1).tasks[0].name];});
probe('bench.baseline-invalid-name',({bench})=>error(()=>bench.from(1,()=>({}))));
probe('bench.baseline-invalid-source',({bench})=>error(()=>bench.from('bad',42)));
probe('bench.function-name',async({bench})=>{function Named(){}const result=await bench(Named,()=>1).run(options);return result.name;});
probe('bench.anonymous-name',async({bench})=>{const name=()=>{};Object.defineProperty(name,'name',{value:''});const result=await bench(name,()=>1).run(options);return result.name;});
probe('bench.per-project',async({bench,task})=>{const registration=bench('project',{perProject:true},()=>1);await registration.run(options);return [registration.fnOpts,task.benchmarks.at(-1).tasks[0].perProject];});
probe('bench.write-result',async({bench})=>{const fs=await import('node:fs');const registration=bench('stored',{writeResult:'bench-results/value-${projectName}.json'},()=>1);await registration.run(options);const stored=JSON.parse(fs.readFileSync('bench-results/value-.json','utf8'));return [registration.fnOpts,typeof stored.latency.mean,typeof stored.throughput.mean];});
probe('bench.write-with-function-options',async({bench})=>{const fs=await import('node:fs');const registration=bench('stored',{writeResult:'bench-results/with-options.json',beforeEach(){}},()=>1);await registration.run(options);return [Object.keys(registration.fnOpts),fs.existsSync('bench-results/with-options.json')];});
probe('bench.two-failures',({bench})=>error(()=>bench.compare(bench('first',()=>{throw Error('one');}),bench('second',()=>{throw Error('two');}),options)));
probe('bench.aborted',({bench})=>error(()=>bench('aborted',()=>1).run({...options,signal:AbortSignal.abort()})));
probe('bench.baseline-path',async({bench})=>{const fs=await import('node:fs');const data={latency:{mean:1},throughput:{mean:2},period:1,totalTime:2};fs.writeFileSync('baseline.json',JSON.stringify(data));return (await bench.from('stored','baseline.json').run()).period;});
probe('bench.baselines-only',async({bench,task})=>{const data={latency:{mean:1},throughput:{mean:2},period:1,totalTime:2};const storage=await bench.compare(bench.from('one',()=>data),bench.from('two',()=>data));return [storage.get('one')===data,task.benchmarks.at(-1).tasks.map(task=>task.fromStore)];});
probe('bench.unused-registration',({bench})=>typeof bench('unused',()=>1).run);
