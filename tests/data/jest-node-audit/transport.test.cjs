const probe=require('./probe.cjs');
for(const name of ['http','https']) {
 probe(name+' Agent options',()=>{const {Agent}=require('node:'+name);const a=new Agent({keepAlive:true,keepAliveMsecs:123,maxSockets:3,maxFreeSockets:2,maxTotalSockets:5,scheduling:'fifo'});const r={keepAlive:a.keepAlive,keepAliveMsecs:a.keepAliveMsecs,maxSockets:a.maxSockets,maxFreeSockets:a.maxFreeSockets,maxTotalSockets:a.maxTotalSockets,scheduling:a.scheduling};a.destroy();return r;});
 probe(name+' Agent names distinguish destinations',()=>{const a=new (require('node:'+name).Agent)();const names=[a.getName({host:'localhost',port:80}),a.getName({host:'localhost',port:81}),a.getName({host:'127.0.0.1',port:80})];a.destroy();return {distinct:new Set(names).size===3};});
}
probe('HTTP accepts a non-keepalive custom Agent',async()=>{
 const http=require('node:http');const agent=new http.Agent({keepAlive:false});const server=http.createServer((req,res)=>res.end('ok'));
 await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
 try{return await new Promise((resolve,reject)=>{http.get({host:'127.0.0.1',port:server.address().port,agent},res=>{const chunks=[];res.on('data',c=>chunks.push(c));res.on('end',()=>resolve(Buffer.concat(chunks).toString()));res.on('error',reject);}).on('error',reject);});}
 finally{agent.destroy();await new Promise(resolve=>server.close(resolve));}
});
probe('Unix socket addresses and cleanup',async()=>{
 const net=require('node:net'),fs=require('node:fs');const path='/tmp/tt-node-audit-'+process.pid+'.sock';const server=net.createServer(socket=>socket.end('ok'));
 await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(path,resolve);});
 try{return await new Promise((resolve,reject)=>{const s=net.connect({path});s.on('error',reject);s.on('connect',()=>{const value={server:server.address()===path,address:s.address(),remote:s.remoteAddress||null};s.on('end',()=>resolve(value));s.resume();});});}
 finally{await new Promise(resolve=>server.close(resolve));if(fs.existsSync(path))fs.unlinkSync(path);}
});
probe('Unix missing path error',()=>new Promise(resolve=>require('node:net').connect('/tmp/turbo-audit-no-listener.sock').on('error',e=>resolve({name:e.name,code:e.code}))));
probe('Unix non-string path validation',()=>probe.error(()=>require('node:net').connect({path:42})));
probe('HTTP Agent names cover default and local address',()=>{
 const a=new (require('node:http').Agent)();return [a.getName(),a.getName({localAddress:'127.0.0.1',family:4}),a.getName({host:'example.test',port:80,family:6})];
});
probe('HTTP Agent invalid scheduling',()=>probe.error(()=>new (require('node:http').Agent)({scheduling:'random'})));
probe('HTTP rejects invalid agent',()=>probe.error(()=>require('node:http').request({agent:{}})));
probe('HTTP rejects agent protocol mismatch',()=>{const a=new (require('node:http').Agent)();a.protocol='https:';return probe.error(()=>require('node:http').request({agent:a}));});
// Node 26.11 uses a direct null prototype; 26.15 uses an empty null-rooted one.
function safeAgentOptionsPrototype(options) {
 const parent=Object.getPrototypeOf(options);
 return options.constructor===undefined && (parent===null ||
  (Object.getPrototypeOf(parent)===null && Reflect.ownKeys(parent).length===0));
}
probe('HTTP Agent callable constructor and options identity',()=>{
 const empty=Object.create(null);
 for(const [options,safe] of [[Object.create(null),true],[Object.create(empty),true],
  [{},false],[Object.create({}),false],
  [Object.create(Object.assign(Object.create(null),{constructor:undefined})),false],
  [Object.create(Object.assign(Object.create(null),{pollution:true})),false]]) {
  expect(safeAgentOptionsPrototype(options)).toBe(safe);
 }
 const {Agent}=require('node:http');const a=Agent({keepAlive:true});
 return {instance:a instanceof Agent,constructor:a.constructor===Agent,
  safeOptionsPrototype:safeAgentOptionsPrototype(a.options),
  optionsConstructorUndefined:a.options.constructor===undefined,noDelay:a.options.noDelay};
});
probe('HTTP Agent edge defaults and limits',()=>{
 const {Agent}=require('node:http');return [null,{keepAliveMsecs:0,maxFreeSockets:0},{keepAlive:'yes'},{noDelay:false},{scheduling:''},{maxTotalSockets:0},{maxTotalSockets:null},{maxTotalSockets:'2'},{maxTotalSockets:NaN},{maxTotalSockets:1.5},{defaultPort:81,protocol:'custom:'}].map(options=>{
  try{const a=new Agent(options);return {keepAlive:a.keepAlive,keepAliveMsecs:a.keepAliveMsecs,maxFreeSockets:a.maxFreeSockets,maxTotalSockets:a.maxTotalSockets,scheduling:a.scheduling,defaultPort:a.defaultPort,protocol:a.protocol,noDelay:a.options.noDelay};}
  catch(error){return {name:error.name,code:error.code||null};}
 });
});
probe('HTTP Agent destroy drains idle and active sockets',()=>{
 const a=new (require('node:http').Agent)(),calls=[];a.sockets.active=[{destroy(){calls.push('active');}}];a.freeSockets.idle=[{destroy(){calls.push('idle');}}];a.destroy();return calls;
});
probe('HTTPS Agent callable constructor keeps subclass identity',()=>{
 const {Agent}=require('node:https');const a=Agent({keepAlive:true});class Child extends Agent {} const child=new Child();
 return {instance:a instanceof Agent,constructor:a.constructor===Agent,protocol:a.protocol,port:a.defaultPort,child:child instanceof Child};
});
probe('HTTP Agent default port drives connection and Host header',async()=>{
 const http=require('node:http'),server=http.createServer((req,res)=>res.end(req.headers.host));
 await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
 const agent=new http.Agent({defaultPort:server.address().port});let reads=0;Object.defineProperty(agent,'defaultPort',{get(){reads++;return server.address().port;}});
 try{const results=[];for(const options of [{agent},{defaultPort:server.address().port}])results.push(await new Promise(resolve=>{http.get({host:'127.0.0.1',...options},res=>{const chunks=[];res.on('data',c=>chunks.push(c));res.on('end',()=>resolve({body:Buffer.concat(chunks).toString()}));res.on('error',e=>resolve({error:e.code||e.name}));}).on('error',e=>resolve({error:e.code||e.name}));}));return {results,reads};}
 finally{agent.destroy();await new Promise(resolve=>server.close(resolve));}
});
