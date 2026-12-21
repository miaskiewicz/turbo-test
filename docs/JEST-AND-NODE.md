# Jest and Node compatibility

[Back to README](../README.md). This guide describes the current branch's bounded
Jest and native Node contracts. The v0.8.11 candidate adds only explicit opt-in
[plugin and transform modes](RELEASE-NOTES-v0.8.11.md); defaults remain unchanged.
The [changelog](../CHANGELOG.md) holds release history. Historical audit receipts
remain source-bound and do not establish final candidate acceptance.

## Jest compatibility (experimental)

The current compatibility surface covers mock state and factory identity, lazy virtual
module loading and isolation, native ESM mock registration, teardown order, fake jobs,
and asynchronous error reporting. Jest and Vitest keep their own contracts where they
differ. See [tested Jest contracts](#tested-jest-contracts) below for scope and regression
fixtures. These additions do not claim complete Jest compatibility.

turbo-test also runs **jest** suites — no rewrite to `vi`. A `jest` global maps onto the same
machinery as `vi` (`jest.fn`, `jest.mock`/`doMock`, `jest.spyOn`, `jest.mocked`,
`clearAllMocks`/`resetAllMocks`/`restoreAllMocks`, fake timers, `jest.requireActual` /
`jest.requireMock`, `jest.isolateModules` / `isolateModulesAsync`, `jest.replaceProperty`, …); the
type-only members (`jest.Mock`, `jest.Mocked`, `jest.SpyInstance`) are erased by the transform.
When there's **no vitest config**, the nearest **jest config** (`jest.config.{js,cjs,mjs,ts,json}`
or a `package.json` `"jest"` block) is read, `<rootDir>` resolved. An explicit
`--config path` selects that config for the whole run, including global hooks, setup
phases, aliases, runtime flags and dependency export conditions:

- `setupFiles` (run before the test framework is installed, as in jest) and `setupFilesAfterEnv`;
- `globalSetup` / `globalTeardown` (0.8.3+): run once before / after all files in one shared
  context and module cache, called with `(globalConfig, projectConfig)`. Hooks can
  use dynamic `import()`, including `.mjs` top-level await and `import.meta.url`; the `process.env`
  changes globalSetup makes reach every test file. Missing function exports, synchronous
  throws and rejected promises in setup or teardown fail the process.
  Callback metadata includes `rootDir`, `maxWorkers`, `onlyChanged`,
  `findRelatedTests`, and Jest-style `testPathPatterns` methods (`isSet`, `isValid`,
  `toExecutor`). This is not the full normalized Jest configuration object;
- `moduleNameMapper` (0.8.3+): regex keys in config order, `$n` captures, a list of targets or
  `require.resolve(...)`; it is read from the config text, so mappings built in code (a spread, a
  helper's result or computed entry) cause an incomplete-mapper warning on stderr by
  default. `TURBO_TS_JEST_COMPAT=1` enables the bounded real config/helper path;
  see [transform setup and limits](compat/TRANSFORM-PLUGINS.md). Nested config
  evaluation preserves invocation `process.cwd()` while imports/rootDir stay config-relative;
- Discovery uses the selected Jest config's `rootDir` and `roots` (default:
  the config directory / `rootDir`). Literal `testRegex` strings or arrays and
  `testPathIgnorePatterns` are supported in 0.8.8, with JS string escapes decoded.
  Regexes match full paths. `testRegex` and nonempty `testMatch` cannot be combined;
  invalid or nonliteral patterns fail before setup. A discovered Vitest config
  retains priority unless a Jest config is explicitly selected.
- `testMatch`, `injectGlobals: false`, `moduleDirectories`, `customExportConditions`,
  `testTimeout`, `clearMocks` / `resetMocks` / `restoreMocks` (0.8.3+);
