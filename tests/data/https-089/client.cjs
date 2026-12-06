const https=require('node:https');
const fs=require('node:fs');
const ca=fs.readFileSync(process.env.TEST_HTTPS_CA,'utf8');
const base='https://localhost:'+process.env.TEST_HTTPS_PORT;
function exchange(url,options={},body){
 return new Promise((resolve,reject)=>{
  const req=https.request(url,{ca,...options},res=>{
   const encrypted=res.socket.encrypted;const chunks=[];res.on('data',chunk=>chunks.push(chunk));res.on('error',reject);
   res.on('end',()=>resolve({res,encrypted,body:Buffer.concat(chunks)}));
  });
  req.on('error',reject);req.end(body);
 });
}
test('HTTPS verifies custom CA and streams the exact response',async()=>{
 const {res,body,encrypted}=await exchange(base+'/stream');
 expect(res.statusCode).toBe(201);expect(res.headers['x-oracle']).toBe('tls');expect(body.toString()).toBe('hello:secure');
 expect(encrypted).toBe(true);
});
test('HTTPS POST streams request bytes',async()=>{
 const {body}=await exchange(base+'/post',{method:'POST'},Buffer.from('payload'));
 expect(body.toString()).toBe('hello:payload');
});
test('HTTPS does not follow redirects behind the caller',async()=>{
 const {res}=await exchange(base+'/redirect');expect(res.statusCode).toBe(302);expect(res.headers.location).toBe('/stream');
});
test('HTTPS rejects an untrusted certificate',async()=>{
 await expect(exchange(base+'/stream',{ca:[]})).rejects.toMatchObject({code:expect.stringMatching(/CERT|ISSUER|VERIFY/)});
});
test('HTTPS verifies hostname against certificate',async()=>{
 await expect(exchange(base+'/stream',{servername:'wrong.invalid'})).rejects.toMatchObject({code:'ERR_TLS_CERT_ALTNAME_INVALID'});
});
test('HTTPS large response is not capped by pending request bytes',async()=>{
 const {body}=await exchange(base+'/large');expect(body.length).toBe(12*1024*1024);expect(body[body.length-1]).toBe(121);
});

test('HTTPS explicit verification opt-out is limited to that request',async()=>{
 const {body}=await exchange(base+'/stream',{ca:[],rejectUnauthorized:false});expect(body.toString()).toBe('hello:secure');
 await expect(exchange(base+'/stream',{ca:[]})).rejects.toMatchObject({code:expect.stringMatching(/CERT|ISSUER|VERIFY/)});
});
test('HTTPS request timeout can destroy pending network work',async()=>{
 await expect(new Promise((resolve,reject)=>{
  const request=https.get(base+'/slow',{ca},res=>{res.resume();resolve('unexpected response');});
  request.on('error',reject);request.setTimeout(20,()=>request.destroy(Object.assign(new Error('probe timeout'),{code:'PROBE_TIMEOUT'})));
 })).rejects.toMatchObject({code:'PROBE_TIMEOUT'});
});

test('HTTPS URL credentials supply Basic auth unless a header overrides them',async()=>{
 const input=new URL(base+'/auth');input.username='user';input.password='pa:ss';
 const first=await exchange(input.href);expect(first.body.toString()).toBe('Basic '+Buffer.from('user:pa:ss').toString('base64'));
 const second=await exchange(input.href,{headers:{Authorization:'Bearer explicit'}});expect(second.body.toString()).toBe('Bearer explicit');
});
