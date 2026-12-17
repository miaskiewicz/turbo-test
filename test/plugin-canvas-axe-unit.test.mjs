import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const RECORDER = path.join(ROOT, 'src/plugin_canvas_axe.js');
const ADAPTER = path.join(ROOT, 'src/plugin_axe_adapter.js');
const plain = value => JSON.parse(JSON.stringify(value));
function recorder({ privateRefs = true, dom = true, Matrix, ReadOnly } = {}) {
  const calls = [];
  const matchers = {};
  const framework = {
    fn(implementation) {
      let current = implementation;
      const history = [];
      let once = [];
      const spy = function (...args) {
        calls.push([this, args]); history.push(args);
        const active = once.length ? once.shift() : current;
        return typeof active === 'function' ? Reflect.apply(active, this, args) : undefined;
      };
      spy.mock = { calls: history };
      spy.getMockImplementation = () => once[0] || current;
      spy.mockImplementation = value => { current = value; return spy; };
      spy.mockImplementationOnce = value => { once.push(value); return spy; };
      spy.mockReturnValueOnce = value => { once.push(() => value); return spy; };
      spy.mockReset = () => { current = undefined; once = []; history.length = 0; return spy; };
      spy.mockRestore = () => { current = implementation; once = []; history.length = 0; return spy; };
      return spy;
    },
  };
  class Canvas {
    constructor(context) { this.context = context; }
    getContext(kind) { return kind === '2d' ? this.context : 'other-context'; }
  }
  const expect = { extend(value) { Object.assign(matchers, value); } };
  const host = { HTMLCanvasElement: dom ? Canvas : undefined, DOMMatrix:Matrix, DOMMatrixReadOnly:ReadOnly };
  Object.assign(host, privateRefs ? { __ttPluginVi: framework, __ttPluginExpect: expect } : { vi: framework, expect });
  vm.createContext(host);
  vm.runInContext(fs.readFileSync(RECORDER, 'utf8'), host, { filename: RECORDER });
  return { host, Canvas, calls, matchers, framework };
}
function nativeContext() {
  const calls = [];
  let value = 'black';
  const context = { calls, canvas: 'native-owner' };
  const names = ['fillRect','clearRect','strokeRect','moveTo','lineTo','rect','arc','arcTo','quadraticCurveTo','bezierCurveTo','ellipse','translate','scale','rotate','transform','setTransform','fillText','strokeText','measureText','setLineDash','beginPath','closePath','fill','stroke','clip','save','restore','resetTransform','roundRect','custom'];
  for (const name of names) context[name] = function (...args) { calls.push([name, args]); return `native:${name}`; };
  context.mutate = function () { this.style = 'native-change'; return 'changed'; };
  context.fail = function () { this.style = 'before-error'; throw new Error('native failure'); };
  Object.defineProperties(context, {
    style: { get: () => value, set: next => { value = String(next); }, configurable: true },
    readOnly: { get: () => 'read-only', configurable: true },
    setOnly: { set: next => { value = next; }, configurable: true },
    fixed: { get: () => 'fixed', set: () => {}, configurable: false },
  });
  return context;
}

test('canvas installer checks host, keeps genuine contexts and installs idempotently', () => {
  const missing = recorder({ dom: false });
  assert.throws(() => missing.host.__ttInstallCanvasMock(), /requires a DOM environment/);
  const { host, Canvas } = recorder();
  host.__ttInstallCanvasMock();
  const wrapped = Canvas.prototype.getContext;
  host.__ttInstallCanvasMock();
  assert.equal(Canvas.prototype.getContext, wrapped);
  assert.equal(new Canvas(null).getContext('2d'), null);
  assert.equal(new Canvas({}).getContext('webgl'), 'other-context');
  const installed = { __getEvents() { return 'real installed mock'; } };
  assert.equal(new Canvas(installed).getContext('2d'), installed);
  assert.equal(installed.__getEvents(), 'real installed mock');
  const native = nativeContext();
  const canvas = new Canvas(native);
  assert.equal(canvas.getContext('2d'), native);
  assert.equal(canvas.getContext('2d'), native);
  assert.equal(native.canvas, 'native-owner');
  assert.equal(native.readOnly, 'read-only');
  native.setOnly = 'unwrapped setter';
  assert.equal(native.style, 'unwrapped setter');
  assert.equal(native.fixed, 'fixed');
});