- `fakeTimers` (0.8.0+): `enableGlobally: true` fakes the timers before each test file loads, and
  `now` / `doNotFake` / `timerLimit` / `advanceTimers` become the defaults of `jest.useFakeTimers()`
  (the call's own argument wins);
- `automock: true` (0.8.2+; also `jest.enableAutomock()`), with colocated `__mocks__/` manual mocks
  and chained `jest.onGenerateMock` callbacks.

Mocks from `jest.fn()` / `jest.spyOn()` have jest-mock's `whenCalledWith(...matchers)` (0.8.0+;
`vi.fn()` has none, as in vitest). Under a jest project, `mockReset` / `jest.resetAllMocks` /
`mockRestore` drop a mock's implementation so it returns `undefined` (jest 30 semantics, 0.8.0+);
`vi.fn()` / `vi.spyOn()` use the separate Vitest-profile reset contract: the original
implementation is retained and a spy keeps calling through. This does not establish
all constructor/prototype behavior of newer Vitest versions.
Assigning a namespace import's member (`import * as api from './api'; api.fetch = jest.fn()`) takes
effect for the namespace and its other importers, as under babel-jest / ts-jest (0.8.3+); vitest's
namespaces stay read-only. Test files get `process.env.JEST_WORKER_ID`. When a vitest config
applies, the jest config's `fakeTimers` is ignored. `test.each` / `describe.each` (and their
`.only` / `.skip` / `.concurrent` / `.failing` forms) follow jest-each 30 (0.8.5+): `%p`
pretty-format, `%s` / `%d` / `%i` / `%f` / `%o` / `%O` via `util.format`, `%j`, `%#`, `%$`, `%%`,
`$key.path` interpolation for object rows and tagged templates, a row passed as one argument
unless every row is an array, and jest-each's table errors. Vitest profiles use their own title rules; exact output
claims are scoped to each versioned oracle.

**Jest or vitest behaviour.** Where jest and vitest differ (`.each` titles, `toThrow(errorInstance)`,
`JEST_WORKER_ID`, namespace assignment, …) a file follows jest when the nearest config
walking up is a jest config, else vitest. Force one for the whole run:

| source | jest | vitest | detect (default) |
|---|---|---|---|
| CLI flag (wins) | `--compat jest` | `--compat vitest` | `--compat auto` |
| env var | `TURBO_TEST_COMPAT=jest` | `TURBO_TEST_COMPAT=vitest` | unset / `auto` |

Config discovery (`setupFiles`, `moduleNameMapper`, the test environment, …) is unchanged by it.

Both the injected globals **and** the explicit-import form work — a suite with `injectGlobals: false`
that does `import { describe, it, expect, jest } from '@jest/globals'` resolves that specifier from
turbo-test's own runtime (never the real `@jest/globals` package), the same builtin that backs
`import … from 'vitest'`.

**`emitDecoratorMetadata`.** esbuild can't emit decorator metadata, which NestJS / Mongoose /
Sequelize need at runtime (`@Injectable` constructor injection, `@Prop`/`@Column` reading
`design:type`). turbo-test handles it with **retry-on-load**: files transform on fast esbuild by
default, and only a decorator file that actually *throws* at load (a missing-metadata error) is
re-transformed through the project's own TypeScript (`ts.transpileModule` for these transpile-only metadata cases —
local type aliases like `type Percentage = number` resolve to `Number`, not `Object`), falling back
to oxc's metadata transform when the project ships no `typescript`. Ordinary files stay on the fast path; the metadata fallback runs only after a matching load failure. A plain `import { SomeInterface }` used as a decorated member's type
needs no `import type`: imports used only as types are read through a namespace import (TypeScript's
own fix for TS1272), so their `design:type` is `Object` and ES-module linking never looks for the
missing export. (The oxc fallback has no type information and still needs `import type` there.)

```bash
npx turbo-test            # discovers *.spec.* too; reads jest config when no vitest config exists
```

> **Status — experimental.** The jest shim, jest-config reading, decorator metadata and
> CommonJS-first resolution work. The native compatibility surface below is bounded;
> complete MongoDB driver execution and full ICU `Intl` time-zone support remain unavailable. CommonJS-first resolution is scoped to jest projects
> with a node test environment, so React/vitest suites are unaffected.


