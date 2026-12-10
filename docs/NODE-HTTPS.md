# Node HTTPS clients

Since v0.8.9, native `node:https.request` and `get` are available for tests using the
**Node environment**. The DOM environment rejects these operations. Plain HTTP and
global `fetch` retain their existing scope; this does not add HTTPS to `fetch`.

```js
import https from 'node:https';
import { readFileSync } from 'node:fs';

const body = await new Promise((resolve, reject) => {
  const request = https.get('https://localhost:8443/data', {
    ca: readFileSync('./test-ca.pem'),
  }, response => {
    const chunks = [];
    response.on('data', chunk => chunks.push(chunk));
    response.on('end', () => resolve(Buffer.concat(chunks)));
    response.on('error', reject);
  });
  request.on('error', reject);
  request.setTimeout(5000, () => request.destroy(new Error('Download timed out')));
});
```

TLS uses Rustls with public roots, hostname verification, SNI and HTTP/1.1 ALPN.
An explicit `ca` replaces default roots; `NODE_EXTRA_CA_CERTS` augments default
roots. Agent options and request overrides are supported. Verification stays on by
default; explicit per-request opt-out is isolated to that request. Prefer a trusted
local test CA. DNS/connection/handshake work does not run on the guest JS thread.

Responses use the existing readable-stream APIs. Requests support headers, bodies,
Basic URL credentials, timeout notification and explicit destruction. HTTPS itself
does not follow redirects; a compatible client such as `follow-redirects` may do so.
Read work is bounded per native poll; this is not full OS-level stream backpressure.
The Unix file-stream backend supports piping downloads to real files in bounded
chunks and closes descriptors before pipeline completion. Custom filesystem
callbacks, abort-signal options and other unlisted file-stream options are not added.

HTTPS servers, arbitrary `tls.connect`, client certificates, custom connection or
hostname-verification callbacks, proxy tunnels, configurable cipher/version policy
and connection pooling are not added. Unsupported configured TLS options fail with
an explicit error. No TLS handshake or certificate store is created for ordinary
non-HTTPS tests. DOM tests cannot opt into this client by changing guest globals.