test('recorder delegates methods, records paths/state and clears independent histories', () => {
  const { host, Canvas, calls } = recorder({ privateRefs: false });
  host.__ttInstallCanvasMock();
  const native = new Canvas(nativeContext()).getContext('2d');
  assert.equal(native.measureText('abc'), 'native:measureText');
  native.__clearEvents();
  native.style = 'red';
  assert.equal(native.fillRect(1,2,3,4), 'native:fillRect');
  assert.deepEqual(plain(native.__getEvents()[1]), { type:'fillRect', transform:[1,0,0,1,0,0], props:{x:1,y:2,width:3,height:4} });
  assert.equal(calls.at(-1)[0], native);
  assert.deepEqual(calls.at(-1)[1], [1,2,3,4]);
  native.fillRect();
  assert.deepEqual(plain(native.__getEvents().at(-1).props), {});
  native.beginPath(); native.moveTo(0,0); native.lineTo(1,1); native.closePath();
  assert.deepEqual(plain(native.__getPath().map(item => item.type)), ['beginPath','moveTo','lineTo','closePath']);
  native.stroke(); native.fill(); native.fill('evenodd');
  assert.equal(native.__getDrawCalls().at(-1).props.fillRule, 'evenodd');
  assert.equal(native.__getDrawCalls().at(-2).props.fillRule, 'nonzero');
  assert.equal(native.__getDrawCalls().at(-3).props.path.length, 4);
  native.custom('opaque', 3);
  assert.deepEqual(plain(native.__getEvents().at(-1).props), { args:['opaque',3] });
  native.custom();
  assert.deepEqual(plain(native.__getEvents().at(-1).props), {});
  const copy = native.__getEvents(); copy.length = 0;
  assert.ok(native.__getEvents().length > 0);
  const drawCount = native.__getDrawCalls().length;
  native.__clearEvents(); assert.deepEqual(plain(native.__getEvents()), []);
  assert.equal(native.__getDrawCalls().length, drawCount);
  native.__clearDrawCalls(); assert.deepEqual(plain(native.__getDrawCalls()), []);
  native.__clearPath(); assert.deepEqual(plain(native.__getPath().map(item => item.type)), ['beginPath']);
  assert.throws(() => native.__getClippingRegion(), /clipping-region snapshots/);
  assert.equal(native.mutate(), 'changed');
  assert.equal(native.__getEvents().at(-1).type, 'mutate');
  assert.equal(native.__getEvents().filter(item => item.type === 'style').length, 0);
  const before = native.__getEvents().length;
  assert.throws(() => native.fail(), /native failure/);
  assert.equal(native.__getEvents().length, before);
  native.style = 'after-error';
  assert.equal(native.__getEvents().at(-1).props.value, 'after-error');
});

test('all supported matrix paths have exact metadata and unsupported forms never delegate', () => {
  const { host, Canvas } = recorder(); host.__ttInstallCanvasMock();
  const native = new Canvas(nativeContext()).getContext('2d');
  native.restore(); native.translate(2,3); native.save(); native.scale(2,3);
  assert.deepEqual(plain(native.__getEvents().at(-1).transform), [2,0,0,3,2,3]);
  native.restore(); assert.deepEqual(plain(native.__getEvents().at(-1).transform), [1,0,0,1,2,3]);
  native.rotate(0); native.transform(2,0,0,2,1,1);
  assert.deepEqual(plain(native.__getEvents().at(-1).transform), [2,0,0,2,3,4]);
  native.resetTransform(); assert.deepEqual(plain(native.__getEvents().at(-1).transform), [1,0,0,1,0,0]);
  native.setTransform(3,0,0,4,5,6); assert.deepEqual(plain(native.__getEvents().at(-1).transform), [3,0,0,4,5,6]);
  native.setTransform(); assert.deepEqual(plain(native.__getEvents().at(-1).transform), [1,0,0,1,0,0]);
  native.fill(null); native.stroke('not-an-object'); native.clip();
  const before = native.calls.length;
  assert.throws(() => native.setTransform({a:2}), /object-form transforms/);
  assert.throws(() => native.setTransform(1), /zero or six/);
  for (const name of ['fill','stroke','clip']) assert.throws(() => native[name]({}), /Path2D snapshots/);
  assert.throws(() => native.roundRect(0,0,1,1,1), /roundRect/);
  assert.equal(native.calls.length, before);
});

class HostMatrix {
  constructor(values) { [this.a,this.b,this.c,this.d,this.e,this.f] = values; }
}
class HostReadOnly {
  constructor(values) { [this.a,this.b,this.c,this.d,this.e,this.f] = values; }
}

