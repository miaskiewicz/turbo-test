const testCase=globalThis.test||require('node:test');
const assert=require('node:assert/strict');
const http=require('node:http');
testCase('HTTP request and response support slow binary async iteration',async()=>{
  const server=http.createServer(async(request,response)=>{
    const chunks=[];
    for await(const chunk of request)chunks.push(Buffer.from(chunk));
    const bytes=Buffer.concat(chunks);
    response.writeHead(200,{'Content-Length':bytes.length});
    response.end(bytes);
  });
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
  try{
    const payload=Buffer.alloc(160123);for(let i=0;i<payload.length;i++)payload[i]=i%256;
    const response=await new Promise((resolve,reject)=>{
      const request=http.request({hostname:'127.0.0.1',port:server.address().port,method:'POST',headers:{'Content-Length':payload.length}},resolve);
      request.on('error',reject);request.end(payload);
    });
    const chunks=[];
    for await(const chunk of response){chunks.push(Buffer.from(chunk));await new Promise(resolve=>setTimeout(resolve,2));}
    assert.deepEqual(Buffer.concat(chunks),payload);
  }finally{await new Promise(resolve=>server.close(resolve));}
});
