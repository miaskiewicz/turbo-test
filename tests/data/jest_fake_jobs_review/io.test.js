afterEach(()=>jest.useRealTimers());
test('native watcher close remains real with fake user jobs', async()=>{
 jest.useFakeTimers();
 const fs=require('node:fs');
 fs.mkdirSync('io-watched',{recursive:true});
 const watcher=fs.watch(fs.realpathSync('io-watched'));
 const seen=[];
 const closed=new Promise(resolve=>watcher.once('close',()=>{
  process.nextTick(()=>seen.push('tick'));
  queueMicrotask(()=>seen.push('micro'));
  resolve();
 }));
 watcher.close();await closed;
 expect(seen).toEqual([]);jest.runAllTicks();expect(seen).toEqual(['tick','micro']);
},1000);
test('native server callbacks remain real after lazy require under fake user jobs', async()=>{
 jest.useFakeTimers();
 const http=require('node:http');
 const seen=[];
 const server=http.createServer((q,s)=>s.end('ok'));
 await new Promise(resolve=>server.listen(0,'127.0.0.1',()=>{
  queueMicrotask(()=>seen.push('micro'));resolve();
 }));
 expect(seen).toEqual([]);jest.runAllTicks();expect(seen).toEqual(['micro']);
 await new Promise(resolve=>server.close(resolve));
},1000);