test('captured host matrices bridge native scalars without replacing globals or spy arguments', () => {
  const { host, Canvas } = recorder({ Matrix:HostMatrix, ReadOnly:HostReadOnly });
  const before = Object.getOwnPropertyDescriptor(Canvas.prototype,'getContext');
  host.__ttInstallCanvasMock();
  const after = Object.getOwnPropertyDescriptor(Canvas.prototype,'getContext');
  assert.equal(after.enumerable,before.enumerable); assert.equal(after.configurable,before.configurable);
  assert.equal(host.DOMMatrix,HostMatrix); assert.equal(host.DOMMatrixReadOnly,HostReadOnly);
  const native = new Canvas(nativeContext()).getContext('2d');
  const matrix = new HostMatrix([2,0,0,3,4,5]);
  const readOnly = new HostReadOnly([3,0,0,4,5,6]);
  native.setTransform(matrix);
  assert.equal(native.setTransform.mock.calls.at(-1)[0],matrix);
  assert.deepEqual(native.calls.at(-1)[1],[2,0,0,3,4,5]);
  assert.deepEqual(plain(native.__getEvents().at(-1).transform),[2,0,0,3,4,5]);
  native.setTransform(readOnly);
  assert.deepEqual(plain(native.__getEvents().at(-1).transform),[3,0,0,4,5,6]);
  const captured = host.DOMMatrix; host.DOMMatrix = class Replaced {}; host.__ttInstallCanvasMock();
  assert.throws(() => native.setTransform(new host.DOMMatrix()),/object-form transforms/);
  assert.equal(captured,HostMatrix);
});

test('installed mock constructors keep all spy state and queued implementations authoritative', () => {
  const { host, Canvas, framework } = recorder({ Matrix:HostMatrix, ReadOnly:HostReadOnly });
  host.__ttInstallCanvasMock();
  class IndependentMatrix { constructor(values) { [this.a,this.b,this.c,this.d,this.e,this.f] = values; } }
  const accepted = [];
  class InstalledContext {
    constructor() { this.setTransform = framework.fn(this.setTransform.bind(this)); }
    __getEvents() { return []; }
    setTransform(...args) {
      if(args.length === 1 && args[0] instanceof IndependentMatrix) args = ['a','b','c','d','e','f'].map(key => args[0][key]);
      if(args.length !== 6) throw new TypeError('installed mock matrix brand');
      accepted.push(args); return 'installed-engine';
    }
  }
  host.CanvasRenderingContext2D = InstalledContext;
  assert.equal(host.CanvasRenderingContext2D,InstalledContext);
  const ctx = new InstalledContext(), matrixSpy = ctx.setTransform;
  const getContext = framework.fn(function () { return ctx; });
  getContext.internal = 'native internal sentinel'; Canvas.prototype.getContext = getContext;
  assert.equal(Canvas.prototype.getContext,getContext); assert.equal(getContext.internal,'native internal sentinel');
  const canvas = new Canvas({}); assert.equal(canvas.getContext('2d'),ctx);
  const matrix = new HostMatrix([2,0,0,3,4,5]);
  assert.equal(ctx.setTransform(matrix),'installed-engine');
  assert.equal(matrixSpy.mock.calls.at(-1)[0],matrix); assert.deepEqual(accepted.at(-1),[2,0,0,3,4,5]);
  const ownMatrix = new IndependentMatrix([4,0,0,5,6,7]); ctx.setTransform(ownMatrix);
  assert.equal(matrixSpy.mock.calls.at(-1)[0],ownMatrix); assert.deepEqual(accepted.at(-1),[4,0,0,5,6,7]);
  ctx.setTransform(1,0,0,1,0,0); assert.deepEqual(accepted.at(-1),[1,0,0,1,0,0]);
  assert.throws(() => ctx.setTransform({a:1}),/installed mock matrix brand/);
  matrixSpy.mockImplementation(value => { assert.equal(value,matrix); return 'custom override'; });
  assert.equal(ctx.setTransform(matrix),'custom override');
  matrixSpy.mockImplementationOnce(value => { assert.equal(value,matrix); return 'once override'; });
  assert.equal(ctx.setTransform(matrix),'once override'); assert.equal(ctx.setTransform(matrix),'custom override');
  matrixSpy.mockReset(); host.__ttInstallCanvasMock(); assert.equal(ctx.setTransform(matrix),undefined);
  matrixSpy.mockRestore(); assert.equal(ctx.setTransform(matrix),'installed-engine');
  getContext.mockImplementation(function (kind) { assert.equal(this,canvas); assert.equal(kind,'2d'); return 'custom result'; });
  getContext.mockReturnValueOnce('once result'); assert.equal(canvas.getContext('2d'),'once result');
  assert.equal(canvas.getContext('2d'),'custom result');
  getContext.mockReset(); host.__ttInstallCanvasMock(); assert.equal(canvas.getContext('2d'),undefined);
  getContext.mockRestore(); assert.equal(canvas.getContext('2d'),ctx);
  Canvas.prototype.getContext = null; host.__ttInstallCanvasMock(); assert.equal(Canvas.prototype.getContext,null);
  host.CanvasRenderingContext2D = InstalledContext;
  assert.equal(ctx.setTransform,matrixSpy);
});

