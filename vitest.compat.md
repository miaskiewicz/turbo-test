# Vitest and Node compatibility — v0.8.8 release candidate

This index describes supported areas and explicit boundaries. It does not claim complete
Vitest, Jest, Node, Vite-plugin or browser compatibility. The candidate is not yet published.
Detailed older audit rows are preserved in [the historical tracker](docs/VITEST-COMPAT-history.md);
they are not current support claims.

## CLI and configuration

| Area | Current scope |
| --- | --- |
| Discovery and selection | Project include/exclude patterns, path/name filters, shards, `--changed [ref]` and Git-free `--since-last-run`. Missing inputs and incomplete watch graphs trigger conservative reruns. |
| Configuration | Supported static Vitest/Vite and Jest fields. `--config` selects environments, setup phases, global hooks, aliases and runtime flags together. Arbitrary computed config expressions are not evaluated. |
| Reporters | Native default/verbose/dot/JSON/JUnit/TAP and output-file forms; see [CLI details](docs/CLI.md). |
| Coverage | Native V8 line/function coverage and derived statement/branch reports, configured thresholds and supported report formats. This is separate from the Rust coverage gate. |
| Watch/browser modes | Leading watch/dev tokens are run aliases, not an interactive watch server. No Vitest browser UI or full browser-mode implementation. |

See [CLI and coverage](docs/CLI.md) and [configuration/aliases](docs/CONFIGURATION.md).
The npm CLI is a thin launcher; parsing and discovery live in `src/launcher.rs` and
`src/cli.rs`, while execution lives in `src/runner.rs` and `src/runtime.js`.

## Tests, mocks and frameworks

Tests, assertions, snapshots, fixtures, mocks and timers have tested supported forms.
Jest and Vitest retain their own reset, namespace, teardown, fake-job and error-reporting
contracts. CommonJS mocks and native ESM mocks use separate registries. Supported Jest
hooks share one module cache and can dynamically import ESM helpers with top-level await
and import metadata. Global callbacks receive the documented selection/worker metadata,
not every normalized upstream configuration field.

See [Jest contracts and regression fixtures](docs/JEST-PARITY-v0.8.8.md),
[Node/Jest support](docs/JEST-AND-NODE.md), and [release scope](docs/RELEASE-SCOPE-v0.8.8.md).
These tested contracts do not establish full upstream parity.

## Node built-in modules

| Area | Current scope |
| --- | --- |
| Crypto | Native SHA-1/SHA-256 hashes/HMAC and bounded PBKDF2-SHA1/SHA256. Sync/callback Node PBKDF2 and WebCrypto raw PBKDF2 import/deriveBits; keypair/EC/PKCS8 forms have their documented limits. Other WebCrypto derivation hashes and deriveKey remain unsupported. |
| Streams | Real in-memory lifecycle, pipeline/finished and supported compression/socket streams. Stream, Readable, Writable, Duplex and Transform support legacy callable constructors and modern subclasses. This is not every Node stream API. |
| Filesystem | Native sync, callback and promise forms, private temporary paths, supported descriptors/handles, copies, globbing and watching. Advanced options remain limited. |
| Networking | Bounded real loopback TCP/HTTP, fetch and large/binary bodies. General TLS/remote networking, Unix-domain socket clients and arbitrary custom HTTP agents are not established by this surface. |
| Processes | Supported synchronous processes and owned Unix async spawn/exec forms with lifecycle/stdio limits. No complete process API claim. |
| Compression | Real native buffer/stream compression, including supported zlib and Brotli formats/options. |
| VM | Native V8 contexts with separate globals and supported Script/compileFunction/Promise behavior. Advanced upstream VM options remain bounded. |
| Workers | Main-thread metadata and supported MessagePorts. `worker_threads.Worker` remains unsupported. |
| Other modules | Buffer, URL, path, util, assert, events, timers and other supported fields are documented in the Node guide. Importable module names do not imply all operations work. |

The earlier tracker incorrectly called all networking, processes and compression load-time
stubs and said VM contexts always throw. Those statements no longer describe this release.
Known e2e fixture gaps such as crypto cipher enumeration and `stream/consumers` are not
silently treated as implemented. Selected packages can use the existing opt-in Node bridge;
its bounded references and value/callback restrictions are not a general Node fallback.

See [the current Node guide and limits](docs/JEST-AND-NODE.md),
[Node-API addons](docs/node-api.md), and [legacy bridge limits](docs/LEGACY-ADDON-BRIDGE.md).

## DOM and painting

DOM environments use turbo-dom rather than a browser or upstream jsdom/happy-dom.
Native document-stream operations have explicit markup/script limits. Optional raster
capture paints restricted static light-DOM fixtures using explicit CSS and bundled fonts;
it is inactive unless enabled and is not a browser screenshot API.

See [DOM capture](docs/DOM-RASTER.md) and [compatibility notes](docs/JEST-AND-NODE.md#compatibility-notes).

## Validation

[Five-consumer acceptance](docs/FIVE-REPO-ACCEPTANCE-v0.8.8.md) and
[measurement receipts](docs/RELEASE-NOTES-v0.8.8.md) identify their tested source, inventory
and qualifications. Historical passes do not prove every later build, dependency pin or
new consumer suite. Release readiness still requires the [release checklist](docs/RELEASE-CHECKLIST-v0.8.8.md).
