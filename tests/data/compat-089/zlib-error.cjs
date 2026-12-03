const { Transform }=require('node:stream');
const {createInflateRaw,deflateRawSync}=require('node:zlib');
test('zlib output errors are observable by the returned stream consumer', async()=>{
 function open(){ return new Promise(resolve=>setImmediate(()=>{
  const inflate=createInflateRaw();
  const output=new Transform({transform(chunk,encoding,done){done(new Error('size exceeded'));}});
  inflate.pipe(output);
  inflate.end(deflateRawSync(Buffer.from('x'.repeat(5000))));
  resolve(output); })).then(stream=>stream);
 }
 const stream=await open();
 await expect((async()=>{for await(const chunk of stream){}})()).rejects.toThrow('size exceeded');
});
