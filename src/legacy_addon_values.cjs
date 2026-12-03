'use strict';

// Dependency-free so the runner can embed exactly the same codec in both realms.
function __ttCreateLegacyValues(options = {}) {
  const origin = options.origin || 'local';
  const map = Function.call.bind(Array.prototype.map);
  const each = Function.call.bind(Array.prototype.forEach);
  const limits = { objects: options.maxObjects || 256, properties: 10000, depth: 64, symbols: 4096 };
  const localSymbols = new Map(), foreignSymbols = new Map(), symbolWires = new Map();
  const bySymbolId = new Map();
  const wellKnown = new Map(Object.getOwnPropertyNames(Symbol)
    .filter(key => typeof Symbol[key] === 'symbol').map(key => [Symbol[key], key]));
  const intrinsicEntries = [Object, Array, Function, Date, RegExp, Map, Set, Error,
    TypeError, RangeError, SyntaxError, ReferenceError, EvalError, URIError];
  const intrinsicNames = new Map(intrinsicEntries.map(value => [value.prototype, value.name]));
  const intrinsicValues = new Map(intrinsicEntries.map(value => [value.name, value.prototype]));

  function intrinsic(name,value) { intrinsicNames.set(value,name); intrinsicValues.set(name,value); }
  function registerIntrinsics() {
    for (const value of intrinsicEntries) intrinsic(`${value.name}.constructor`,value);
    for (const name of ['call','apply','bind']) intrinsic(`Function.${name}`,Function.prototype[name]);
    for (const name of Object.getOwnPropertyNames(Array.prototype)) {
      if (typeof Array.prototype[name] === 'function') intrinsic(`Array.${name}`,Array.prototype[name]);
    }
    intrinsic('Array.iterator',Array.prototype[Symbol.iterator]);
  }
  registerIntrinsics();

  function fail(message) { throw new TypeError(`Legacy addon bridge: ${message}`); }
  function own(value, key) { return Object.prototype.hasOwnProperty.call(value, key); }
  function budget(state, count = 1) {
    state.remaining -= count;
    if (state.remaining < 0) fail('value property limit exceeded');
  }
  function symbol(value) {
    const known = wellKnown.get(value);
    if (known) return {type:'symbol',scope:'wellKnown',key:known};
    const global = Symbol.keyFor(value);
    if (global !== undefined) return {type:'symbol',scope:'global',key:global};
    if (symbolWires.has(value)) return symbolWires.get(value);
    return localSymbol(value);
  }
  function localSymbol(value) {
    if (!localSymbols.has(value)) {
      if (localSymbols.size >= limits.symbols) fail('symbol reference limit exceeded');
      const id = localSymbols.size + 1;
      localSymbols.set(value,id); bySymbolId.set(id,value);
    }
    return {type:'symbol',scope:'unique',owner:origin,id:localSymbols.get(value),description:value.description};
  }
  function knownSymbol(wire) {
    if (typeof wire.key !== 'string') return fail('invalid symbol key');
    if (wire.scope === 'global') return Symbol.for(wire.key);
    if (typeof Symbol[wire.key] !== 'symbol') return fail('invalid well-known symbol');
    return Symbol[wire.key];
  }
  function validSymbolIdentity(wire) {
    return typeof wire.owner === 'string' && Number.isSafeInteger(wire.id) && wire.id > 0;
  }
  function ownSymbol(id) { return bySymbolId.get(id) ?? fail('unknown symbol reference'); }
  function readSymbol(wire) {
    if (wire.scope === 'global' || wire.scope === 'wellKnown') return knownSymbol(wire);
    if (wire.scope !== 'unique' || !validSymbolIdentity(wire)) return fail('invalid symbol identity');
    if (wire.owner === origin) return ownSymbol(wire.id);
    return foreignSymbol(wire);
  }
  function foreignSymbol(wire) {
    const key = `${wire.owner}:${wire.id}`;
    if (!foreignSymbols.has(key)) {
      if (foreignSymbols.size >= limits.symbols) fail('symbol reference limit exceeded');
      if (wire.description !== undefined && typeof wire.description !== 'string') fail('invalid symbol description');
      const value = Symbol(wire.description);
      foreignSymbols.set(key,value); symbolWires.set(value,wire);
    }
    return foreignSymbols.get(key);
  }
  function specialNumber(value) {
    if (typeof value !== 'number') return undefined;
    if (Number.isFinite(value) && !Object.is(value,-0)) return undefined;
    return {type:'number',value:Object.is(value,-0)?'-0':String(value)};
  }
  function atom(value) {
    if (value === undefined) return {type:'undefined'};
    if (typeof value === 'symbol') return symbol(value);
    if (typeof value === 'bigint') return {type:'bigint',value:String(value)};
    return specialNumber(value) ?? value;
  }
  function isObject(value) { return value !== null && (typeof value === 'object' || typeof value === 'function'); }
  function prototype(value, state, depth) {
    const proto = Object.getPrototypeOf(value);
    if (proto === null) return null;
    return encodePart(proto,state,depth + 1);
  }
  function objectKind(value) {
    if (Array.isArray(value)) return 'array';
    if (value instanceof ArrayBuffer || value instanceof Uint8Array) return 'bytes';
    const proto = Object.getPrototypeOf(value);
    if (proto === null || proto === Object.prototype) return 'object';
    return customObjectKind(proto);
  }
  function customObjectKind(proto) {
    const constructor = Object.getOwnPropertyDescriptor(proto,'constructor');
    if (constructor && constructor.value !== Object) fail('copied native or class instances are unsupported; use a remote reference');
    return 'object';
  }
  function descriptor(value, state, depth) {
    const result = {enumerable:!!value.enumerable,configurable:!!value.configurable};
    if (own(value,'value')) {
      result.value = encodePart(value.value,state,depth + 1); result.writable = !!value.writable;
    } else {
      result.get = encodePart(value.get,state,depth + 1); result.set = encodePart(value.set,state,depth + 1);
    }
    return result;
  }
  function properties(value, kind, state, depth) {
    const result = [];
    for (const key of Reflect.ownKeys(value)) {
      if (kind === 'bytes' && typeof key === 'string' && /^(?:0|[1-9][0-9]*)$/.test(key)) continue;
      budget(state);
      result.push([atom(key),descriptor(Object.getOwnPropertyDescriptor(value,key),state,depth)]);
    }
    return result;
  }
  function bytes(value) {
    const array = value instanceof ArrayBuffer ? new Uint8Array(value) : value;
    if (array.byteLength > 700000) fail('binary argument exceeds limit');
    return Buffer.from(array).toString('base64');
  }
  function addNode(value, state, depth) {
    if (state.nodes.length >= limits.objects) fail('argument object limit exceeded');
    const id = state.nodes.length; state.ids.set(value,id); state.nodes.push(null);
    const kind = objectKind(value);
    if (kind === 'array' && value.length > 10000) fail('array length limit exceeded');
    const node = {kind,properties:properties(value,kind,state,depth),extensible:Object.isExtensible(value)};
    if (kind === 'bytes') node.bytes = bytes(value);
    else node.prototype = prototype(value,state,depth);
    if (kind === 'array') node.length = value.length;
    state.nodes[id] = node;
    return {node:id};
  }
  function referenceFor(value, copyRoot, deepCopy = false) {
    if (intrinsicNames.has(value)) return {type:'intrinsic',name:intrinsicNames.get(value)};
    if (copyRoot && typeof value !== 'function') return undefined;
    return options.encodeReference?.(value,{copy:deepCopy});
  }
  function encodePart(value, state, depth, copyRoot = false) {
    if (!isObject(value)) return atom(value);
    const ref = referenceFor(value,copyRoot,state.deepCopy);
    if (ref !== undefined) return ref;
    if (typeof value === 'function') return fail('function values require a callback reference');
    if (state.ids.has(value)) return {node:state.ids.get(value)};
    if (depth > limits.depth) return fail('value nesting limit exceeded');
    return addNode(value,state,depth);
  }
  function encodeMany(values, copyRoots = false, deepCopy = false) {
    if (!Array.isArray(values)) return fail('expected argument array');
    const state = {ids:new Map(),nodes:[],remaining:limits.properties,deepCopy}; budget(state,values.length);
    const roots = map(values,value => encodePart(value,state,0,copyRoots));
    const result = {type:'graph',roots,nodes:state.nodes};
    validateDepth(result);
    return result;
  }
  function number(wire) {
    const special = {NaN,Infinity,'-Infinity':-Infinity,'-0':-0};
    if (!own(special,wire.value)) return fail('invalid special number');
    return special[wire.value];
  }
  function readBigint(wire) {
    if (typeof wire.value !== 'string' || !/^(?:0|-?[1-9][0-9]*)$/.test(wire.value)) fail('invalid bigint');
    return BigInt(wire.value);
  }
  function scalar(wire) {
    const readers = {undefined:()=>undefined,number,symbol:readSymbol,
      intrinsic:value=>intrinsicValues.get(value.name) ?? fail('unknown intrinsic prototype'),bigint:readBigint};
    if (typeof wire.type === 'string' && own(readers,wire.type)) return readers[wire.type](wire);
    return options.decodeReference?.(wire) ?? fail('invalid reference or tagged value');
  }
  function decodePart(wire, state) {
    if (!isObject(wire)) return wire;
    if (!own(wire,'node')) return scalar(wire);
    if (!Number.isInteger(wire.node) || wire.node < 0 || wire.node >= state.values.length) fail('invalid graph node reference');
    return state.values[wire.node];
  }
  function readBytes(text) {
    if (typeof text !== 'string' || text.length > 933336) return fail('invalid binary bytes');
    const value = Buffer.from(text,'base64');
    if (value.toString('base64') !== text) return fail('invalid binary bytes');
    return value;
  }
  function allocateArray(node) {
    if (!Number.isInteger(node.length) || node.length < 0 || node.length > 10000) fail('array length limit exceeded');
    return new Array(node.length);
  }
  function allocate(node) {
    if (!node || !Array.isArray(node.properties)) return fail('invalid graph node');
    const kinds = {object:()=>({}),bytes:value=>readBytes(value.bytes),array:allocateArray};
    if (!own(kinds,node.kind)) return fail('invalid graph node kind');
    return kinds[node.kind](node);
  }
  function dataDescriptor(wire, result, state) {
    if (typeof wire.writable !== 'boolean' || own(wire,'get') || own(wire,'set')) fail('invalid data descriptor');
    result.value = decodePart(wire.value,state); result.writable = wire.writable;
    return result;
  }
  function accessorDescriptor(wire, result, state) {
    if (!own(wire,'get') || !own(wire,'set') || own(wire,'writable')) fail('invalid accessor descriptor');
    result.get = decodePart(wire.get,state); result.set = decodePart(wire.set,state);
    return result;
  }
  function readDescriptor(wire, state) {
    if (!wire || typeof wire.enumerable !== 'boolean' || typeof wire.configurable !== 'boolean') return fail('invalid property descriptor');
    const result = {enumerable:wire.enumerable,configurable:wire.configurable};
    return own(wire,'value') ? dataDescriptor(wire,result,state) : accessorDescriptor(wire,result,state);
  }
  function validateArrayLength(node, descriptor) {
    if (descriptor.value !== node.length || descriptor.configurable || descriptor.enumerable) fail('invalid array length descriptor');
  }
  function arrayIndex(key) {
    return typeof key === 'string' && /^(?:0|[1-9][0-9]*)$/.test(key) && Number(key) < 4294967295;
  }
  function validateArrayProperty(node, key, descriptor) {
    if (node.kind !== 'array') return;
    if (key === 'length') return validateArrayLength(node,descriptor);
    if (arrayIndex(key) && Number(key) >= node.length) fail('array index exceeds declared length');
  }
  function fillProperties(node, value, state) {
    const seen = new Set();
    for (const pair of node.properties) {
      budget(state);
      if (!Array.isArray(pair) || pair.length !== 2) fail('invalid graph property');
      const key = decodePart(pair[0],state);
      if (typeof key !== 'string' && typeof key !== 'symbol') fail('invalid property key');
      if (seen.has(key)) fail('duplicate graph property');
      const descriptor = readDescriptor(pair[1],state);
      validateArrayProperty(node,key,descriptor);
      seen.add(key); Object.defineProperty(value,key,descriptor);
    }
  }
  function fillNode(node, value, state) {
    if (typeof node.extensible !== 'boolean') fail('invalid extensibility');
    if (node.kind !== 'bytes') Object.setPrototypeOf(value,decodePart(node.prototype,state));
    fillProperties(node,value,state);
  }
  function graphLinks(node, state) {
    if (!node || !Array.isArray(node.properties)) fail('invalid graph node');
    const links = [node.prototype];
    for (const pair of node.properties) {
      budget(state);
      if (!Array.isArray(pair) || pair.length !== 2 || !pair[1]) fail('invalid graph property');
      links.push(pair[1].value,pair[1].get,pair[1].set);
    }
    return links;
  }
  function nodeIndex(wire, count) {
    if (!isObject(wire) || !own(wire,'node')) return undefined;
    if (!Number.isInteger(wire.node) || wire.node < 0 || wire.node >= count) fail('invalid graph node reference');
    return wire.node;
  }
  function visitDepth(wire, depth, state, ancestors) {
    const index = nodeIndex(wire,state.links.length);
    if (index === undefined || ancestors.has(index)) return;
    if (depth > limits.depth) fail('value nesting limit exceeded');
    if ((state.best.get(index) ?? -1) >= depth) return;
    state.best.set(index,depth); ancestors.add(index);
    for (const child of state.links[index]) visitDepth(child,depth + 1,state,ancestors);
    ancestors.delete(index);
  }
  function validateDepth(wire) {
    const budgetState = {remaining:limits.properties}; budget(budgetState,wire.roots.length);
    const state = {links:map(wire.nodes,node=>graphLinks(node,budgetState)),best:new Map()};
    for (const root of wire.roots) visitDepth(root,0,state,new Set());
  }
  function decodeMany(wire) {
    if (!wire || wire.type !== 'graph' || !Array.isArray(wire.nodes) || !Array.isArray(wire.roots)) fail('invalid argument graph');
    if (wire.nodes.length > limits.objects) fail('argument object limit exceeded');
    validateDepth(wire);
    const state = {values:map(wire.nodes,allocate),remaining:limits.properties}; budget(state,wire.roots.length);
    each(wire.nodes,(node,index) => fillNode(node,state.values[index],state));
    each(wire.nodes,(node,index) => { if (!node.extensible) Object.preventExtensions(state.values[index]); });
    return map(wire.roots,root => decodePart(root,state));
  }
  function encode(value) { return encodeMany([value]); }
  function decode(wire) {
    if (!wire || wire.type !== 'graph') return decodePart(wire,{values:[]});
    const values = decodeMany(wire);
    if (values.length !== 1) fail('expected one graph root');
    return values[0];
  }
  function encodeCopy(value) { return encodeMany([value],true); }
  function encodeCopyDeep(value) { return encodeMany([value],true,true); }
  function decodeKey(value) { return typeof value === 'string' ? value : readSymbol(value); }
  function clear() { localSymbols.clear(); foreignSymbols.clear(); symbolWires.clear(); bySymbolId.clear(); }
  return {encode,encodeCopy,encodeCopyDeep,decode,encodeMany,decodeMany,encodeKey:atom,decodeKey,reference:value=>referenceFor(value,false),isIntrinsic:value=>intrinsicNames.has(value),clear};
}
if (typeof module !== 'undefined') module.exports = __ttCreateLegacyValues;