test('constructor observer preserves descriptors, rejects no user constructor and bridges preinstalled classes', () => {
  const { host, Canvas } = recorder({ Matrix:HostMatrix });
  Object.defineProperty(host,'CanvasRenderingContext2D',{value:undefined,writable:true,configurable:true,enumerable:false});
  host.__ttInstallCanvasMock();
  const descriptor = Object.getOwnPropertyDescriptor(host,'CanvasRenderingContext2D');
  assert.equal(descriptor.configurable,true); assert.equal(descriptor.enumerable,false);
  host.__ttInstallCanvasMock();
  const arrow = () => {}; class NoHelpers {} class MissingMethod { __getEvents() {} }
  class WrongMethod { __getEvents() {} }
  Object.defineProperty(WrongMethod.prototype,'setTransform',{value:4,configurable:true});
  for(const constructor of [null,{},arrow,NoHelpers,MissingMethod,WrongMethod]) {
    host.CanvasRenderingContext2D = constructor; assert.equal(host.CanvasRenderingContext2D,constructor);
  }
  host.CanvasRenderingContext2D = null;
  Canvas.prototype.getContext = null; host.__ttInstallCanvasMock(); assert.equal(Canvas.prototype.getContext,null);
  const preinstalled = recorder({Matrix:HostMatrix});
  class AlreadyInstalled {
    __getEvents() { return []; }
    setTransform(...args) { return args; }
  }
  preinstalled.host.CanvasRenderingContext2D = AlreadyInstalled;
  preinstalled.host.__ttInstallCanvasMock();
  assert.equal(preinstalled.host.CanvasRenderingContext2D,AlreadyInstalled);
  assert.deepEqual(new AlreadyInstalled().setTransform(new HostMatrix([2,0,0,3,4,5])),[2,0,0,3,4,5]);
  class ProtectedMethod { __getEvents() {} }
  Object.defineProperty(ProtectedMethod.prototype,'setTransform',{value:()=>{},configurable:false,writable:false});
  assert.throws(()=>{host.CanvasRenderingContext2D=ProtectedMethod;},/setTransform/);
});

test('axe matcher validates result shapes, filtering, diagnostics and private refs', () => {
  for (const privateRefs of [true,false]) {
    const { host, matchers } = recorder({ privateRefs });
    host.__ttInstallAxeMatcher(); host.__ttInstallAxeMatcher();
    const matcher = matchers.toHaveNoViolations;
    assert.equal(matcher, host.__ttAxeMatcher);
    for (const invalid of [null, {}, { violations:null }]) assert.throws(() => matcher(invalid), /violations array/);
    const clean = matcher({ violations:[] });
    assert.equal(clean.pass, true); assert.match(clean.message(), /at least one/);
    const violations = [
      {id:'image-alt',help:'image name',impact:'critical',nodes:[{target:['img'],html:'<img>',failureSummary:'missing alt'}]},
      {id:'button-name',help:'button name',impact:'serious',nodes:[{target:['button'],html:'<button></button>'}]},
    ];
    for (const toolOptions of [undefined, {}, {impactLevels:[]}, {impactLevels:'invalid'}]) {
      const result = matcher({violations,toolOptions}); assert.equal(result.pass,false);
      assert.match(result.message(), /image-alt.*image name/); assert.match(result.message(), /missing alt/);
    }
    const filtered = matcher({violations,toolOptions:{impactLevels:['serious']}});
    assert.equal(filtered.actual.length,1); assert.equal(filtered.actual[0].id,'button-name');
    assert.match(filtered.message(), /<button><\/button>/);
    assert.equal(matcher({violations,toolOptions:{impactLevels:['minor']}}).pass,true);
  }
});

