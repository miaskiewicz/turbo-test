// Vitest v5 shared APIs; Jest retains its own assertion and mock contract.
function __v5AsyncAssertion(promise, site, kind, owner) {
  if (globalThis.__ttJestProject || !owner) return promise;
  let awaited = false;
  promise.catch(__noop);
  owner.onFinished.push(() => {
    if (!awaited) {
      const error = new Error(`The promise returned by expect().${kind} was not awaited. This assertion is asynchronous and must be awaited.`);
      if (site.stack) error.stack = site.stack.replace(site.message, error.message);
      throw error;
    }
  });
  return new Proxy(promise, {get(target,key) {
    if (['then','catch','finally'].includes(key)) { awaited = true; return target[key].bind(target); }
    return Reflect.get(target,key,target);
  }});
}
function __v5WhenAction(type, value) {
  switch(type) {
    case 'throw': throw value;
    case 'resolve': return Promise.resolve(value);
    case 'reject': return Promise.reject(value);
    default: return value;
  }
}
function __v5WhenUnmatched(original, options, args, receiver) {
  if (typeof options.onUnmatched === 'function') return options.onUnmatched.apply(receiver,args);
  if (options.onUnmatched === 'throw') throw new Error('vi.when: no behavior defined when called with ['+args.map(value=>__vstringify(value)).join(', ')+']');
  return original?.apply(receiver,args);
}
function __v5WhenFind(behaviors,args) {
  const behavior = behaviors.find(value=>__equals(args,value.args,[...__customTesters,__iterableEquality]));
  return behavior?.actions.findLast(action=>!(action.remaining===0 && action.called));
}
function __v5WhenChain(output,behavior) {
  const chain = {...output};
  Object.defineProperty(chain,Symbol.for('$$vitest:when'),{});
  for (const [method,type] of [['Return','return'],['Resolve','resolve'],['Reject','reject'],['Throw','throw']]) {
    chain['then'+method] = (value,options={})=>{ __v5WhenAppend(behavior,type,value,options?.times ?? Infinity); return chain; };
    chain['then'+method+'Once'] = value=>{ __v5WhenAppend(behavior,type,value,1); return chain; };
  }
  return chain;
}
function __v5WhenAppend(behavior,type,value,times) {
  if (typeof times==='number' && times<=0) throw new RangeError('vi.when: times option must be greater than 0');
  behavior.actions.push({type,value,times,remaining:times,called:false});
}
function __v5When(spy,options={}) {
  if (!vi.isMockFunction(spy)) throw new TypeError('vi.when: the argument must be a mock function created with vi.fn() or vi.spyOn()');
  const original=spy.getMockImplementation(),behaviors=[];
  spy.mockImplementation(function(...args) {
    const action=__v5WhenFind(behaviors,args);
    if (!action) return __v5WhenUnmatched(original,options,args,this);
    action.remaining--;
    action.called=true;
    return __v5WhenAction(action.type,action.value);
  });
  const output={calledWith(...args) {
    let behavior=behaviors.find(value=>__equals(args,value.args,[...__customTesters,__iterableEquality]));
    if (!behavior) { behavior={args,actions:[]}; behaviors.push(behavior); }
    return __v5WhenChain(output,behavior);
  }};
  Object.defineProperty(output,Symbol.for('$$vitest:when'),{});
  output._getDiagnostics=()=>__v5WhenDiagnostics(behaviors);
  output[Symbol.dispose]=()=>spy.mockImplementation(original || __noop);
  return output;
}
function __v5WhenConsumed(action) {return action.remaining===0 || action.remaining===Infinity && action.called;}
function __v5WhenRemaining(action) {
  if (__v5WhenConsumed(action)) return action.times===Infinity?'exhausted':`exhausted (${action.times} of ${action.times})`;
  return action.times===Infinity?'never called':`${action.remaining} remaining (out of ${action.times})`;
}
function __v5WhenActionLine(action,later) {
  const method='then'+action.type[0].toUpperCase()+action.type.slice(1);
  const times=action.times===Infinity?'':`, { times: ${action.times} }`;
  const mark=__v5WhenConsumed(action)?'✓':'✗';
  const unreachable=!__v5WhenConsumed(action) && later.some(value=>value.times===Infinity);
  return {left:`  ${mark} ${method}(${__vstringify(action.value)}${times})`,right:__v5WhenRemaining(action)+(unreachable?'  → unreachable action':'')};
}
function __v5WhenBehaviorText(behavior) {
  const head='calledWith('+behavior.args.map(value=>__vstringify(value)).join(', ')+')';
  if (!behavior.actions.length) return head+'  → no actions';
  const lines=behavior.actions.map((action,index)=>__v5WhenActionLine(action,behavior.actions.slice(index+1)));
  const width=Math.max(...lines.map(line=>line.left.length))+2;
  return head+'\n'+lines.map(line=>line.left.padEnd(width)+line.right).join('\n');
}
function __v5WhenDiagnostics(behaviors) {
  const pending=behaviors.filter(behavior=>!behavior.actions.length || behavior.actions.some(action=>!__v5WhenConsumed(action)));
  return {isExhausted:behaviors.length>0 && pending.length===0,pendingBehaviors:pending.map(__v5WhenBehaviorText).join('\n\n')};
}
function __v5IsWhenChain(value) {
  try {return Reflect.has(value,Symbol.for('$$vitest:when'));}catch(error){return false;}
}
function __v5WhenAssert(value,check) {
  if (!__v5IsWhenChain(value)) throw new TypeError(`${__inspect(value)} is not a \`vi.when\` instance`);
  const diagnostics=value._getDiagnostics();
  check(diagnostics.isExhausted,'expected all behaviors to have been exhausted, but some remain:\n\n  '+diagnostics.pendingBehaviors.replaceAll(/\n(?!\n)/g,'\n  '),'expected at least one behavior to remain un-exhausted, but all were');
}
vi.when=__v5When;
vi.isWhenChain=__v5IsWhenChain;
const __v5TaskOwners = new WeakMap();
const __v5ExpectStates = new WeakMap();
const __v5ExpectTasks = new WeakMap();
function __v5BindAssertion(assertion,local,task) {
  __cu.flag(assertion,'__ttLocalExpect',local);
  __cu.flag(assertion,'vitest-test',task);
  return assertion;
}
function __v5AssertionOwner(assertion) {
  return __v5TaskOwners.get(__cu.flag(assertion,'vitest-test')) || __snap.currentTest;
}
function __v5SnapshotName(owner) {return owner?.snapLabel || __snap.testName;}
function __v5AssertionState(test) {
  if(test?.localExpect) return __v5ExpectStates.get(test.localExpect);
  return {assertionCalls:__snap.assertCount,expectedAssertionsNumber:__snap.expectedAssertions,
    isExpectingAssertions:__snap.hasAssertions,isExpectingAssertionsError:__snap.hasAssertions};
}
function __v5PollContext(local,message) {
  const state=__v5ExpectStates.get(local),task=__v5ExpectTasks.get(local);
  if(state) state.assertionCalls++;
  else __snap.assertCount++;
  const test=__v5TaskOwners.get(task) || __snap.currentTest;
  if(!test) throw new Error('expect.poll() must be called inside a test');
  const assertion=__chai.expect(null,message);
  if(state) __v5BindAssertion(assertion,local,task || test.task);
  return {test,assertion};
}
function __v5ResetLocalExpect(test) {
  if (!test.localExpect) return;
  Object.assign(__v5ExpectStates.get(test.localExpect),{
    assertionCalls:0,expectedAssertionsNumber:null,
    isExpectingAssertions:!!__ttConfig.expect?.requireAssertions,
    isExpectingAssertionsError:new Error('expected any number of assertion, but got none'),
  });
}
globalThis.__ttCreateExpect = task => {
  const state={...expect.getState(),currentTestName:task?.fullTestName || __snap.testName,
    assertionCalls:0,isExpectingAssertions:!!__ttConfig.expect?.requireAssertions,expectedAssertionsNumber:null,
    isExpectingAssertionsError:new Error('expected any number of assertion, but got none')};
  const local=(value,message)=>{
    state.assertionCalls++;
    return __v5BindAssertion(__chai.expect(value,message),local,task || __snap.currentTest?.task);
  };
  Object.assign(local,expect);
  __v5ExpectStates.set(local,state);
  __v5ExpectTasks.set(local,task);
  local.getState=()=>({...state});
  local.setState=value=>Object.assign(state,value);
  local.assertions=count=>{state.expectedAssertionsNumber=count;};
  local.hasAssertions=()=>{
    state.isExpectingAssertions=true;
    state.isExpectingAssertionsError=new Error('expected any number of assertion, but got none');
  };
  local.soft=(value,message)=>{const assertion=local(value,message);__cu.flag(assertion,'soft',true);return assertion;};
  return local;
};
// Temporal methods are restored independently of Date and timer queues.
let __v5TemporalOriginal;
function __v5RestoreTemporal() {
  if (__v5TemporalOriginal) Object.assign(Temporal.Now,__v5TemporalOriginal);
  __v5TemporalOriginal=undefined;
}
function __v5InstallTemporal() {
  if (typeof Temporal==='undefined') return;
  __v5RestoreTemporal();
  const now=Temporal.Now;
  __v5TemporalOriginal=Object.fromEntries(['instant','plainDateTimeISO','plainDateISO','plainTimeISO','zonedDateTimeISO'].map(key=>[key,now[key]]));
  const instant=()=>Temporal.Instant.fromEpochMilliseconds(__loop.systemTime+__loop.fnow);
  const zoned=zone=>instant().toZonedDateTimeISO(zone===undefined?now.timeZoneId():zone);
  now.instant=instant;
  now.zonedDateTimeISO=zoned;
  now.plainDateTimeISO=zone=>zoned(zone).toPlainDateTime();
  now.plainDateISO=zone=>zoned(zone).toPlainDate();
  now.plainTimeISO=zone=>zoned(zone).toPlainTime();
}
const __v5Provided = Object.create(null);
const __v5GlobalTeardowns = [];
let __v5ProvidedWire;
globalThis.__ttInject = key => {
  const wire=process.env.TURBO_VITEST_PROVIDED;
  if (wire && wire!==__v5ProvidedWire) {
    Object.assign(__v5Provided,globalThis.__ttV8Deserialize(Buffer.from(wire,'base64')));
    __v5ProvidedWire=wire;
  }
  return Object.hasOwn(__v5Provided,key) ? __v5Provided[key] : __ttConfig.provide?.[key];
};
function __v5GlobalSetupExport(exports) {
  if (typeof exports==='function') return exports;
  const setup=exports?.default || exports?.setup;
  if (typeof setup!=='function') throw new TypeError('globalSetup must export a setup or default function');
  return setup;
}
function __v5GlobalCleanup(exports,cleanup) {
  if (cleanup!==undefined && typeof cleanup!=='function') throw new TypeError('globalSetup must return a function or undefined');
  if (typeof exports?.teardown==='function') __v5GlobalTeardowns.push(exports.teardown);
  if (cleanup) __v5GlobalTeardowns.push(cleanup);
}
globalThis.__ttVitestGlobalInvoke = async (exports,root,teardown) => {
  if (teardown) {
    for (const fn of __v5GlobalTeardowns.splice(0).reverse()) await fn();
    return;
  }
  const setup=__v5GlobalSetupExport(exports);
  const project={config:{root,rootDir:root},provide(key,value){__v5Provided[key]=structuredClone(value);}};
  __v5GlobalCleanup(exports,await setup(project));
  process.env.TURBO_VITEST_PROVIDED=Buffer.from(globalThis.__ttV8Serialize(__v5Provided)).toString('base64');
};
function __v5AttachmentCheck(attachment) {
  if (attachment.body==null && !attachment.path) throw new TypeError('Test attachment requires body or path');
  if (attachment.body && attachment.path) throw new TypeError('Test attachment requires only one of body or path');
  if (attachment.path && attachment.bodyEncoding) throw new TypeError('Path attachments cannot specify bodyEncoding');
}
function __v5AttachmentShape(attachment) {
  if (attachment===null || typeof attachment!=='object') throw new TypeError('Test attachment must be an object');
}
function __v5Attachment(attachment) {
  __v5AttachmentShape(attachment);
  __v5AttachmentCheck(attachment);
  if (attachment.body instanceof Uint8Array) attachment.body=Buffer.from(attachment.body).toString('base64');
  if (attachment.body!=null) attachment.bodyEncoding ??='base64';
}
function __v5ArtifactTask(task) {
  if (!task?.file || !Array.isArray(task.artifacts)) throw new TypeError('An artifact requires a test task');
}
function __v5ArtifactCheck(task,artifact) {
  __v5ArtifactTask(task);
  if (Array.isArray(artifact.attachments)) for (const attachment of artifact.attachments) __v5Attachment(attachment);
}
function __v5LocalAttachmentPath(path) {return path && !path.startsWith('http://') && !path.startsWith('https://');}
function __v5AttachmentDestination(path,paths,crypto) {
  const root=paths.resolve(process.cwd(),__ttConfig.root || '.');
  const current=paths.resolve(root,path);
  const hash=crypto.createHash('sha1').update(current).digest('hex');
  const directory=paths.resolve(root,__ttConfig.attachmentsDir || '.vitest/attachments');
  return {current,directory,destination:paths.join(directory,hash+paths.extname(current))};
}
function __v5CopyAttachment(attachment) {
  if (!__v5LocalAttachmentPath(attachment.path)) return;
  const from=globalThis.__dirnameOf(globalThis.__ttFile);
  const load=spec=>globalThis.__nativeRequire(from,spec);
  const fs=load('node:fs'),paths=load('node:path'),crypto=load('node:crypto');
  const {current,directory,destination}=__v5AttachmentDestination(attachment.path,paths,crypto);
  try {fs.mkdirSync(directory,{recursive:true});fs.copyFileSync(current,destination);}catch(error){throw new Error(error.message,{cause:error});}
  const mime=load(process.env.TURBO_MIME || 'mime').default;
  attachment.path=destination;
  attachment.contentType=(attachment.contentType ?? mime.getType(paths.basename(current))) || undefined;
}
function __v5ResolveArtifactAttachments(artifact) {
  if (Array.isArray(artifact.attachments)) for (const attachment of artifact.attachments) __v5CopyAttachment(attachment);
}
globalThis.__ttRecordArtifact = async (task,artifact) => {
  __v5ArtifactCheck(task,artifact);
  const site=globalThis.__ttCallSite();
  if (site) {
    artifact.location={file:globalThis.__ttFile,line:site[0],column:site[1]};
    if (artifact.type==='internal:annotation') artifact.annotation.location=artifact.location;
  }
  if (artifact.type==='internal:annotation') return artifact;
  const resolved=structuredClone(artifact);
  __v5ResolveArtifactAttachments(resolved);
  task.artifacts.push(resolved);
  return resolved;
};
function __v5BenchFor(context) {
  return __v5CreateBench(context);
}
function __v5SyncTemporalClock() {
  if (!__loop.fake || __loop.faked.has('Temporal')) __v5InstallTemporal();
}
function __v5CheckSoftAssertions(test=__snap.currentTest) {
  const errors=test?.softErrors;
  if (errors?.length) throw new AggregateError(errors,'Soft assertions failed');
}
async function __v5FinishTestFixtures(ctx,run) {
  try {await __v5ReleaseTestFixtures(ctx);}catch(error){run.failWith(error);}
}
