
const https=require('node:https'),fs=require('node:fs');
test('one native poll does bounded response work',async()=>{
 const original=globalThis.__ttHttp;let maximum=0;
 globalThis.__ttHttp=(operation,args)=>{
  const text=original(operation,args);
  if(operation==='poll') {const events=JSON.parse(text).value||[];const count=events.filter(e=>e.kind==='data').reduce((n,e)=>n+Buffer.from(e.data,'base64').length,0);maximum=Math.max(maximum,count);}
  return text;
 };
 try {
  const size=await new Promise((resolve,reject)=>{
   const request=https.get('https://localhost:'+process.env.TEST_HTTPS_PORT+'/large',{ca:fs.readFileSync(process.env.TEST_HTTPS_CA)},res=>{let count=0;res.on('data',c=>count+=c.length);res.on('error',reject);res.on('end',()=>resolve(count));});request.on('error',reject);
  });
  expect(size).toBe(12*1024*1024);console.log('Maximum poll body bytes:',maximum);expect(maximum).toBeLessThanOrEqual(1024*1024);
 } finally {globalThis.__ttHttp=original;}
});