Node-mode support includes native MD5/SHA-1/SHA-256 hashing,
P-256 ECDSA and RSA PKCS#1 v1.5 SHA-256 signing with PKCS#8/SPKI PEM/DER KeyObjects,
and AES-256-GCM with 12-byte IVs, 12–16-byte authentication tags and AAD. Key generation, `randomUUID`
and `randomBytes` use OS entropy; unsupported algorithms report errors. Encrypted
PKCS#8 import supports PBES2/PBKDF2 and PKCS12 SHA-1/3DES, with wrong-password and
malformed-input rejection. Imports cap DER at 1 MiB, passphrases and salts at 1,024
bytes, and KDF iterations at 1,000,000. PKCS12 passwords require valid UTF-8 BMP text;
scrypt-based imports remain unsupported. Encrypted PKCS#8 export uses PBES2 with
PBKDF2-HMAC-SHA256 and AES-128/192/256-CBC or DES-EDE3-CBC, as Node/OpenSSL 3 do.
It also includes streaming zlib (Deflate/Inflate/Gzip/Gunzip/Unzip and raw variants) and
Brotli, native V8 serialization, transferable MessagePorts,
and AsyncLocalStorage across native await and scheduled resources.

Keyed hashes support real MD5/SHA-1/SHA-256 HMAC and native PBKDF2-MD5/SHA1/SHA256, including
binary views and independent known-answer controls. Node sync/callback PBKDF2 output
is bounded to 1–1,048,576 bytes and at most 1,000,000 digest block-rounds:
`iterations × ceil(keyLength / digestBytes)`, where digestBytes is 16 for MD5, 20 for SHA-1 and
32 for SHA-256. Over-budget requests fail before derivation. Long HMAC passwords are
normalized once per derivation. Other derivation hashes remain unsupported.

WebCrypto supports raw, non-extractable PBKDF2 keys with `deriveBits` for SHA-1 and
SHA-256 in Node and DOM profiles. This covers the node-postgres SCRAM call shape.
It checks key usages, input copies/views, iterations and byte-aligned bit lengths;
WebCrypto zero-bit derivations return an empty buffer without native work. Nonempty
outputs share the bounds above. `subtle.deriveKey`, wrap/unwrap and key export remain
unsupported; this is not complete WebCrypto compatibility.
Callback-form `crypto.generateKeyPair` and `crypto.pbkdf2` expose the same supported
algorithms and work limits. Successful callbacks run asynchronously through real jobs,
including under fake timers; `util.promisify(generateKeyPair)` returns both keys.
Computation still uses the synchronous native backend, rather than a Node worker pool.
WebCrypto `getRandomValues` accepts integer typed arrays, uses OS entropy, and
enforces its 65,536-byte quota. In DOM environments, WebCrypto also supports
`SubtleCrypto` operations including key import, signing, verification and AES-GCM.
`Response.text()` and `Request.text()` consume `ReadableStream` bodies.
Node Request copying preserves method, headers and body through `new Request(old)`
and `new Request(newUrl, old)`, including SDK URL-rewrite hooks. Explicitly undefined
fetch init fields retain inherited Request values. This does not claim complete
WHATWG Request body locking/transfer semantics.
Node readable streams, including HTTP IncomingMessage, support `for await...of` and
`.iterator({ destroyOnReturn: false })`. Default early exit destroys the stream;
errors and premature closes reject iteration. Object-mode `undefined` remains a
value. Complete HTTP messages close after readable `end`, so delayed consumers can
drain buffered bytes. Readable controls cover Jest/Vitest in Node and DOM profiles;
loopback HTTP controls run in the Node profile.

`Buffer.readUInt32BE` respects view and offset bounds.

`node:stream/web` (and `stream/web`) re-exports the web stream globals, which are the same
objects (Node 16.5, stable 21): `ReadableStream`, `WritableStream`, `TransformStream`, their
default readers, writers and controllers, `CountQueuingStrategy`, `ByteLengthQueuingStrategy`,
`TextEncoderStream`, `TextDecoderStream`, `CompressionStream` and `DecompressionStream`
(`gzip`, `deflate`, `deflate-raw`). A strategy's `size()` sets the desired size of readable and
writable streams. The compression streams wrap the streaming zlib classes; a DOM environment
activates the Node backend when one is first constructed. `DecompressionStream` rejects bytes
after the end of a `gzip` or `deflate` stream through the zlib `rejectGarbageAfterEnd` option of
`Inflate` and `Gunzip`, and reports a failed codec as Node 22 does. Not supported:
`ReadableStreamBYOBReader`, `ReadableStreamBYOBRequest` and `ReadableByteStreamController`,
because `ReadableStream` has no `type: 'bytes'` source or BYOB reader.

Zlib buffer helpers and streams exchange real compressed bytes with Node. Unsupported
dictionary/tuning options report explicit errors; see `src/node_zlib.js` for accepted
options and `tests/data/buffer-085/brotli-streams.cjs` for stream controls.