// Unit adapter tests inject an engine transport double. They assert forwarding and lifecycle,
// never classify fixture HTML or pretend to be accessibility audit integration tests.
function adapter({jestMode = true, matcher = () => {}, document = true, screen = true} = {}) {
  const calls = { configurations:[], runs:[] };
  const body = { innerHTML:'original-body', contains: value => value?.attached === true };
  const engine = {
    getRules(categories) { assert.deepEqual(plain(categories),['cat.color']); return [{ruleId:'color-contrast'}]; },
    configure(options) { calls.configurations.push(options); },
    run(context, options, callback) { calls.runs.push({ context, options, callback }); },
  };
  const host = { module:{exports:{}}, document:document ? {body} : undefined, screen:screen ? {} : undefined, __ttAxeMatcher:matcher, __TT_AXE_CORE__:'unit-engine', __TT_AXE_JEST__:jestMode,
    require(spec) { assert.equal(spec,'unit-engine'); return engine; } };
  vm.createContext(host);
  const source = fs.readFileSync(ADAPTER,'utf8');
  vm.runInContext(source,host,{filename:ADAPTER});
  return {host, engine, calls, body, api:host.module.exports};
}

test('adapter exports match both package shapes and defaults never substitute an engine', () => {
  assert.throws(() => adapter({matcher:null}), /matcher installer/);
  const jest = adapter(); assert.equal(typeof jest.api.toHaveNoViolations.toHaveNoViolations,'function');
  assert.deepEqual(plain(jest.calls.configurations[0]),{rules:[{id:'color-contrast',enabled:false}]});
  const vitest = adapter({jestMode:false}); assert.equal(typeof vitest.api.toHaveNoViolations,'function');
  assert.deepEqual(plain(vitest.calls.configurations[0]),{rules:[]});
  assert.throws(() => adapter({document:false}).api.axe('<button>Go</button>'), /DOM environment/);
  assert.throws(() => adapter({screen:false}).api.axe('<button>Go</button>'), /window.screen/);
});

test('adapter mounts strings and detached elements, preserves attached context and merges options', async () => {
  const {api,calls,body} = adapter();
  const run = api.configureAxe({globalOptions:{branding:{brand:'test'},rules:[{id:'image-alt',enabled:false}]},runOnly:{type:'rule',values:['a','b']},rules:{a:{enabled:true}},nullable:null});
  assert.equal(calls.configurations.at(-1).branding.brand,'test');
  assert.equal(calls.configurations.at(-1).rules.length,2);
  const pending = run('<button>Go</button>',{runOnly:{values:['c']},rules:{b:{enabled:false}},scalar:1});
  assert.equal(body.innerHTML,'<button>Go</button>');
  assert.deepEqual(plain(calls.runs.at(-1).options),{runOnly:{type:'rule',values:['c','b']},rules:{a:{enabled:true},b:{enabled:false}},nullable:null,scalar:1});
  const marker = Object.freeze({transportMarker:'identity only; not audit results'});
  calls.runs.at(-1).callback(null,marker); assert.equal(await pending,marker); assert.equal(body.innerHTML,'original-body');
  const detached = run({tagName:'BUTTON',outerHTML:'<button>Detached</button>'});
  assert.equal(body.innerHTML,'<button>Detached</button>'); calls.runs.at(-1).callback(null,marker); await detached;
  assert.equal(body.innerHTML,'original-body');
  const attachedNode = {tagName:'BUTTON',attached:true}; const attached = run(attachedNode);
  assert.equal(calls.runs.at(-1).context,attachedNode); calls.runs.at(-1).callback(null,marker); await attached;
  assert.equal(body.innerHTML,'original-body');
  for (const bad of [null,{},'plain text',4]) assert.throws(() => api.axe(bad), /markup string/);
});

test('adapter restores on sync/async engine errors and rejects unsafe keys', async () => {
  const {api,calls,body,engine} = adapter();
  const asyncError = api.axe('<div>temporary</div>'); const failure = new Error('engine callback failure');
  calls.runs.at(-1).callback(failure); await assert.rejects(asyncError,error => error === failure);
  assert.equal(body.innerHTML,'original-body');
  engine.run = () => { throw failure; };
  await assert.rejects(api.axe('<div>temporary</div>'),error => error === failure);
  assert.equal(body.innerHTML,'original-body');
  for (const key of ['__proto__','prototype','constructor']) {
    const options = JSON.parse(`{"${key}": {"polluted": true}}`);
    await assert.rejects(api.axe('<div>temporary</div>',options),/Unsafe axe option key/);
    assert.equal(body.innerHTML,'original-body');
  }
  assert.equal({}.polluted,undefined);
});
