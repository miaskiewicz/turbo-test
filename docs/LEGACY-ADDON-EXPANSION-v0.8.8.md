# v0.8.8 legacy-addon expansion acceptance plan

This checklist tracks work on #468, #469, #470 and the representative #466 harness.
It is not a completion claim. The bridge remains explicitly opt-in; ordinary Node-API
addons keep their in-process host. No guessed Node/V8 C++ symbols or cross-runtime V8
handles are introduced.

## Shared protocol milestone

- [x] Agree bounded request/result, callback and Promise-settlement frames across lanes.
- [x] Keep guest invocation outside native transport borrows so nested calls cannot panic.
- [x] Embed every worker/codec dependency in the standalone executable.
- [x] Preserve synchronous calls, package-load errors, mock precedence and explicit opt-in.

## #468 — asynchronous and reentrant calls

- [x] Node-oracled success/failure for callbacks and Promises, callback arguments/throws,
  repeated callbacks, nested calls, cancellation, worker death and two-isolate isolation.
- [x] Bound frames, references, callback IDs, waits and nesting; clean all resources at teardown.
- [x] Validate an actual native addon using the newly supported asynchronous surface.

## #469 — objects and references

- [x] Preserve shared/cyclic copied graphs and live remote reference identity.
- [x] Specify and test local-receiver identity and mutation, accessors/descriptors,
  enumeration, prototypes and supported symbols without violating Proxy invariants.
- [x] Distinguish copied data from references; reject remaining unsupported cases clearly.
- [x] Verify demonstrated real-addon behavior, release, invalidation and isolation.

## #470 — platforms and module selection

- [x] Portable dedicated IPC preserves protocol/output separation and bounded lifecycle.
- [x] Node-oracled CommonJS/ESM/subpath selection honors exports and mocks; no silent fallback.
- [x] Missing/incompatible Node and actual addon ABI mismatch produce clear diagnostics.
- [x] Run shared production transport/worker tests on actual Windows and Unix runners.
- [x] Validate the full release runner on Windows with a matching V8 SDK; a transport-only
  Windows result does not establish full-runner acceptance.

## #466 — compatibility harness and closure

- [x] Recheck the isolated reported APIs and subsequent TLA/large-HTTP/async-exec examples (12/12 both engines).
- [x] Run a representative React/Testing Library corpus against Vitest/jsdom and turbo-test (25/25 both):
  header classes/markup, text normalization, queries, clicks, rerenders and mixed Node/DOM VM.
- [x] No additional product difference reproduced in these controls; retain existing API regressions.
- [x] Per user direction, comment and close after verified representative checks, asking the
  reporter to retest v0.8.8 after publication and provide minimal remaining reproductions.
  The original unisolated rendering failures cannot be claimed reproduced.

## Integration gates

- [x] Integrate independent lanes and run packaged end-to-end tests, real addons and failures.
- [ ] Run relevant native/JS suites, formatting, complexity <=7, single-V8 and coverage checks
  without changing floors. Record platform and measured-coverage limitations explicitly.
- [x] Update README, changelog, release notes and the bridge guide to match verified behavior.
- [x] Commit/push to release/0.8.8 only; no PR, tag or publication unless separately requested.

#466 evidence is committed at `733b5c1`. The closure/retest note is
https://github.com/miaskiewicz/turbo-test/issues/466#issuecomment-7289756010 .
#468 and #469 are closed with executed acceptance and contract/reproduction links.
#470 is closed after actual native Windows one-V8 release build, NAN oracle 7/7
and consumer 4/4 passed at `91a2098`. The separate latest-source follow-up at `f518ac1` also passed its native build,
NAN oracle 7/7, actual addon consumer 4/4, async Node/DOM 8/8 each, reused files 2/2
and portable Windows controls 13/13 (run 46514076809).

Integrated source is pushed at `6b59312`, with workflow context fix `a1ff119`.
The full Rust library suite passes 744/744; launcher 101/101, portable transport 21/21,
async Node/DOM 8/8 each and reused-file 2/2 pass. Coverage is not claimed from these
focused runs; the unchanged coverage floor remains a separate gate.
