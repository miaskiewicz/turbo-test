# Legacy native addon bridge: project checklist

Tracking: [#391](https://github.com/miaskiewicz/turbo-test/issues/391). This is a plan,
not a claim that legacy addons are supported. The initial target is synchronous libxmljs2
XML parsing and XSD validation, plus common addons that fit the same supported surface.
Add capabilities only when a real consumer and a test justify them.

## Boundary and decisions

- Keep the existing in-process Node-API host. Do not export guessed V8 or Node C++ symbols
  or pass V8 handles between runtimes. A Node child process loads the legacy addon with its
  own compatible Node/V8 ABI; an addon still needs a binary built for that Node version.
- Prefer an explicit opt-in while developing. A fallback must never turn a broken Node-API
  addon, a missing library, or arbitrary native load error into a silent different execution
  path. Specify how a legacy addon is selected before enabling any automatic fallback.
- Preserve the existing addon error until an end-to-end path is proven. A child process is
  crash isolation, not a security sandbox: it runs addon code with the user's permissions.
- Run the actual package and its JavaScript wrappers, not an XML mock. Investigate both
  package-level and `.node`-level interception against libxmljs2 before committing to either;
  package-level execution changes where wrapper JavaScript runs, whereas `.node`-level
  interception must preserve constructors, prototypes, and callback behavior.
- Define the supported value and invocation subset in tests and documentation. Unsupported
  cross-process values and operations must produce actionable errors, never fake results.

## Milestones

- [x] **1. Worker protocol foundation.** Implement and test a small Node-side request loop
  independently of turbo-test integration. Define framing, request IDs, serialization,
  error responses, and separation of protocol traffic from addon output. Exercise malformed
  requests, thrown errors, multiple requests and clean shutdown. The worker must not imply
  that any addon can already be loaded through turbo-test.
  - Acceptance: deterministic offline tests pass; failure cases cannot corrupt subsequent
    messages; protocol and unsupported inputs are explicit; no public behavior changes.
  - Prototype: `src/legacy_addon_worker.cjs` uses newline-delimited JSON over separate file
    descriptors, bounded frames and references, and explicit reference release. Run
    `node --test tests/legacy_addon_worker.test.cjs`. It is not yet embedded or integrated.
- [x] **2. Transport and lifecycle.** Integrate an opt-in per-isolate worker with the native
  runner, packaging its source with the standalone binary. Bound messages and waits, detect
  EOF, child crash and startup failure, and reap children on normal completion, errors and
  isolate teardown. Keep protocol traffic separate from guest/addon output.
  - Acceptance: tests use a local Node executable and a deterministic fixture; verify startup,
    request/response, timeouts, missing Node, crash, malformed responses, cleanup, and two
    concurrent isolates. No leaked processes or cross-test state; default behavior unchanged.
  - The Unix-only experimental transport is enabled with `TURBO_LEGACY_ADDON_BRIDGE=1`.
    It embeds the worker in the binary, uses the discovered Node executable, and exposes an
    internal JSON request hook. Each isolate owns its worker and a 10-second request
    deadline; child output goes to stderr. Run `cargo test --lib legacy_addon_transport::tests`
    and `cargo test --test legacy_addon_bridge` for transport and runner tests.
- [x] **3. Synchronous object bridge.** Support a deliberately small set of primitives,
  arrays, plain objects, binary data, remote object references, properties, method calls,
  constructors and errors, as demanded by the real consumer. Define identity, ownership,
  release and limits. Reject unsupported callbacks, cycles, promises or reentrancy explicitly
  until independently designed and tested; do not silently serialize away information.
  - Acceptance: Node-oracled fixture tests verify result values, `this`, identity, exception
    details, constructors, binary bytes, reference release, and unsupported cases. Check
    multiple workers and failure during a call. Test real-world object/prototype behavior
    before declaring the subset usable.
  - The flag exposes the internal `__ttLegacyAddonBridge` with `load(absolutePath)`,
    `snapshot(remoteValue)` and `release(remoteValue)`. References retain identity while live;
    release is explicit and the worker has a 4096-reference limit. Worker termination invalidates
    all references. Constructors, property reads/writes/deletes, calls and remote `instanceof`
    are supported. Structured arguments are copied; binary arguments become Node Buffers.
  - Passing callbacks into the Node process, promises, symbol keys in copied objects, local
    receivers, cyclic or shared structured arguments,
    accessor/custom descriptors, property enumeration and prototype inspection/mutation are
    unsupported. Remote arrays support iteration and selected local array methods such as `map`
    and `flatMap` with callbacks executed locally; `snapshot` copies supported data. Snapshot rejects unsupported graphs instead
    of discarding information. CommonJS package loading is explicitly opt-in (see milestone 4).
    `cargo test --test legacy_addon_objects` compares backend and DOM behavior with Node.
- [ ] **4. Real libxmljs2 vertical slice.** Select and load the actual installed addon/package
  without mocking it, including its wrapper and dependencies. Support the operations used by
  the #391 consumer: XML parsing, XPath access, valid and invalid XSD validation, and error
  handling. Verify the exact Node binary/addon ABI pairing and reproduce failures cleanly when
  they do not match. Expand the bridge only for demonstrated needs.
  - Acceptance: identical offline XML/XSD fixtures and assertions pass under Node and turbo-test;
    malformed XML, invalid schemas and validation failures are real failures, not fabricated
    results. Run the unchanged certifier suite from #391 when its checkout is available and
    report its exact revision and results. Other addons remain unsupported unless tested.
  - Progress: Unix opt-in selects exact CommonJS package names via `TURBO_LEGACY_ADDON_BRIDGE=1`
    and `TURBO_LEGACY_ADDON_PACKAGES=libxmljs2` (comma-separated). Mock selection takes priority;
    selected package failures do not fall back. The actual libxmljs2 0.37.0 parsed XML and
    performed valid/invalid XSD checks through `createRequire` in a local smoke test. An isolated
    copy of flux-apis revision `df32d3a7934a89befcb8372e4545d39de7b145b3`, using the local
    private dependency set, passed its unchanged certifier suite 19/19 under both Node/Jest and
    turbo-test; bridge-off turbo-test passed 6 and failed 13 at the addon boundary. This is not
    the frozen issue revision, and ABI mismatch and package-level release checks remain open.
- [ ] **5. Product hardening and release readiness.** Document configuration, supported
  versions and operations, behavior in backend/frontend and Vitest/Jest modes, lifecycle,
  performance, failure messages, and limitations. Decide whether opt-in is sufficient for
  the release. Add deterministic regression fixtures and packaging/CI coverage on supported
  platforms; run the Rust, JS, formatting, complexity, single-V8 and coverage gates.
  - Acceptance: clean packaged install finds the worker and a compatible Node, tests cover
    absent/incompatible Node and addon, worker crashes and repeated/parallel suites, and
    the documented consumer passes without local-only files. Measure overhead and record the
    result; avoid performance or general native-addon compatibility claims beyond evidence.

## Out of scope for the first delivery

General NAN/V8 C++ ABI compatibility, arbitrary addons, transparent support for all callbacks,
native object graphs, async event emitters or browser-only APIs, and security isolation. Any
later expansion needs its own Node-oracled behavior tests and clear lifetime/reentrancy rules.
