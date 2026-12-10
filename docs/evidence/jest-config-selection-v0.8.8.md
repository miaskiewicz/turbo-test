# Explicit Jest configuration and global setup selection

Base: `7767735` on `release/0.8.8`.

This is a historical development record for that branch. Later entries retain their
original source, inputs and limitations; present-tense milestones below are not current
0.8.10 publication or compatibility claims. See [0.8.10 release notes](../RELEASE-NOTES-v0.8.10.md).

## Reproduction

The local RC ran `flux-apis` commit `3c061ad684b4485a5cc0d173bbb662161264f72f`
with `--config test/jest-e2e.js test/countries.e2e.spec.ts --jobs 1`. All five tests
failed because `.postgres-uri` was absent: the runner read the root unit Jest
configuration and skipped the explicitly selected e2e global setup. Isolated
regressions also proved missing callback test-path methods before the fix.

## Fix and scope

One explicit configuration now governs framework choice, environment, both setup
phases, global hooks, runtime flags, injected globals and resolver settings.
Internal selection is read from the fresh launcher plan, not inherited internal
environment variables. Global callbacks receive rootDir, maxWorkers, onlyChanged,
findRelatedTests and Jest-style testPathPatterns methods. No complete normalized
Jest configuration or execution of dynamic config expressions is claimed.

## Validation

- Rust library: 810 passed. Existing socket tests initially failed in the sandbox;
  the complete normal-local-network rerun passed unchanged.
- Jest global setup integration: 17 passed, including explicit Vitest and Jest DOM
  controls, selected aliases/setup/runtime flags and nested injectGlobals.
- Resolver integration: 5 passed.
- Npm launcher/runtime checks: 147 passed; addon worker checks: 51 passed,
  2 existing platform skips. The first npm attempt had no local binary installed;
  the complete rerun used the rebuilt binary.
- Callback JS unit controls: 3 passed, including Windows path vectors.
- Private differential oracle: 40 POSIX pattern cases matched installed Jest 30
  @jest/pattern, including invalid regex behavior.
- Strict release all-target Clippy, fmt, diff checks, Rust CC <= 7 and pinned
  oxlint 1.87.0 JS CC <= 7 passed. A private CC=11 negative control was rejected.

Rebuilt binary SHA256:
`aa0687d3a1b746fe6ce5dc65685e6a9482da9760f34c2becc5f1cf7d4ab495e8`.

The export-condition regression uses TypeScript, matching the existing resolver
contract. A separate .js Node-profile import-condition mismatch reproduced on the
old RC too; this change does not claim to resolve that pre-existing loader case.

Actual consumer e2e acceptance is separate and follows the release push, as
requested. Unit and representative integration success is not a full e2e pass.

## Follow-up: global-hook dynamic imports

The pushed config fix reached the selected real e2e setup. Direct dependency load
failed on missing `crypto.getCiphers`; selecting SSH through the existing opt-in
bridge then reached missing `node:stream/consumers`. Bridging the fixture libraries
started a fresh Mongo process, then setup rejected dynamic import with V8's
`Not supported`. No consumer tests ran in these attempts, so none is a speed result.
All fresh Mongo children exited and no new Docker containers remained.

A small independent globalSetup importing a TLA .mjs helper reproduced the rejection
on `de3e2fa`, while real Node passed the same hook. The global-hook isolate lacked
the import and import-meta callbacks already installed on normal test isolates.
The follow-up wires those existing callbacks; it does not add a separate loader.

The full hook/config target now passes 19 tests. New controls cover setup and teardown,
relative/file-URL namespace identity, a single evaluation across both hooks, TLA,
import.meta.url, and missing-module rejection before/after the test body. Strict
all-target release Clippy, fmt, diff checks and Rust CC <= 7 pass. The earlier
810 library, 5 resolver and 198 npm passes belong to the config-fix acceptance;
the follow-up changes only global-hook isolate initialization.

Follow-up binary SHA256:
`d1196f35dcb8ba5ef8fc1948c4e7984021688ebe9def0f6e623aec0bc0b64963`.

## Follow-up: callable stream constructors

With the import callbacks fixed, real Mongo seeding progressed through driver
connections and index creation, then Mongoose QueryCursor failed at
`Readable.call(this, options)`: Readable, Writable and Duplex were ES classes.
Stream and Transform already supported legacy calls. No country test had run yet.

