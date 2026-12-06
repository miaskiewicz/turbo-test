const fs=require('node:fs');
const os=require('node:os');
const path=require('node:path');
const base='https://localhost:'+process.env.TEST_HTTPS_PORT;
test('follow-redirects observes native socket timeout and follows Location',async()=>{
 const {https}=require(process.env.TEST_REDIRECT_MODULE);
 const result=await new Promise((resolve,reject)=>{
  const req=https.get(base+'/redirect',{ca:fs.readFileSync(process.env.TEST_HTTPS_CA)},res=>{
   let body='';res.on('data',chunk=>body+=chunk);res.on('error',reject);res.on('end',()=>resolve(body));
  });
  req.on('error',reject);req.setTimeout(1000,()=>req.destroy(new Error('redirect timed out')));
 });
 expect(result).toBe('hello:secure');
});
test('Mongo downloader uses fresh files, verifies TLS and matches archive MD5',async()=>{
 for(const name of ['HTTP_PROXY','HTTPS_PROXY','http_proxy','https_proxy','npm_config_proxy','npm_config_https-proxy','yarn_proxy','yarn_https-proxy'])delete process.env[name];
 const {MongoBinaryDownload}=require(process.env.TEST_MONGODB_DOWNLOAD_MODULE);
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'tt-mongo-download-'));
 const before=process.env.MONGOMS_DOWNLOAD_URL;
 process.env.MONGOMS_DOWNLOAD_URL=base+'/mongo.tgz';
 try {
  const downloader=new MongoBinaryDownload({downloadDir:dir,platform:'linux',arch:'x64',version:'8.2.6',os:{os:'linux',dist:'ubuntu',release:'22.04'},checkMD5:true});
  const archive=await downloader.startDownload();
  expect(fs.readFileSync(archive,'utf8')).toBe('archive-bytes');
  expect(fs.existsSync(archive+'.md5')).toBe(false);
 } finally {
  if(before===undefined)delete process.env.MONGOMS_DOWNLOAD_URL;else process.env.MONGOMS_DOWNLOAD_URL=before;
  fs.rmSync(dir,{recursive:true,force:true});
 }
},15000);
