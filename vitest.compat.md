# Vitest, Jest and Node compatibility — v0.8.10 release candidate

This index describes supported areas and explicit boundaries. It does not claim complete
Vitest, Jest, Node, Vite-plugin or browser compatibility. The candidate is not yet published.
Detailed older audit rows are preserved in [the historical tracker](docs/VITEST-COMPAT-history.md);
they are not current support claims.

## CLI and configuration

| Area | Current scope |
| --- | --- |
| Discovery and selection | Project include/exclude patterns, path/name filters, shards, `--changed [ref]` and Git-free `--since-last-run`. Missing inputs and incomplete watch graphs trigger conservative reruns. |
| Configuration | `--config` selects supported static Vitest/Vite or Jest settings, including environments, setup files, aliases and runtime flags. Jest and Vitest global hooks have separate paired controls; current Vitest fixes cover literal `globalSetup` paths and `provide`/`inject`. Arbitrary computed expressions are not evaluated. |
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

See [Node/Jest support and tested Jest contracts](docs/JEST-AND-NODE.md).
The [0.8.10 Jest/Node audit](docs/evidence/jest-node-parity-v0.8.10.json) adds 112
paired probes against Jest 30.5.2 on Node 26.11.0. Vitest 5.1.2 is a newer parity
reference, not proof of support for all Vitest 5 behavior. Older Vitest oracles remain
scoped to their recorded versions. These contracts do not establish full upstream parity.

The [Vitest 5.1.2 audit](docs/VITEST-5.1.2-PARITY-AUDIT.md) preserves the red baseline,
including false passes for unawaited assertions/late polling and missing mock, fixture
and config behavior. The release fixes have matching scoped API,
benchmark and runner controls in Node and jsdom. Two adversarial review/fix rounds
are complete; see [current fixes and validation](docs/VITEST-5.1.2-FIXES.md).
This is not a complete Vitest 5 compatibility claim.

Config/hook parity is framework-specific. Current Vitest controls cover setup errors,
nonfunction exports, returned cleanup, named setup/teardown, static `provide` and
`inject`, and setup-provided rich values. These use the separate Vitest path, not
an inference from passing Jest hooks. Arbitrary computed configuration remains outside
the static reader's scope.

## Node built-in modules

| Area | Current scope |
| --- | --- |
| Crypto | Native MD5/SHA-1/SHA-256 hashes/HMAC and bounded PBKDF2 variants; supported cipher/hash/curve discovery, keypair/EC/PKCS8 and WebCrypto forms. Enumeration lists supported operations; other algorithms and derivation forms retain documented limits. |
| Streams and Console | Real in-memory lifecycle, pipeline/finished, `stream/consumers`, stream-backed `Console`, and supported compression/socket streams. Stream constructors support legacy calls and modern subclasses. These are bounded Node surfaces. |
| Filesystem | Native sync, callback and promise forms, private temporary paths, supported descriptors/handles, copies, globbing and watching. Advanced options remain limited. |
| Networking | Bounded loopback TCP/HTTP, Node HTTPS clients, Unix-domain streams and HTTP `socketPath` on Unix. Standard HTTP/HTTPS Agent options, callable construction, default ports and socket cleanup are supported; per-Agent pools/queues and custom connection hooks remain unsupported. `fetch` retains separate limits. |
| Processes | Supported synchronous processes and owned Unix async spawn/exec forms with lifecycle/stdio limits. No complete process API claim. |
| Compression | Real native buffer/stream compression, including supported zlib and Brotli formats/options. |
| VM | Native V8 contexts, Script syntax checks and `compileFunction` with context extensions, parsing contexts, cached data and dynamic import callbacks/attributes. Contextual constructors transfer sandbox state. Advanced upstream options remain bounded. |
| Workers | Main-thread metadata and supported MessagePorts. `worker_threads.Worker` remains unsupported. |
| Other modules | Buffer, URL, path, util, assert, events, timers and other supported fields are documented in the Node guide. Importable module names do not imply all operations work. |

The earlier tracker incorrectly called all networking, processes and compression load-time
stubs and said VM contexts always throw. Those statements no longer describe this release.
The 0.8.10 candidate implements supported crypto enumeration and `stream/consumers`;
their focused tests do not establish full downstream package compatibility. Selected
packages can use the existing opt-in Node bridge;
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

The [preceding Jest/Node receipt](docs/evidence/jest-node-parity-v0.8.10.json) identifies
its source, dependency revision and probe inventory. Its changed-production branch coverage
is separate from later Vitest fixes and the pending full Linux release gate. That recorded
full suite had the upstream DOM UTF-16LE TextDecoder failure, also isolated by
`tests/data/compat-0810/dom-decoder.test.cjs`.

[Older measurement receipts](docs/RELEASE-NOTES-v0.8.8.md) retain their tested source and
qualifications. Historical passes do not prove every later pin or consumer suite.
