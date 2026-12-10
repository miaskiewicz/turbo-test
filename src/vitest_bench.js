// Use Vitest's benchmark engine, with a host clock independent of fake timers.
const __v5BenchRegistration = Symbol('benchmark registration');
const __v5BenchNodeTarget=globalThis.EventTarget, __v5BenchNodeEvent=globalThis.Event;
const __v5BenchHostTarget=__hostEventTarget(), __v5BenchHostEvent=__hostEvent();
function __v5LoadBenchEngine() {
  const node=globalThis.__ttEnvName==='node';
  return globalThis.__ttLoadBenchmarkEngine(node?__v5BenchNodeTarget:__v5BenchHostTarget,node?__v5BenchNodeEvent:__v5BenchHostEvent);
}
function __v5CheckBenchmark() {
  if (process.env.TURBO_BENCH !== '1') throw new Error('Cannot use the bench test-context fixture within a regular test run. Move this code to a benchmark file.');
}
function __v5BenchArgs(a,b) {
  if (typeof a==='function') {
    if (b!==undefined) throw new TypeError('Pass benchmark options before the function');
    return {fn:a,fnOpts:undefined};
  }
  if (typeof b!=='function') throw new TypeError('bench requires a function');
  const {writeResult,perProject,...options}=a;
  return {fn:b,fnOpts:writeResult===undefined && perProject===undefined?a:(Object.keys(options).length?options:undefined),writeResult,perProject};
}
function __v5BenchName(name) {return typeof name==='function'?(name.name || '<anonymous>'):name;}
function __v5BenchModule(spec) {return globalThis.__nativeRequire(globalThis.__dirnameOf(globalThis.__ttFile),spec);}
function __v5BenchProvider(spec) {
  const path=__v5BenchModule('node:path');
  const provider=spec.startsWith('.')?path.resolve(__ttConfig.root || process.cwd(),spec):spec;
  let module;
  try {module=__v5BenchModule(provider);}
  catch(cause) {throw new Error('Failed to load benchmark provider from "'+provider+'".',{cause});}
  if (module.default==null) throw new Error('Benchmark provider loaded from "'+provider+'" did not have a default export.');
  return module.default;
}
async function __v5BenchRun(context,registrations,options) {
  const config=__ttConfig.benchmark || {};
  if (config.provider) {
    const provider=__v5BenchProvider(config.provider);
    return provider.run({test:context.task,config,registrations,options});
  }
  const {Bench}=__v5LoadBenchEngine();
  const engine=new Bench({signal:context.signal,retainSamples:config.retainSamples,...options,now:()=>globalThis.__ttUptime()*1000});
  for (const registration of registrations) engine.add(registration.name,registration.fn,registration.fnOpts);
  await engine.run();
  return __v5BenchResults(engine.tasks);
}
function __v5BenchResults(tasks) {
  const errors=tasks.filter(task=>task.result.state==='errored').map(task=>task.result.error);
  if (errors.length===1) throw errors[0];
  if (errors.length) throw new AggregateError(errors,'Some benchmarks failed');
  return tasks.map(task=>{
    if (task.result.state!=='completed') throw new Error('Benchmark did not complete: '+task.name);
    return {...task.result,name:task.name};
  });
}
function __v5BenchFromStore(result) {return result.fromStore?{fromStore:true}:{};}
function __v5BenchMetadata(registrations) {return new Map(registrations.filter(registration=>registration.perProject).map(registration=>[registration.name,{perProject:true}]));}
function __v5BenchRecord(context,results,options,metadata=new Map()) {
  const tasks=results.map(result=>({name:result.name,latency:result.latency,throughput:result.throughput,period:result.period,totalTime:result.totalTime,rank:0,...metadata.get(result.name),...(__v5BenchFromStore(result))}));
  tasks.sort((a,b)=>a.latency.mean-b.latency.mean).forEach((task,index)=>{task.rank=index+1;});
  context.task.benchmarks.push({name:options?.name ?? context.task.fullTestName,tasks});
}
async function __v5BenchBaseline(source) {
  if (typeof source==='function') return source();
  const fs=__v5BenchModule('node:fs');
  return JSON.parse(fs.readFileSync(source,'utf8'));
}
function __v5BenchWrite(context,registration,result) {
  if (!registration.writeResult) return;
  const file=registration.writeResult.replace(/\$\{projectName\}/g,__ttConfig.name || '');
  const fs=__v5BenchModule('node:fs'),path=__v5BenchModule('node:path');
  fs.mkdirSync(path.dirname(file),{recursive:true});
  const {latency,throughput,period,totalTime}=result;
  fs.writeFileSync(file,JSON.stringify({latency,throughput,period,totalTime},null,2));
}
function __v5CreateBench(context) {
  const pending=new Set();
  const bench=(name,a,b)=>{
    __v5CheckBenchmark();
    const registration={[__v5BenchRegistration]:true,name:__v5BenchName(name),...__v5BenchArgs(a,b)};
    registration.run=async options=>{
      pending.delete(registration);
      const results=await __v5BenchRun(context,[registration],options);
      const result=new Map(results.map(value=>[value.name,value])).get(registration.name);
      if (!result) throw new Error('benchmark provider did not return a result for "'+registration.name+'"');
      __v5BenchRecord(context,[result],options,__v5BenchMetadata([registration]));
      __v5BenchWrite(context,registration,result);
      return result;
    };
    pending.add(registration);
    return registration;
  };
  bench.from=(name,source)=>{
    __v5CheckBenchmark();
    if (!['string','function'].includes(typeof name)) throw new TypeError('bench.from requires a name');
    if (!['string','function'].includes(typeof source)) throw new TypeError('bench.from requires a path or a function');
    const registration={[__v5BenchRegistration]:true,name:__v5BenchName(name),source};
    registration.run=async()=>{
      pending.delete(registration);
      const result=await __v5BenchBaseline(source);
      __v5BenchRecord(context,[{...result,name:registration.name,fromStore:true}],undefined);
      return result;
    };
    pending.add(registration);
    return registration;
  };
  bench.compare=(...args)=>__v5BenchCompare(context,args,pending);
  context.onTestFinished(()=>{
    if (pending.size) console.warn('Benchmarks registered but never run: '+[...pending].map(value=>value.name).join(', '));
  });
  return bench;
}
async function __v5BenchCompare(context,args,pending) {
  __v5CheckBenchmark();
  const options=__v5BenchCompareOptions(args);
  for (const registration of args) pending.delete(registration);
  if (args.length<2) throw new SyntaxError('bench.compare requires at least two benchmarks');
  if (args.some(value=>!value?.[__v5BenchRegistration])) throw new SyntaxError('bench.compare requires benchmark registrations');
  const runnable=args.filter(value=>!value.source),results=runnable.length?await __v5BenchRun(context,runnable,options):[];
  const stored=new Map(results.map(value=>[value.name,value]));
  for (const registration of args.filter(value=>value.source)) {
    const result=await __v5BenchBaseline(registration.source);
    stored.set(registration.name,result);
    results.push({...result,name:registration.name,fromStore:true});
  }
  __v5BenchRecord(context,results,options,__v5BenchMetadata(runnable));
  for (const registration of runnable) __v5BenchWrite(context,registration,stored.get(registration.name));
  return {get(name){if(!stored.has(name))throw new Error('task "'+name+'" was not defined');return stored.get(name);}};
}
function __v5BenchCompareOptions(args) {
  const last=args.at(-1);
  return last && typeof last==='object' && !last[__v5BenchRegistration]?args.pop():undefined;
}
function __v5IsBenchResult(value) {
  return typeof value==='object' && value!==null && 'latency' in value && typeof value.latency?.mean==='number';
}
function __v5BenchObserved(relation,direction) {
  if (direction<0) return Number(relation)>0?relation+'% slower':'only '+Math.abs(Number(relation))+'% faster';
  return Number(relation)<0?Math.abs(Number(relation))+'% faster':'only '+relation+'% slower';
}
function __v5BenchExpectation(direction,relation,delta,pass) {
  const adjective=direction<0?'faster':'slower';
  if (pass) return 'Expected to not be '+adjective+', but was '+(direction<0?Math.abs(Number(relation)):relation)+'% '+adjective+'.';
  const minimum=delta>0?' by at least '+(delta*100).toFixed(0)+'%':'';
  return 'Expected to be '+adjective+minimum+', but was '+__v5BenchObserved(relation,direction)+'.';
}
function __v5BenchMessage(method,direction,actual,expected,delta,pass,utils) {
  const relation=((actual.latency.mean-expected.latency.mean)/expected.latency.mean*100).toFixed(2);
  const ops=value=>value.toLocaleString('en-US',{minimumFractionDigits:2,maximumFractionDigits:2});
  const hint=utils.matcherHint('.'+(pass?'not.':'')+method);
  return hint+'\n\n'+__v5BenchExpectation(direction,relation,delta,pass)+'\n\nReceived: '+utils.RECEIVED_COLOR(ops(actual.throughput.mean))+' ops/sec\nExpected: '+utils.EXPECTED_COLOR(ops(expected.throughput.mean))+' ops/sec\n';
}
function __v5BenchMatcher(method,direction,actual,expected,options,utils) {
  const delta=options?.delta ?? 0;
  if (!__v5IsBenchResult(actual)) throw new TypeError(utils.matcherHint('.'+method)+' expects the actual value to be a benchmark result.');
  if (!__v5IsBenchResult(expected)) throw new TypeError(utils.matcherHint('.'+method)+' expects the expected value to be a benchmark result.');
  const threshold=expected.latency.mean*(1+direction*delta);
  const pass=direction<0?actual.latency.mean<threshold:actual.latency.mean>threshold;
  return {pass,message:()=>__v5BenchMessage(method,direction,actual,expected,delta,pass,utils)};
}
expect.extend({
  toBeFasterThan(actual,expected,options) {return __v5BenchMatcher('toBeFasterThan',-1,actual,expected,options,this.utils);},
  toBeSlowerThan(actual,expected,options) {return __v5BenchMatcher('toBeSlowerThan',1,actual,expected,options,this.utils);},
});
