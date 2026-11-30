# Representative #466 rendering controls

This standalone, deterministic corpus covers the failure descriptions in
[turbo-test #466](https://github.com/miaskiewicz/turbo-test/issues/466). It is **not**
the reporter's original suite: that source and its expected/actual rendering
outputs were not supplied in the issue or its comment. Passing these controls
must not be described as reproducing every original rendering failure.

## Run

Build turbo-test from the release checkout first. Then, from this directory:

```sh
npm ci
npm run test:differential
npm run test:api-differential
```

To check a different local checkout or retain reports elsewhere:

```sh
node run-differential.mjs \
  --turbo-cli /absolute/path/to/turbo-test/cli.js \
  --report-dir /absolute/path/to/reports
```

Dependency installation is a setup step. The tests themselves use no live network,
external APIs, browser, images or screenshots. `npm ci` uses the committed fixture
lockfile; the fixture does not add React or testing-library dependencies to the
main turbo-test package. The driver invokes installed Vitest/jsdom and turbo-test
sequentially, rejects failed/skipped/empty runs, and compares exact per-file test
names and outcomes. Reports contain versions and the selected local native binary
hash when available. They are correctness results, not timing comparisons.

The local acceptance run reused the already-installed UI repository's dependency
folder through an uncommitted symlink; the standalone lockfile was then validated
by npm without that symlink present.

## Corpus

| Area | Tests |
|---|---:|
| Header class/attribute markup, escaping, conditional rerender, missing/empty classes, whitespace tokens and nested SVG | 6 |
| Adjacent/nested text, whitespace/NBSP, entities/Unicode, partial matching, within, hidden roles and label/ARIA queries | 8 |
| Real click state, Promise effects, effect cleanup, portals, unmount/remount | 5 |
| Additional DOM snapshot contexts | 5 |
| Node VM in the same project | 1 |
| **Total** | **25** |

Eight DOM files deliberately enable turbo-test's window snapshot path while the
Node-environment file checks clean Node globals and VM execution. Every test uses
normal public React/testing-library calls; no renderer internals are patched.

The nested-text control also preserves testing-library's intended distinction:
`getByText('Save now')` does not combine a nested span's text with its parent's own
text, while an explicit textContent matcher scoped to the header can do so. The
harness does not change expectations to hide that difference.

See `evidence/summary.json` for the recorded acceptance result and
`evidence/issue-api-summary.json` for additional direct controls of the isolated
API examples and the two exact large-response boundaries from the issue comment.
The 12 API controls in `api-controls/` supplement the permanent Rust
`tests/issue_466.rs` suite and include exact 8,388,608-byte and 12,000,000-byte
child response boundaries. The filesystem watch control schedules repeated delayed
writes, rather than relying on a write in the same tick as OS watcher registration.
The initial same-tick Node oracle probe was nondeterministic; it was not treated as
a turbo-test regression or used to change product behavior.
If the reporter still sees a failure after v0.8.8, a minimal reproduction remains
necessary to distinguish a new gap from these covered cases.