Five added constructor controls pass on real Node 26.11.0. Against `8778d37`, the
shared fixture reports 6 passed / 5 failed with class-call errors. The fix retains
the existing method prototypes and their super home objects, and makes the three
public constructors callable without copying state onto a different receiver.
A review control proved Node returns a new Writable for a Duplex-prototype receiver;
the candidate was corrected to leave that receiver untouched. An in-flight compile
of the earlier draft was discarded; no test was interrupted or accepted from it.

Final native acceptance: 11 constructor cases in each of Jest Node, Vitest Node
and Vitest DOM (33 total), 19 stream lifecycle cases, 11 HTTP cases (including real
Node wire peers) and 16 TCP cases: 79 total, all passed. All four Rust integration
targets passed (6 wrapper tests). Real Node constructor oracle: 11/11. Npm launcher
checks: 147/147; addon checks: 51 passed / 2 existing platform skips. Strict
all-target release Clippy, fmt, diff checks, Rust CC <= 7 and pinned JS CC <= 7 pass.

Final stream-fix binary SHA256:
`abaa779a3183b390982ad4154d01cd38571f5014c8920aa6a5e213097cd50034`.

Consumer fixture retries use the existing opt-in Node bridge for libxmljs2, ssh2,
testcontainers, @testcontainers/postgresql and mongodb-memory-server. This is not a
claim that native crypto enumeration, stream/consumers or arbitrary Docker-client
Node APIs are complete. No failed setup is reported as an e2e speed measurement.

## Follow-up: native PBKDF2 (#471)

The native PostgreSQL driver next failed SCRAM authentication at WebCrypto PBKDF2
import. Bridging `pg` was actually tried: authentication passed but migrations exhausted
the intentional 4,096 live-reference cap. No cap or database authentication was weakened.

Native SHA-256 derivation now reuses the SHA-1/HMAC engine with digest-specific block
sizes. Raw WebCrypto PBKDF2 import and deriveBits share the bounded backend in Node and
DOM contexts. Node sync/callback PBKDF2 accepts SHA256 as well as SHA1. Nonempty output
remains at most 1 MiB and 1,000,000 digest block-rounds. Long passwords are normalized
once. No dependency or V8/DOM pin changed; deriveKey/other hashes remain unsupported.

TDD: real Node passed 12 public cases; the pre-fix RC failed all 13 native cases.
The Rust implementation passed 812 full library tests, including independent known
vectors, long/empty passwords, multi-block output and digest-specific work bounds.
All 52 PBKDF2 cases (Jest/Vitest, Node/DOM), existing hash/callback target and eight
HMAC/AES cases passed. Review then reproduced boxed-BigInt coercion on the first
candidate (Node passes two rejection controls, candidate failed); unary numeric
conversion fixed it. The final rebuilt binary passed the current 52-case fixture,
including those controls, in fresh projects. Final npm:147/147 launcher checks and
51 addon checks passed, with two existing platform skips. Strict Clippy/fmt/CC7 and
local documentation links passed. The Rust implementation was unchanged by the final
JavaScript-only coercion correction.

Final binary SHA256:
`d19ad02744ac5686d9d1df75aeeddaeaad82c36195d1feb077cb373a6c14dd92`.
The real native-PG consumer retry follows the release push; no e2e speed claim is
inferred from these primitive/representative passes.

## Consumer retry and Jest discovery follow-up

After loading the consumer's `.env` with user approval, the unchanged countries e2e
file passed 5/5 with native PostgreSQL authentication and migrations. MongoDB,
PostgreSQL and Redis fixtures were created and torn down by the original hooks.
Storage was forced to an isolated local MinIO container. No credentials were copied
into the checkout or this receipt. Only the documented fixture packages used the
opt-in bridge; `pg` stayed native.

The first broad preflight was invalid as a full-e2e result: forced Jest configs went
through Vitest discovery, ignoring Jest `testRegex`. It collected unit tests too.
That run is excluded from e2e acceptance and all speed comparisons.

The new forced-Jest discovery regression failed on the old implementation. The fix
reads literal `testRegex` strings/arrays, `testMatch`, `roots`, `rootDir` and
`testPathIgnorePatterns` from the selected config. JS string escapes are decoded by
the parser; regexes match full paths. Invalid/nonliteral patterns fail before setup.
Quoted JSON keys, normalized relative roots, empty roots, duplicate roots and
implicit Vitest precedence have controls. The final library gate passed 819/819;
launcher/addon npm gates passed 147 and 51 respectively (two existing platform skips).

Actual Jest lists 478 e2e files in the frozen consumer archive. A simple suffix glob
lists only 476: Jest's regex also matches two `e2e-spec.ts` names. The retry must
compare the complete native manifest against Jest rather than use that suffix glob.