`crypto.X509Certificate` parses DER/PEM certificates and exposes raw bytes, serial,
validity, subject/issuer and real RSA/P-256 public keys. It does not verify certificate
signatures or trust chains; `verify()` reports `ERR_X509_UNSUPPORTED_OPERATION`.

CommonJS-first decorator metadata preserves partial exports in cyclic TypeScript
imports. `require('stream')` is a callable Stream constructor with matching named/default
identity and legacy inheritance support. These additions do not establish complete Jest or
Node compatibility, and are not proof for every project or later dependency pin.
`Readable`, `Writable`, `Duplex` and `Transform` also support legacy
`.call(this, options)` / `.apply(...)` subclasses and calls without `new`, while
keeping modern `class extends` and named/default constructor identity.

Filesystem helpers include real private temporary directories and file copies through
synchronous, callback and promise APIs. Exclusive copies preserve an existing target;
same-file copies do not truncate the source. Forced clone copies report `ENOSYS`.
Warnings deliver asynchronous `process` events and visible stderr output.
EventEmitter methods support constructor-free receivers and enumerable prototype
mixins used by Mongoose. This covers offline schema/document validation, not a
complete database execution environment.
`net.BlockList` supports IPv4/IPv6 address, range and subnet membership, including
IPv4-mapped addresses; this does not itself provide socket transport.

The host I/O surface supports synchronous `spawnSync`/`execFileSync`/`execSync` and
loopback HTTP/1.0–1.1 with content-length or chunked bodies. HTTP uses one request per
connection, shared message/socket identity, socket close events and native TCP_NODELAY.
HTTP socket state reflects the real connection. Node mode also has native HTTPS clients
with certificate verification and streamed responses. `tls.Server` supports type
discrimination; construction and `tls.createServer` throw `ERR_TLS_UNSUPPORTED_SERVER`.
Standard HTTP/HTTPS Agent instances support Node option defaults, callable/subclass
construction, basic destination keys and registered socket cleanup. Requests honor
Agent protocol/default ports. Per-Agent keepalive pools, scheduling queues and custom
`addRequest`/`createConnection` hooks remain unsupported. Callback `execFile` remains unsupported.

On Unix, shell `exec` supports callbacks and `util.promisify`, `spawn` uses real asynchronous
child pipes, and `fork` exchanges JSON messages
with an actual Node child over `NODE_CHANNEL_FD`. Standard pipe/ignore/inherit modes,
stdin writes, output backpressure, exit/close/error events, SIGINT/SIGTERM/SIGKILL and timeouts are
supported. Each context owns at most 32 children; input/IPC queues and JSON messages
are bounded to 1 MiB. Context reset terminates and reaps its owned process groups.
Unix `ref()` / `unref()` and detached `spawn` / `fork` are supported, including
cleanup rules for children that intentionally outlive the parent. Windows asynchronous
pipes/IPC, advanced serialization, handle transfer and AbortSignal remain unsupported. This remains a
bounded process surface, not a complete MongoDB driver execution environment.

Raw `net.Socket` / `net.Server` transport supports literal IPv4/IPv6 loopback addresses
and `localhost`, real ephemeral ports, binary Duplex reads/writes, half-close,
backpressure, connection errors, idle timeouts and referenced/unreferenced handles.
Raw TCP uses a separate native handle table from HTTP. Unix uses nonblocking connects
and kernel readiness polling; other targets use a bounded 250 ms connect fallback.
`setNoDelay` changes the native option; Unix `setKeepAlive` also changes native
keepalive options. Unix-domain stream sockets and HTTP `socketPath` clients are supported
on Unix; other targets report a capability error. Hostname resolution, imported file
descriptors and custom lookup/local-bind options report explicit capability errors.
A write is limited to 32 MiB and native reads are bounded per poll. These additions
provide local TCP transport, rather than full Node networking or MongoDB compatibility.

Fresh `vm` contexts support injected bindings, isolated globals, real values/errors
and timeouts. `compileFunction` supports context extensions, parsing contexts, cached
data, custom dynamic import callbacks and import attributes. Contextual calls and
constructors transfer sandbox state; options are read once in Node order. Caller-realm
Promise intrinsics work on genuine VM Promise values without sharing the sandbox global bindings. They currently require the framework-only snapshot: use
`TURBO_SNAPSHOT=0` in mixed DOM projects. Unsupported immutable-global shadows report
`ERR_VM_UNSUPPORTED_GLOBAL` rather than silently changing the sandbox semantics.
`vm.Script` checks syntax during construction without executing its body and preserves
the compile filename in syntax errors and contextual execution.

