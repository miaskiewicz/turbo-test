// Cross-process references are installed only after the explicit legacy-addon opt-in.
(() => {
  const references = new Map(), metadata = new WeakMap();
  let asynchronous, owners;
  function fail(message) { throw new TypeError(`Legacy addon bridge: ${message}`); }
  function entryFor(value) {
    const entry = metadata.get(value);
    if (entry && !entry.active) fail('remote reference has been released');
    return entry;
  }
  function invalidate(error) {
    for (const entry of references.values()) entry.active = false;
    references.clear(); owners.clear({releaseCallbacks:false}); codec.clear(); asynchronous.clear(error);
  }
  function request(message) {
    let response;
    try { response = JSON.parse(globalThis.__ttLegacyAddonRequest(JSON.stringify(message))); }
    catch (error) { error.code ||= 'ERR_BRIDGE_WORKER'; invalidate(error); throw error; }
    if (!response.ok) throw asynchronous.failureValue(response);
    asynchronous.ensurePoll(); return response.value;
  }
  function encodeReference(value) {
    const entry = entryFor(value);
    if (entry) return entry.wire;
    return owners?.encodeReference(value) ?? asynchronous?.encodeReference(value);
  }
  function decodeReference(wire) {
    if (wire.type === 'localObject') return owners.decodeReference(wire);
    if (wire.type === 'callback' || wire.type === 'guestPromise') return asynchronous.localReference(wire);
    if (Object.hasOwn(wire,'ref')) return wire.kind === 'promise' ? asynchronous.promiseReference(wire) : proxy(wire);
    return undefined;
  }
  const codec = __ttCreateLegacyValues({origin:'guest',encodeReference,decodeReference});
  function prepareOwner(value) {
    if (value !== null && typeof value === 'object') owners.registerGraph(value);
  }
  const reflection = __ttCreateLegacyReflection(codec,{prepareValue:prepareOwner,prepareReceiver:prepareOwner});
  function callbackApi() {
    return {
      registerCallback(fn,options) { return asynchronous.registerCallback(fn,options); },
      releaseCallback(id) { return asynchronous.releaseCallback(id); },
      invokeCallback() { return fail('Node-owned callback references are unavailable'); },
    };
  }
  owners = __ttCreateLegacyOwners(codec,reflection,callbackApi(),{origin:'guest',isRemote:value=>metadata.has(value),isPromise:globalThis.__ttIsPromise});
  function remember(wire,value) {
    const entry = {id:wire.ref,kind:wire.kind,wire,active:true,proxy:value};
    references.set(entry.id,entry); metadata.set(value,entry); return entry;
  }
  function proxy(wire) {
    if (!Number.isSafeInteger(wire.ref) || wire.ref < 1) fail('invalid remote reference');
    const existing = references.get(wire.ref);
    if (existing) return existing.proxy;
    const entry = {id:wire.ref,kind:wire.kind,constructible:wire.constructible,wire,active:true};
    entry.proxy = reflection.proxy(entry,(method,args)=>request({op:'reflect',ref:entry.id,method,args}));
    references.set(entry.id,entry); metadata.set(entry.proxy,entry); return entry.proxy;
  }
  asynchronous = globalThis.__ttCreateLegacyAsync({
    request, encode:codec.encode, decode:codec.decode, decodeMany:codec.decodeMany,
    invalidate, entry:entryFor, prepareValue:prepareOwner,
    reference(id) { return references.get(id)?.proxy; }, remember,
  });
  function releaseOwner(value) {
    const wire = owners.encodeReference(value);
    if (wire?.type !== 'localObject' || wire.owner !== 'guest') return undefined;
    request({op:'releaseLocal',wire}); owners.release(value); return true;
  }
  function release(value) {
    const owner = releaseOwner(value);
    if (owner !== undefined) return owner;
    const local = asynchronous.releaseLocal(value);
    if (local !== undefined) return local;
    const entry = entryFor(value);
    if (!entry) fail('release requires a bridge reference');
    const result = codec.decode(request({op:'release',ref:entry.id}));
    if (result) asynchronous.releasePromise(entry.id);
    entry.active = false; references.delete(entry.id); return result;
  }
  function snapshot(value) {
    const entry = entryFor(value);
    if (!entry) fail('snapshot requires a remote reference');
    return codec.decode(request({op:'snapshot',ref:entry.id}));
  }
  globalThis.__ttLegacyAddonEvent = asynchronous.event;
  globalThis.__ttLegacyAddonResume = () => asynchronous.ensurePoll();
  globalThis.__ttLegacyAddonReset = () => { invalidate(); request({op:'__close'}); return true; };
  globalThis.__ttLegacyAddonBridge = Object.freeze({
    cancel:asynchronous.cancel,release,snapshot,
    load(path) { return codec.decode(request({op:'load',path})); },
    loadImport(path) {
      const value = codec.decode(request({op:'loadImport',path}));
      asynchronous.watchNamespace(path); return value;
    },
  });
})();