The rebuilt native launcher matched all 478 canonical Jest paths exactly. Four
independent real-Jest edge inventories also matched (regex/ignore, nested roots,
custom JSON and empty roots). The local probe used the runner's argument parser
so forwarded timeout options were not counted as file paths. Strict all-target
Clippy passed after removing a needless Rust borrow; configured CC7, formatting
and changed-document local links passed. The full e2e retry follows this push.

## Full e2e retry: crypto entropy and Request body gaps

The `81cad11` runner selected the exact 478-file Jest inventory. Its bail preflight
reported 23 passing and four failing files, with 326 passing / 71 failing tests
before stopping; unrun files are not counted as passed. This was loaded correctness,
not a benchmark.

The same four failing files were run unchanged under real Jest with the same private
services and environment. Initially 222/223 tests passed: the one remaining failure
was a production `.env` HMAC key selector overriding the test's own `??=` fallback.
The private harness now excludes only those test-owned HMAC selector/secret defaults,
in addition to its existing database/storage isolation. With unchanged tests, real
Jest passed all four files / 223 tests. No application assertion or mock was weakened.

Three native failures were independently reproduced against real Node:

- MD5 hash, HMAC-MD5 and PBKDF2-MD5 vectors: Node 3/3 passed, old native 0/3.
  The native RustCrypto digest now shares the existing HMAC/KDF machinery and
  digest-specific work bounds. WebCrypto's MD5 rejection is unchanged.
- `randomUUID()` repeated at draw 1,349 in a 16,384-ID batch. Node passed. The
  deterministic PRNG is replaced with the existing OS-entropy backend for UUIDs.
- `new Request(newUrl, oldRequest)` dropped a POST body in the ledger SDK's
  beforeRequest URL rewrite; explicitly undefined fetch init fields also erased
  inherited bodies. Node passed both direct controls, old native failed both.
  Request copying now preserves supported method/header/body/signal fields.

The expanded crypto target passed 68 cases over Jest/Vitest and Node/DOM, plus the
existing 52-case PBKDF2 target; the prepared-graph library gate passed 820 tests.
These are kept separate from the final registry-graph validation in progress.

The candidate is now migrated to the six published DOM-family/V8/Tiny-Skia packages;
[the registry receipt](dom-registry-v0.8.8.json) records exact checksums. No temporary
manifest or active generated Cargo patches remain. Local native checks reuse the
verified SDK; clean package/platform validation is still required before release.

Final registry graph: 820 library tests, 68 crypto cases, 52 PBKDF2 cases and four
Request-body cases passed. npm launcher 147 and bridge 51 passed, with two existing
platform skips. Binary SHA256: `f08dca65f100ea81994b33f349a0ae3f27d6c724a19a8488ed331629c1a18219`. The four consumer
files and full e2e suite are retried after the validated release push; no speed
measurement is inferred from these local gates.

Strict all-target registry Clippy, formatting and configured complexity checks also
passed. Old benchmark results are not relabeled for this dependency migration.

## Storage download follow-up

On the registry build, the previous base-controller, bonuses and chat-feedback
files passed all 180 tests. CFDI's 43 cases shared one failing setup. A direct
MinIO put/stat/get probe passed on Node and failed natively at `getObject` because
the HTTP readable lacked async iteration; upload/stat succeeded.

Five shared Node controls cover values/queued reads, delayed chunks, early exit and
non-destructive iteration, source errors/premature close, and unstarted iterators.
All five passed on Node and failed on the pre-fix native runner. A separate direct
object-mode control proved that native `push(undefined)`/`unshift(undefined)`
dropped a valid value. A slow 160,123-byte binary HTTP request/response passed on
Node but caught premature `close` in the first native iterator draft. The source
correction defers complete-message close until readable end. All ten Rust functions
in the six selected stream/HTTP integration targets passed, including 20 new readable
cases across Jest/Vitest and Node/DOM plus two slow binary HTTP cases. Existing
lifecycle, constructor, wire, socket, timeout and framing controls also passed.
The real MinIO probe and unchanged storage/CFDI consumer retry remain pending.

The real MinIO put/stat/async-get probe now passed natively, matching Node. Strict
all-target Clippy and npm147+51 passed again (two existing platform skips). During
the retry, the shared original node_modules directory became empty; the private
consumer was restored with its unchanged lockfile via npm ci --ignore-scripts and
only its required libxmljs2 addon rebuilt with cached Node headers. The original
repository was untouched. Tests and app source were unchanged. Final stream-build
SHA256: `af466a613181e184cd5259043908a86db7a0d2bc295be05e1f9d70be6270e78b`. Consumer e2e retry follows the push.
