// A yielded fixture stays live until its owning scope ends.
const __v5FixtureDescriptors = new WeakMap();
const __v5FileFixtures = new Map();
const __v5WorkerFixtures = new Map();
const __v5FixtureError=class FixtureDependencyError extends Error {name='FixtureDependencyError';};
function __v5Deferred() {
  let resolve,reject;
  const promise=new Promise((yes,no)=>{resolve=yes;reject=no;});
  return {promise,resolve,reject};
}
function __v5FixturePair(raw) {
  return Array.isArray(raw) && raw.length>=2 && __v5FixtureOptions(raw[1]);
}
function __v5FixtureOptions(value) {
  return value!==null && typeof value==='object' && ['auto','scope','injected'].some(key=>Object.hasOwn(value,key));
}
function __v5FixtureEntry(name,raw) {
  const pair=__v5FixturePair(raw),options=pair?raw[1]:{};
  let value=pair?raw[0]:raw;
  const scope=options.scope || 'test';
  if (!['test','file','worker'].includes(scope)) throw new __v5FixtureError('The "'+name+'" fixture has unknown scope "'+scope+'".');
  if (options.injected) value=globalThis.__ttInject(name) ?? value;
  return {name,raw,value,scope,auto:options.auto===true,injected:options.injected===true};
}
function __v5FixtureDescriptor(name,raw) {
  if (raw===null || !['object','function'].includes(typeof raw)) return __v5FixtureEntry(name,raw);
  let names=__v5FixtureDescriptors.get(raw);
  if (!names) {names=new Map();__v5FixtureDescriptors.set(raw,names);}
  if (!names.has(name)) names.set(name,__v5FixtureEntry(name,raw));
  return names.get(name);
}
function __v5FixtureOverrideErrors(name,parent,next) {
  const errors=[];
  if (parent.scope!==next.scope) errors.push(new __v5FixtureError('The "'+name+'" fixture was already registered with a "'+next.scope+'" scope.'));
  if (parent.auto!==next.auto) errors.push(new __v5FixtureError('The "'+name+'" fixture was already registered as { auto: '+next.auto+' }.'));
  return errors;
}
function __v5FixtureMergeValue(name,raw,parent,errors) {
  if (!parent) return raw;
  if (__v5FixturePair(raw)) {
    errors.push(...__v5FixtureOverrideErrors(name,parent,__v5FixtureDescriptor(name,raw)));
    return raw;
  }
  const wrapped=[raw,{scope:parent.scope,auto:parent.auto,injected:parent.injected}];
  __v5FixtureDescriptors.set(wrapped,new Map([[name,{...parent,raw:wrapped,value:raw}]]));
  return wrapped;
}
function __v5FixtureNestedError(name,entry,parent,raw) {
  const explicit=__v5FixturePair(raw) && raw[1].scope;
  const inherited=!explicit && parent?.scope?' (inherited from the base fixture)':'';
  return new __v5FixtureError('The "'+name+'" fixture cannot be defined with a '+entry.scope+' scope'+inherited+' inside the describe block. Define it at the top level of the file instead.');
}
function __v5ThrowFixtureErrors(errors) {
  if (errors.length===1) throw errors[0];
  if (errors.length>1) throw new AggregateError(errors,'Cannot resolve user fixtures. See errors for more information.');
}
function __v5MergeFixtures(parent,updates) {
  const merged={...parent},errors=[];
  for (const [name,raw] of Object.entries(updates)) {
    const prior=Object.hasOwn(parent,name)?__v5FixtureDescriptor(name,parent[name]):null;
    const value=__v5FixtureMergeValue(name,raw,prior,errors);
    const entry=__v5FixtureDescriptor(name,value);
    if (current!==root && entry.scope!=='test') errors.push(__v5FixtureNestedError(name,entry,prior,raw));
    merged[name]=value;
  }
  __v5ThrowFixtureErrors(errors);
  return merged;
}
// Property names come from a destructured first parameter, never from executing user code.
const __v5FixtureDependencyCache = new WeakMap();
function __v5FixtureDeps(fn) {
  if (__v5FixtureDependencyCache.has(fn)) return __v5FixtureDependencyCache.get(fn);
  const source=Function.prototype.toString.call(fn).replace(/\/\*[\s\S]*?\*\/|\/\/[^\n]*/g,'');
  const start=source.indexOf('('),open=source.indexOf('{',start);
  if (start<0 || open<0 || source.slice(start+1,open).trim()!=='') return [];
  const parts=__v5FixtureSplit(source.slice(open+1));
  const names=parts.map(part=>part.trim().split(/[:=]/)[0].trim()).filter(Boolean);
  __v5FixtureDependencyCache.set(fn,names);
  return names;
}
function __v5FixtureQuoted(source,at) {
  const quote=source[at++];
  while(at<source.length) {
    if(source[at]==='\\')at++;
    else if(source[at]===quote)return at;
    at++;
  }
  return at;
}
function __v5FixtureSeparator(char,depth) {return char===',' && !depth;}
function __v5FixtureSplit(source) {
  const parts=[];let start=0,depth=0;
  for(let at=0;at<source.length;at++) {
    const char=source[at];
    if (['"',"'",'`'].includes(char)) {at=__v5FixtureQuoted(source,at);continue;}
    if ('([{'.includes(char)) {depth++;continue;}
    if (')]}'.includes(char)) {
      if (!depth) {parts.push(source.slice(start,at));break;}
      depth--;continue;
    }
    if (__v5FixtureSeparator(char,depth)) {parts.push(source.slice(start,at));start=at+1;}
  }
  return parts;
}
function __v5ValidateFixtures(raw) {
  const entries=new Map(Object.entries(raw).map(([name,value])=>[name,__v5FixtureDescriptor(name,value)]));
  const ctx={__ttFixtures:{entries}};
  for(const entry of entries.values()) {
    if (typeof entry.value!=='function') continue;
    for(const dependency of __v5FixtureDeps(entry.value)) __v5FixtureDependency(ctx,entry,dependency);
  }
}
const __v5BuiltinFixtureNames=new Set(['task','signal','onTestFailed','onTestFinished','skip','annotate','bench']);
function __v5FixtureDependency(ctx,entry,name) {
  if (ctx.__ttFixtures.entries.has(name)) return __v5FixtureCheckScope(ctx,entry,name);
  if (!__v5BuiltinFixtureNames.has(name)) throw new Error('Fixture '+entry.name+' depends on unknown fixture '+name);
}
function __v5FixtureStore(ctx,entry) {
  if (entry.scope==='worker') return __v5WorkerFixtures;
  if (entry.scope==='file') return __v5FileFixtures;
  return ctx.__ttFixtures.instances;
}
async function __v5FixtureResolve(ctx,name,path=[]) {
  const manager=ctx.__ttFixtures,entry=manager.entries.get(name);
  if (!entry) return ctx[name];
  if (path.includes(entry)) throw new Error('Circular fixture dependency: '+path.map(item=>item.name).concat(name).join(' -> '));
  const store=__v5FixtureStore(ctx,entry);
  if (!store.has(entry)) store.set(entry,__v5FixtureStart(ctx,entry,path));
  const resource=store.get(entry);
  ctx[name]=await resource.ready.promise;
  return ctx[name];
}
function __v5FixtureStart(ctx,entry,path) {
  const ready=__v5Deferred(),release=__v5Deferred();
  const resource={ready,release,entry,done:null};
  resource.done=__v5FixtureProduce(ctx,resource,path);
  resource.done.catch(__noop);
  return resource;
}
async function __v5FixtureProduce(ctx,resource,path) {
  const {entry,ready,release}=resource;
  try {
    if (typeof entry.value!=='function') {ready.resolve(entry.value);return;}
    for (const name of __v5FixtureDeps(entry.value)) {
      __v5FixtureCheckScope(ctx,entry,name);
      await __v5FixtureResolve(ctx,name,[...path,entry]);
    }
    let used=false;
    await entry.value(ctx,async value=>{
      if (used) throw new Error('Fixture use() called more than once: '+entry.name);
      used=true;ready.resolve(value);await release.promise;
    });
    if (!used) throw new Error('Fixture '+entry.name+' returned without calling use()');
  } catch(error) {ready.reject(error);throw error;}
}
function __v5FixtureCheckScope(ctx,parent,name) {
  const child=ctx.__ttFixtures.entries.get(name);
  if (!child) return;
  const rank={test:0,file:1,worker:2};
  if (rank[child.scope]<rank[parent.scope]) throw new Error(parent.scope+' fixture '+parent.name+' cannot depend on '+child.scope+' fixture '+name);
}
function __v5StartFixtures(ctx,definition,suite) {
  if (!definition) {
    const base=__closestFixtureOverride(suite,__v5BaseFixtureAPI);
    if (!base) return;
    definition={suite,base,api:__v5BaseFixtureAPI};
  }
  const raw=__closestFixtureOverride(definition.suite,definition.api) || definition.base;
  ctx.__ttFixtures={entries:new Map(Object.entries(raw).map(([name,value])=>[name,__v5FixtureDescriptor(name,value)])),instances:new Map()};
}
async function __v5PrepareFixtures(ctx,fn) {
  for (const entry of ctx.__ttFixtures.entries.values()) if (entry.auto) await __v5FixtureResolve(ctx,entry.name);
  for (const name of __v5FixtureDeps(fn)) await __v5FixtureResolve(ctx,name);
}
async function __v5ReleaseFixtures(store) {
  const errors=[];
  for (const resource of [...store.values()].reverse()) {
    resource.release.resolve();
    try {await resource.done;}catch(error){errors.push(error);}
  }
  store.clear();
  if (errors.length) throw new AggregateError(errors,'Fixture teardown failed: '+errors.map(error=>String(error?.message ?? error)).join('; '));
}
async function __v5ReleaseTestFixtures(ctx) {
  await __v5ReleaseFixtures(ctx.__ttFixtures.instances);
}
function __v5FixtureWrapper(fn,suite,base,api) {
  const wrapper=async ctx=>{await __v5PrepareFixtures(ctx,fn);return fn(ctx);};
  wrapper.__ttFixtureDefinition={suite,base,api};
  return wrapper;
}
// Around hooks wrap the entire lifecycle, with one guarded run() per layer.
function __v5AddAround(kind,fn,timeout) {
  if (typeof fn!=='function') throw new TypeError('Around hook must be a function');
  (current[kind] ||= []).push(__ttHook(fn,timeout));
}
globalThis.__ttAroundEach=(fn,timeout)=>__v5AddAround('aroundEach',fn,timeout);
globalThis.__ttAroundAll=(fn,timeout)=>__v5AddAround('aroundAll',fn,timeout);
async function __v5RunAround(hooks,inner,context) {
  let next=inner;
  for (const hook of hooks.slice().reverse()) {
    const run=next;
    next=async()=>{
      let called=false;
      const invoke=async()=>{if(called)throw new Error('Around hook run() called more than once');called=true;return run();};
      await __vtSettle(()=>hook.fn(invoke,context),__hookArm(hook,context));
      if (!called) throw new Error('Around hook did not call run()');
    };
  }
  await next();
}

globalThis.__ttFinishWorkerFixtures=()=>__v5ReleaseFixtures(__v5WorkerFixtures);