## HTTPS clients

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

## Tested Jest contracts

Jest support is experimental and targets concrete contracts, checked against Jest 30.5.2
on Node 26.11.0, plus framework-specific Vitest controls. The preceding 0.8.10
[audit receipt](evidence/jest-node-parity-v0.8.10.json) records 112 paired probes, four
adversarial review/fix rounds and the final changed-production branch gate. This is distinct
from full-release acceptance: the recorded broad run retains one upstream DOM TextDecoder
failure at its recorded producer revision. That branch result does not cover the later
Vitest changes; see [their separate fix and review receipts](../vitest.compat.md).
Linux whole-project release coverage remains a separate required gate. These results do not establish
complete compatibility with every transformer, runner extension or Jest version. Each area has a native regression suite:

| Area | Contract | Native regression |
| --- | --- | --- |
| Mock functions | State replacement, incomplete calls, receivers, names, scoped implementations and factory identity | `tests/jest_mock_review.rs`, `tests/jest_metadata_review.rs`, `tests/jest_factory_review.rs` |
| Virtual modules | Lazy factories, remocking, reset, isolation and per-file cleanup | `tests/jest_virtual_mock.rs`, `tests/jest_virtual_lifecycle.rs` |
| Native ESM | Separate `unstable_mockModule` registry, async factories, namespace keys, reset and isolation | `tests/jest_native_esm_mocks.rs` |
| Lifecycle | FIFO Jest teardown, continuation after errors, CommonJS setup and top-level-await ESM setup | `tests/jest_lifecycle_parity.rs` |
| Fake jobs | nextTick/microtask phases, timer limits and real I/O under fake user jobs | `tests/jest_fake_jobs_review.rs` |
| Async errors | Unhandled rejections and real callback errors fail runs; handled rejections remain clean | `tests/unhandled_rejections.rs` |
| Jest config and global hooks | Static mapper warnings; selected config, hook exports, synchronous/async errors and nonzero exits | `tests/jest_global_setup.rs`, `tests/compat_0810.rs` |
| Node environment | JSON values/own keys/reset/isolation; VM options, caches, constructors and import hooks; consumers, Console and Agent behavior | `tests/jest_node_audit.rs`, `tests/data/jest-node-audit/` |
| Types | Jest-specific scoped-implementation returns and assignable mock state | `types/typetests/jest-mock-return.test-d.ts` |

Jest teardown order, mock state, implementation-return values and rejection accounting
follow Jest contracts; Vitest retains its own teardown stack order, settlement tracking and
reporting. Native ESM imports use `jest.unstable_mockModule()` — ordinary CommonJS
`jest.mock()` registrations do not silently become native ESM mocks. An unhandled rejection
fails a Jest test attempt; under Vitest it can instead be a run-level error while individual
tests remain passed. Both paths return a failing process exit code.

Timer phase oracles use Jest 30.5.2 with Sinon 15.4.0 from the target consumer dependency
graph; a separately installed Sinon 15.5.0 has different async timer phase behavior and is
not used to broaden expected results. These are targeted contracts, not a claim of universal
Jest parity.

Vitest has a separate [current guide and validation ledger](../vitest.compat.md).
Passing Jest hooks does not prove Vitest config or fixture behavior.

## Compatibility notes

`node:worker_threads` exposes supported main-thread metadata and Node MessagePorts.
Its `Worker` constructor remains unsupported. Node ports stay separate from the
browser `MessageChannel`/`MessagePort` installed by turbo-dom.


The public filesystem surface remains a subset: `fs.readlinkSync` is not currently
exposed. A native readlink helper used internally by copies does not establish support
for every corresponding public Node API.

