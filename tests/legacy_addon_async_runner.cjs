'use strict';
// Portable acceptance driver: no native fixture compiler or V8 SDK is needed at runtime.
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {spawnSync} = require('node:child_process');
const binary = process.argv[2];
const chai = process.argv[3] || process.env.TURBO_CHAI;
if (!binary || !chai) throw new Error('Usage: node legacy_addon_async_runner.cjs /absolute/turbo-test /absolute/chai/index.js');
const project = fs.mkdtempSync(path.join(os.tmpdir(),'tt-addon-async-runner-'));
const selected = path.join(project,'node_modules','async-selected');
fs.mkdirSync(selected,{recursive:true});
fs.writeFileSync(path.join(project,'package.json'),'{"private":true}');
fs.writeFileSync(path.join(selected,'package.json'),'{"name":"async-selected","main":"index.cjs"}');
fs.writeFileSync(path.join(selected,'index.cjs'),`
exports.promise=value=>Promise.resolve(value);
exports.reject=()=>Promise.reject(Object.assign(new TypeError('worker reject'),{code:'E_WORKER'}));
exports.later=(value,cb)=>{setTimeout(()=>cb(null,value),5);return 'started'};
exports.callbackPromise=cb=>Promise.resolve(cb(5)).then(value=>value+2);
exports.add=(a,b)=>a+b;exports.readReceiver=function(){return this.value};
exports.never=()=>new Promise(()=>{});
exports.delayed=value=>new Promise(resolve=>setTimeout(()=>resolve(value),8));
exports.crash=()=>process.exit(3);
exports.throwValue=value=>{throw value};exports.rejectValue=value=>Promise.reject(value);
exports.catchValue=cb=>{try{cb()}catch(value){return value}};
exports.pending=exports.delayed(91);
`);
const prelude=`import {test,expect,vi} from 'vitest';
import {createRequire} from 'node:module';
import vm from 'node:vm';
const require=createRequire(import.meta.url);let addon=require('async-selected');
`;
fs.writeFileSync(path.join(project,'async.test.js'),prelude+`
test('Promise result and rejection',async()=>{
 expect(await addon.promise(42)).toBe(42);
 await expect(addon.reject()).rejects.toThrow('worker reject');
});
test('ordinary receiver custom prototypes retain an Object constructor',()=>{
 const prototype={constructor:Object};const receiver=Object.assign(Object.create(prototype),{value:42});
 expect(addon.readReceiver.call(receiver)).toBe(42);
});
test('owner getter transports foreign and altered-prototype Promises',async()=>{
 const foreign=vm.runInNewContext('Promise.resolve(42)');
 expect(foreign instanceof Promise).toBe(false);
 expect(await addon.readReceiver.call({get value(){return foreign}})).toBe(42);
 const altered=Promise.resolve(43);Object.setPrototypeOf(altered,Object.prototype);
 expect(altered instanceof Promise).toBe(false);
 const roundTrip=addon.readReceiver.call({get value(){return altered}});
 expect(roundTrip).toBe(altered);
 expect(await Promise.prototype.then.call(roundTrip,value=>value)).toBe(43);
});
test('Promise callback return and reentry',async()=>{
 expect(await addon.callbackPromise(async value=>addon.add(value,35))).toBe(42);
});
test('primitive throws and rejections retain identity',async()=>{
 let caught;try{addon.throwValue(42)}catch(value){caught=value}expect(caught).toBe(42);
 const symbol=Symbol.for('async-rejection');let rejected;try{await addon.rejectValue(symbol)}catch(value){rejected=value}expect(rejected).toBe(symbol);
 expect(addon.catchValue(()=>{throw 43})).toBe(43);
});
test('fake timers do not stop child callbacks',async()=>{
 vi.useFakeTimers();
 try { expect(await new Promise((ok,no)=>addon.later(42,(err,value)=>err?no(err):ok(value)))).toBe(42); }
 finally { vi.useRealTimers(); }
});
test('next async test resumes real service',async()=>{
 expect(await new Promise((ok,no)=>addon.later(43,(err,value)=>err?no(err):ok(value)))).toBe(43);
});
test('cancelled Promise does not poison another result',async()=>{
 const pending=addon.never(), independent=addon.delayed(44);
 const rejection=expect(pending).rejects.toThrow('cancelled');
 expect(globalThis.__ttLegacyAddonBridge.cancel(pending)).toBe(true);
 await rejection; expect(await independent).toBe(44);
});
test('releasing a pending Promise rejects its observer without poisoning other work',async()=>{
 const pending=addon.never(), independent=addon.delayed(46);
 const rejection=expect(pending).rejects.toThrow('released');
 expect(globalThis.__ttLegacyAddonBridge.release(pending)).toBe(true);
 await rejection;expect(await independent).toBe(46);
});
test('worker death invalidates pending and old references',async()=>{
 const pending=addon.never(), rejection=expect(pending).rejects.toThrow();
 expect(()=>addon.crash()).toThrow(); await rejection;
 const fresh=globalThis.__ttLegacyAddonBridge.load(require.resolve('async-selected'));
 expect(await fresh.promise(45)).toBe(45);
 expect(()=>addon.add(1,2)).toThrow('released');addon=fresh;
});
`);
if(process.env.TT_ASYNC_LIBXML) {
 fs.appendFileSync(path.join(selected,'index.cjs'),`const xml=require(${JSON.stringify(process.env.TT_ASYNC_LIBXML)});
 exports.xml=xml;exports.laterSax=cb=>{setTimeout(()=>new xml.SaxParser({startElementNS:cb}).parseString('<later/>'),5);return 'started'};`);
 fs.appendFileSync(path.join(project,'async.test.js'),`
 test('real libxmljs2 SAX callbacks reenter native methods and arrive asynchronously',async()=>{
 const xml=addon.xml, seen=[];
 const parser=new xml.SaxParser({startElementNS(name){seen.push(name);expect(xml.parseXml('<nested/>').root().name()).toBe('nested')}});
 parser.parseString('<root><child/></root>');expect(seen).toEqual(['root','child']);
 expect(await new Promise(resolve=>addon.laterSax(name=>resolve(name)))).toBe('later');
 });`);
}
let files=['async.test.js'];
if(process.env.TT_ASYNC_REUSE) {
 fs.writeFileSync(path.join(project,'vitest.config.ts'),"export default {test:{isolate:false}};\n");
 const holder=path.join(project,'node_modules','guest-holder');fs.mkdirSync(holder,{recursive:true});
 fs.writeFileSync(path.join(holder,'index.js'),'module.exports = {};');
 fs.writeFileSync(path.join(project,'a.test.js'),prelude+`const state=globalThis[Symbol.for('tt-async-carry')]={}; test('retain pending work across files',()=>{
 state.promise=addon.delayed(91);
 state.callback=new Promise((ok,no)=>addon.later(92,(err,value)=>err?no(err):ok(value)));
 expect(true).toBe(true);
 });`);
 fs.writeFileSync(path.join(project,'b.test.js'),`import {test,expect} from 'vitest'; import {createRequire} from 'node:module';
const state=globalThis[Symbol.for('tt-async-carry')];createRequire(import.meta.url)('node:fs').appendFileSync(${JSON.stringify(path.join(project,'reuse-attempts'))},String(!!state)+'\\n');
 test('resume retained work without another bridge operation',async()=>{
 expect(await state.promise).toBe(91);expect(await state.callback).toBe(92);
 });`);
 files=['a.test.js','b.test.js'];
}
const args=['--environment',process.env.TT_ASYNC_ENV||'node','--jobs','1','--reporter','json',...(process.env.TT_ASYNC_REUSE?['--no-isolate']:[]), ...(process.env.TT_ASYNC_FILTER?['-t',process.env.TT_ASYNC_FILTER]:[]),...files];
try {
 const result=spawnSync(path.resolve(binary),args,{cwd:project,env:{...process.env,TURBO_CHAI:path.resolve(chai),TURBO_LEGACY_ADDON_BRIDGE:'1',TURBO_LEGACY_ADDON_PACKAGES:'async-selected'},encoding:'utf8',timeout:45000});
 process.stdout.write(result.stdout||'');process.stderr.write(result.stderr||'');
 const attempts=path.join(project,'reuse-attempts');if(fs.existsSync(attempts)) process.stderr.write('reuse attempts: '+JSON.stringify(fs.readFileSync(attempts,'utf8'))+'\n');
 if(result.error) throw result.error;
 process.exitCode=result.status===null?1:result.status;
} finally { if(process.env.TT_KEEP_ASYNC_FIXTURE) console.log('fixture:',project);else fs.rmSync(project,{recursive:true,force:true}); }
