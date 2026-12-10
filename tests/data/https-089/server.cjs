// Private keys are generated per oracle and never stored in the repository.
const https = require('node:https');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { spawnSync } = require('node:child_process');
const suppliedDirectory = process.env.TT_HTTPS_FIXTURE_DIR;
const directory = suppliedDirectory || fs.mkdtempSync(path.join(os.tmpdir(), 'tt-tls-oracle-'));
if (suppliedDirectory) fs.mkdirSync(directory, { mode: 0o700 });
fs.chmodSync(directory, 0o700);
process.on('exit', () => fs.rmSync(directory, { recursive: true, force: true }));
process.on('SIGTERM', () => process.exit(0));
process.on('SIGINT', () => process.exit(0));
const file = name => path.join(directory, name);
function openssl(args) {
 const result = spawnSync('openssl', args, { encoding: 'utf8' });
 if (result.status !== 0) throw new Error('TLS oracle certificate generation failed: ' + result.stderr);
}
openssl(['req', '-x509', '-newkey', 'ec', '-pkeyopt', 'ec_paramgen_curve:prime256v1', '-nodes', '-days', '2', '-subj', '/CN=turbo-test-local-oracle', '-addext', 'basicConstraints=critical,CA:TRUE', '-keyout', file('ca-key.pem'), '-out', file('ca.pem')]);
openssl(['req', '-new', '-newkey', 'ec', '-pkeyopt', 'ec_paramgen_curve:prime256v1', '-nodes', '-subj', '/CN=localhost', '-keyout', file('server-key.pem'), '-out', file('server.csr')]);
fs.writeFileSync(file('extensions'), 'basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=serverAuth\nsubjectAltName=DNS:localhost,IP:127.0.0.1\n');
openssl(['x509', '-req', '-in', file('server.csr'), '-CA', file('ca.pem'), '-CAkey', file('ca-key.pem'), '-CAcreateserial', '-days', '2', '-extfile', file('extensions'), '-out', file('server.pem')]);
const protocol = process.env.TT_HTTPS_FIXTURE_PROTOCOL || 'TLSv1.3';
const server = https.createServer({key: fs.readFileSync(file('server-key.pem')), cert: fs.readFileSync(file('server.pem')), minVersion:protocol, maxVersion:protocol}, (req,res)=>{
 const chunks=[];
 req.on('data',chunk=>chunks.push(chunk));
 req.on('end',()=>{
  if(req.url==='/redirect'){res.writeHead(302,{Location:'/stream'});res.end();return;}
  if(req.url==='/slow'){setTimeout(()=>res.end('late'),1000);return;}
  if(req.url==='/auth'){res.end(req.headers.authorization || 'none');return;}
  if(req.url==='/large'){res.end(Buffer.alloc(12*1024*1024,121));return;}
  if(req.url.startsWith('/mongo.tgz')) {
   const archive=Buffer.from('archive-bytes');
   const data=req.url.endsWith('.md5') ? Buffer.from(require('node:crypto').createHash('md5').update(archive).digest('hex')+'  mongo.tgz') : archive;
   res.writeHead(200,{'Content-Length':String(data.length)});res.write(data.subarray(0,3));setTimeout(()=>res.end(data.subarray(3)),5);return;
  }
  res.writeHead(201,{'X-Oracle':'tls','Content-Type':'application/octet-stream'});
  res.write('hello:');
  setTimeout(()=>res.end(Buffer.concat(chunks).length ? Buffer.concat(chunks) : 'secure'),5);
 });
});
server.on('tlsClientError',()=>{});
server.listen(0,'127.0.0.1',()=>process.stdout.write(String(server.address().port)+'\n'));
