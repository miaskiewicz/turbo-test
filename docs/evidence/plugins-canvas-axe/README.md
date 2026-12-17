# Canvas / axe evidence

Base: turbo-test release integration `c301da0`; DOM package source
`d4d16b9f0` is recorded by the exact producer receipt:
`turbo-dom/.evidence/local-rc-0.8.11-d4d16b9f0-20261217T001636Z/CANDIDATE.json`.
The native baseline binary is the frozen study B binary SHA256
`62bfe4934685c458e0d1ebf152d328fd3c207770361b4a277a313a4cd7fc2bf1`.

## Actual checks completed

- Jest 30.5.2 / jsdom: jest-axe 10.0.0 (its real nested axe-core 4.10.2),
  `image-alt` / `button-name` good and bad markup pass the expected assertions.
- Jest 30.5.2 / jest-canvas-mock 2.5.2: rectangle/path events, spies, clear helpers
  and invalid negative arc oracle pass.
- Vitest 4.0.18 / vitest-canvas-mock 1.1.4 / vitest-axe 0.1.0: 2/2 real-package
  canvas and accessibility fixtures pass. Vitest 4 is used because this canvas
  release declares peer support for Vitest 3/4, not the repo's Vitest 5.
- Adapter with genuine project axe-core 4.10.3: good/bad markup, configuration,
  diagnostics, invalid rule rejection and body restoration pass. A matching
  jest-axe oracle confirmed that explicit `runOnly` rule selection takes priority
  over a rule's `enabled:false`; the adapter does not invent different results.
- Native frozen d4 + explicit source injection in setupFilesAfterEnv: 3/3 recorder
  and matcher smoke tests pass. 2/2 kept-context reuse tests pass. Explicit real
  jest-canvas-mock coexistence test passes (1/1). These exercise the JS in the
  real runner but are NOT proof of the newly compiled native hook integration.
- New JS complexity gate <=7 and rustfmt checks pass.

## Open verification

`tests/plugin_canvas_axe.rs` has seven native integration regressions for the new
hook/resolver wiring. They require the source-specific combined integration
build; no stale binary result is claimed for them here.

Native full axe auditing is blocked on missing producer `window.screen` in d4.
Raw fixture path on this host:
`/Users/grzegorz/.codex/worktrees/rc0811-opt-canvas-axe/turbo-test/.evidence/canvas-axe-oracle/`.
`baseline-turbo.json` records the real engine TypeError; `screen-turbo.json`
records the diagnostic-only property injection proof. `screen-descriptor.json`
records window===globalThis and no screen property. No product fallback ships.

Canvas baseline: native context and text metrics exist, recorded operations are
retained; no context helper methods or global CanvasRenderingContext2D constructor.
`getTransform` is absent and negative arc radius is accepted by this candidate.
A red 2x2 rectangle reads synthetic `[51,140,199,159]` in the ordinary SDK path;
that is not a real red-pixel rendering claim. See compatibility docs for limits.

All fixture sources and real dependency lock are retained under
`tests/data/plugin_canvas_axe_oracle`; run commands are in its README.

Real jest-canvas-mock transform oracle confirms zero-argument setTransform resets
identity, plain object form throws, DOMMatrix form and Path2D fill are supported.
Our native recorder rejects the unsupported object/Path2D/roundRect snapshot forms
before delegation instead of silently publishing stale metadata. A seventh native
regression verifies the rejection leaves native operations/history untouched.

## Strict JS unit branch gate

Seven meaningful Node 26 unit contracts pass. The central Istanbul preloader
measured 122/122 explicit branches, 172/172 statements, 50/50 functions and
120/120 lines across both new JS modules. No skipped or unmapped scope.
The adapter is evaluated byte-for-byte unchanged; placeholder values are VM
globals, so source offsets are not shifted during instrumentation.
See `unit-branch-coverage.json` for source hashes and raw evidence location.
This strict receipt supersedes the earlier secondary V8-only coverage metric.

Six deterministic Rust unit contracts cover parsing, engine resolution/cache
identity, non-Unicode paths, atomic publication failures and V8 setup failures.
Their actual native branch map remains a root integration check; no 100% Rust
coverage claim is made by this JS receipt. The disabled native matcher fixture
now asserts Chai's existing invalid-property error, verified on unchanged d4.

## D8 native real-engine rerun

The historical screen blocker is clear on exact producer `d8ded834b` and runner
`1aff4c6`. Four isolated targeted native runs pass: installed jest-axe, installed
vitest-axe, Jest fallback, Vitest fallback. Each checks genuine engine results,
positive/negative rules, configuration/error propagation and body restoration.
No screen injection or engine substitute. `d8-native-axe.json` records exact
source/binary hashes, raw reports and the genuine package versions.

An initial fallback-named fixture lived under a parent with real plugins, so its
results were excluded as fallback evidence. True fallback checks ran again in an
external project containing only genuine axe-core. The accidental broader red
run is also retained: it exposed an existing installed canvas mock/runner
DOMMatrix class-brand seam, independently reproduced on DOM 0.8.10. It is not
a new DOM producer defect and does not invalidate these isolated axe checks.

## Host matrix compatibility follow-up

The flagged native recorder now accepts captured host DOMMatrix/ReadOnly values
and forwards six scalar fields, while spy history keeps the original object.
Real jest-canvas-mock and vitest-canvas-mock classes get a prototype bridge before
their constructors bind their own spies. Public constructors and all spy APIs
remain unchanged. A rejected uncommitted spy-interception design could have
confused queued-once implementations; it was not shipped.

Actual D8-native new-source injection passed two Jest/native cases and one real
Vitest case covering private-class snapshot equivalence, constructor/spy identity,
once/custom override order, framework-specific reset/restore and native spyOn
restoration. `d8-native-matrix-bridge.json` records scope and raw evidence.
The newly compiled combined binary still needs the eighth native integration
regression; these injection results are not mislabeled as that build.

Strict Istanbul was rerun on all revised JS: 155/155 branches, 218/218 statements,
62/62 functions, 151/151 lines from ten passing unit contracts, no exclusions.
`unit-branch-coverage.json` now records the new source hashes and fresh run.
Actual fallback resolution checks also passed two assertions per framework: real
engine behavior and generated-adapter path, retained separately from earlier
ancestor-contaminated trials.
