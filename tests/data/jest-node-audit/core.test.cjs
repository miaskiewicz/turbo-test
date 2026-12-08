const probe = require('./probe.cjs');
const {Readable,Writable}=require('node:stream');
const consumers=require('node:stream/consumers');
probe('consumers string chunks preserve lone surrogates', async()=>[...(await consumers.text(Readable.from(['\ud800'])))].map(c=>c.charCodeAt(0)));
probe('consumers text mixes string and split bytes',()=>consumers.text(Readable.from([Buffer.from([0xe2]),'x',Buffer.from([0x82,0xac])])));
probe('consumers json string BOM',()=>probe.error(()=>consumers.json(Readable.from(['\ufeff{"a":1}']))));
probe('consumers buffer handles split bytes',async()=>[...await consumers.buffer(Readable.from([Buffer.from([0xe2]),Buffer.from([0x82,0xac])]))]);
probe('consumers empty forms',async()=>({text:await consumers.text(Readable.from([])),bytes:[...await consumers.buffer(Readable.from([]))],blob:(await consumers.blob(Readable.from([]))).size}));
probe('consumers preserves source errors',()=>probe.error(()=>consumers.text((async function*(){yield Buffer.from('ok');throw Object.assign(new Error('boom'),{code:'AUDIT'});})())));
function capture(options={}) {
 const stdout=[],stderr=[];
 const stream=chunks=>new Writable({write(chunk,encoding,done){chunks.push(chunk.toString());done();}});
 return {stdout,stderr,console:new (require('node:console').Console)({stdout:stream(stdout),stderr:stream(stderr),...options})};
}
probe('Console method surface',()=>{
 const {console:c}=capture();return ['log','info','debug','warn','error','dir','assert','count','countReset','group','groupCollapsed','groupEnd','time','timeLog','timeEnd','trace','table','clear'].map(name=>[name,typeof c[name]]);
});
probe('Console assert formatting',()=>{const {console:c,stderr}=capture();c.assert(false);c.assert(false,'hello %s','there');c.assert(true,'hidden');return stderr;});
probe('Console group and counter output',()=>{const {console:c,stdout}=capture();c.count('a');c.count('a');c.countReset('a');c.count('a');c.group('outer');c.log('inner');c.groupEnd();c.log('after');return stdout;});
probe('Console synchronous write error default',()=>probe.error(()=>{const c=new (require('node:console').Console)({write(){throw new Error('write failed');}});c.log('x');}));
probe('Console synchronous write error opt out',()=>probe.error(()=>{const c=new (require('node:console').Console)({stdout:{write(){throw new Error('write failed');}},ignoreErrors:false});c.log('x');}));
probe('crypto advertised digests work',()=>require('node:crypto').getHashes().filter(name=>['md5','sha1','sha256'].includes(name)).map(name=>[name,require('node:crypto').createHash(name).update('audit').digest('hex')]).sort());
probe('crypto advertised ciphers work',()=>{const c=require('node:crypto');return ['aes-256-gcm'].filter(name=>c.getCiphers().includes(name)).map(name=>{const cipher=c.createCipheriv(name,Buffer.alloc(32),Buffer.alloc(12));const bytes=Buffer.concat([cipher.update('audit'),cipher.final()]);const d=c.createDecipheriv(name,Buffer.alloc(32),Buffer.alloc(12));d.setAuthTag(cipher.getAuthTag());return [name,Buffer.concat([d.update(bytes),d.final()]).toString()];});});
probe('byte compare handles shared and sliced arrays',()=>{const a=Buffer.from(new SharedArrayBuffer(8));a[2]=9;const b=Buffer.from([9]);return [a.subarray(2,3).equals(b),Buffer.compare(a.subarray(2,3),b),require('node:util').isDeepStrictEqual(a.subarray(2,3),b)];});
probe('deep byte equality preserves named properties',()=>{const a=Buffer.from([1]),b=Buffer.from([1]);a.extra=1;b.extra=2;return require('node:util').isDeepStrictEqual(a,b);});
probe('Console callable constructor and positional stderr',()=>{
 const Console=require('node:console').Console;const out=[],err=[];
 const stdout=new Writable({write(c,e,cb){out.push(c.toString());cb();}}),stderr=new Writable({write(c,e,cb){err.push(c.toString());cb();}});
 const c=Console(stdout,stderr);const log=c.log;log('out');c.error('err');return {instance:c instanceof Console,out,err};
});
for(const value of [null,{}, {write:42}])probe('Console invalid stream '+JSON.stringify(value),()=>probe.error(()=>new (require('node:console').Console)(value)));
for(const value of [-1,1.5,1001,'2'])probe('Console invalid indentation '+JSON.stringify(value),()=>probe.error(()=>capture({groupIndentation:value})));
probe('Console indentation options and multiline groups',()=>{const {console:c,stdout}=capture({groupIndentation:3,inspectOptions:{depth:1}});c.groupCollapsed();c.log('a\nb');c.groupEnd();c.groupEnd();c.dir({a:{b:1}});return stdout;});
probe('Console object assertion and aliases',()=>{const {console:c,stdout,stderr}=capture();c.info('a');c.debug('b');c.warn('c');c.assert(false,{x:1});return {stdout,stderr};});
probe('Console preserves caller error listeners',()=>{
 const chunks=[],stream=new Writable({write(c,e,cb){chunks.push(c.toString());cb();}});const listener=()=>{};stream.on('error',listener);
 new (require('node:console').Console)(stream).log('x');return {chunks,listeners:stream.listeners('error').length};
});
probe('Console valid stream synchronous write errors',()=>probe.error(()=>{
 const stream=new Writable({write(c,e,cb){cb();}});stream.write=()=>{throw new Error('write failed');};new (require('node:console').Console)(stream).log('x');
}));
probe('Console async write errors are consumed',async()=>{
 const stream=new Writable({write(c,e,cb){setImmediate(()=>cb(new Error('write failed')));}});
 new (require('node:console').Console)(stream).log('x');await new Promise(resolve=>setTimeout(resolve,10));return stream.listenerCount('error');
});
probe('Console stack overflow is not swallowed',()=>probe.error(()=>{
 const stream=new Writable({write(c,e,cb){cb();}});stream.write=function recur(){return recur();};new (require('node:console').Console)(stream).log('x');
}));
probe('Console time lifecycle',async()=>{const {console:c,stdout}=capture();c.time('a');await new Promise(resolve=>setTimeout(resolve,2));c.timeLog('a','extra');c.timeEnd('a');return stdout.map(line=>line.replace(/\d+\.\d+ms/g,'<time>ms'));});
probe('Console clear uses terminal capability',()=>{const {console:c,stdout}=capture();const previous=process.env.TERM;try{c.clear();c._stdout.isTTY=true;process.env.TERM='dumb';c.clear();process.env.TERM='xterm';c.clear();return stdout.join('');}finally{if(previous===undefined)delete process.env.TERM;else process.env.TERM=previous;}});
probe('Console trace message',()=>{const {console:c,stderr}=capture();c.trace('hello %s','there');return stderr[0].split('\n')[0];});
probe('Console table real rows',()=>{
 const inputs=[42,null,{},[],[{a:1},{a:2}],{a:1,b:null,c:{x:'s'}},new Map([['x',1]]),new Set(['x']),[{a:{x:1,y:2,z:3}}]];
 return inputs.map(value=>{const {console:c,stdout}=capture();c.table(value);return stdout.join('');});
});
probe('Console table explicit properties',()=>{const {console:c,stdout}=capture();c.table([{a:1,b:2}],['b']);c.table([{a:1}],[]);return stdout.join('');});
probe('Console table invalid properties',()=>probe.error(()=>capture().console.table([], 'a')));
probe('Console default counters and timers',()=>{
 const {console:c,stdout}=capture();c.count();c.count();c.countReset();c.count();c.time();c.timeLog();c.timeEnd();
 return stdout.map(text=>text.replace(/\d+\.\d+ms/g,'<time>'));
});
probe('Console timer and counter warnings',()=>{
 const {console:c}=capture(),warnings=[];const previous=process.emitWarning;process.emitWarning=warning=>warnings.push(warning);
 try{c.countReset();c.time('a');c.time('a');c.timeLog('missing');c.timeEnd('missing');return warnings;}
 finally{process.emitWarning=previous;}
});
probe('Console table handles large row counts without argument overflow',()=>{
 const {console:c,stdout}=capture();c.table(Array.from({length:140000},(_,i)=>i));const text=stdout.join('');
 return {lines:text.split('\n').length,first:text.includes('│ 0 '),last:text.includes('139999'),length:text.length};
});