- Native HTML `document.write` streams support created documents and iframe documents.
  They reject scripts in browsing-context streams and reject template/custom-element markup.
  Fragment-stream APIs have separate template and sanitization behavior; see [upstream's document-stream boundaries](https://github.com/miaskiewicz/turbo-dom/blob/811f2d01d0ccbc0ff5c7ef2119f4df9ae5b99f6f/docs/DOCUMENT-STREAMS.md).

- The experimental legacy native-addon bridge runs selected NAN addons in a separate Node
  process for compatibility. It is off by default and is not needed for most backend tests
  or for Node-API addons. Calls across the process boundary add overhead and may slow suites
  that use the bridge heavily. Enable it for selected package names, for example
  `TURBO_LEGACY_ADDON_BRIDGE=1 TURBO_LEGACY_ADDON_PACKAGES=libxmljs2`. The selected package and
  its dependencies run in Node; compatible Node and addon binaries must be installed. This is
  experimental and does not support every JavaScript object or addon API. A root selector also
  selects its exported subpaths; CommonJS `require` and static/dynamic ESM imports retain their
  respective package export conditions, and ESM named exports receive live updates. Mocks take
  priority, private package exports stay private, and selected load errors never silently fall
  back. Unix uses dedicated descriptors; Windows uses an authenticated loopback channel.
  Native Windows acceptance passed a one-V8 release build, the genuine NAN oracle
  (7/7) and actual bridge tests (4/4); see the revision-specific acceptance receipt. The implemented callback surface includes synchronous returns and
  thrown values, later Node callbacks, Promise results and bounded calls back into Node from
  a callback. Child timers remain real under fake timers. Cancellation stops observation of
  one Promise; the native operation can continue. Worker failure invalidates its references,
  while `--no-isolate` intentionally retains the worker and resumes pending delivery between
  files. See
  [async and lifetime rules](LEGACY-ADDON-BRIDGE.md#callbacks-promises-and-lifetime),
  [object compatibility](LEGACY-ADDON-BRIDGE.md#objects-and-references), and
  [the bridge guide](LEGACY-ADDON-BRIDGE.md).

- `fetch` supports `data:` URLs and the native loopback HTTP transport; HTTPS and non-loopback
  network requests remain unsupported. `fs.watch` drains OS notifications without waiting on the test thread; `persistent: false`
  and `unref()` currently report an unsupported-capability error. `fs.cpSync` supports recursive
  copies and symlinks, creates missing destination parents, and rejects directory copies into
  a source alias before writing. It does not yet support `preserveTimestamps`. Its filter is synchronous;
  returning a Promise is rejected. Glob exclusions prune matching directories as well as files. `fs.globSync` supports
  common glob patterns and character classes but reports extglobs as unsupported. Hidden
  subtrees are pruned unless explicitly matched by a dot pattern; watcher options are
  validated before opening and abort listeners are detached on close.

- Some Vitest/Node-dependent features are approximated. The separate lenient e2e-helper
  path can stub unsupported heavy dependencies such as `@playwright/test`; this does not
  provide Playwright/browser execution or prove that the helper's operations ran.
  `TURBO_NO_STUB_FAIL=1` disables failed-load stubbing.
- `Date.now()` reflects a real base + the virtual event-loop clock, so `setTimeout`-driven elapsed
  assertions pass deterministically.
- Node built-in modules (`node:buffer`, `fs/promises`, `assert/strict`, `timers/promises`,
  `querystring`, `string_decoder`, `vm`, `worker_threads`, …) are runtime shims; what each one
  provides is described in the native Node sections above; importable module names
  do not imply every upstream method is implemented.
- The legacy `node:url.parse` shim supports common hierarchical connection URLs and relative
  paths; it does not cover every historical opaque-scheme or malformed-input case.
- Under a DOM environment the window is a 1024 x 768 viewport at `devicePixelRatio` 1, the size
  vitest's jsdom and happy-dom report; assigning `window.innerWidth` (a simulated resize) replaces
  it, as in Chrome.
- pnpm's isolated layout resolves as Node does: a package's bare imports from its real path in
  `node_modules/.pnpm/<name>@<version>/node_modules/<name>`. On Windows, canonical paths are
  spelled as Node spells them (`C:\...`, `\\server\share\...`), never with the `\\?\` prefix.
  `TURBO_PNPM_ANCESTOR=1` additionally permits an unresolved bare import to use the
  nearest ancestor's explicit `node_modules/.pnpm/node_modules` hoist link. It is off
  by default, never scans arbitrary version directories, and does not override a
  normal installed package or bypass its exports. Install real `tslib` and
  `hey-listen` dependencies when needed; turbo-test provides no shadow substitutes.
