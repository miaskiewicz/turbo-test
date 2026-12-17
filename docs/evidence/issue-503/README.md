# SVGR #503 work receipt

Base: `c301da0c6f65225f48316fa079ce83a317efa75f`, local branch
`codex/rc0811-opt-svgr`. No remote feature branch or PR.

Baseline recorded before the new native code was built, using the retained
unmodified DOM d4 runner (SHA256
`62bfe4934685c458e0d1ebf152d328fd3c207770361b4a277a313a4cd7fc2bf1`).
The real pinned packages were installed. One test passed: the old `?react` stub
renders props/ref, has no SVG children and still accepts a plain URL import.
See `baseline.json` and `baseline.stderr`.

Command from the worktree root (fresh cache, explicit Node environment):

```sh
TURBO_CHAI="$PWD/node_modules/chai/index.js" \
TURBO_ESBUILD="$PWD/node_modules/.bin/esbuild" \
TURBO_CACHE_DIR=/private/tmp/svgr-503-baseline-cache \
/path/to/B-turbo-test-0.8.11-d4d16b9f0-matched \
  --root tests/data/svgr_503 --environment node --compat vitest \
  --reporter json baseline.test.js
```

`npm test --prefix tests/data/svgr_503`: 12/12 real upstream/helper oracle cases passed.
Invalid supported-option values now reject explicitly. The real oracle confirms upstream coerces `ref:"yes"`, `expandProps:"garbage"` and `exportType:"wrong"`; this intentional stricter contract is documented.
See `oracle.txt`; exact versions and tarball integrity are in the fixture lock.
`npx --yes oxlint@1.87.0 -c .oxlintrc.complexity.json scripts/svgr-transform.cjs`
passes the complexity-seven rule. `cargo fmt --all -- --check` and
`git diff --check` pass.

New native source has not yet been built in this worktree. Root will run
`cargo test --locked --test svgr_503` in its combined source-specific build.
The baseline is not proof of the new Rust path.

Hard-review regression: valid SVG text/attributes containing `from 'react'`
previously hit a broad import regex. React binding now parses generated JSX and
edits only actual `ImportDeclaration` source ranges. Both helper and oracle use
that safe approach. Adversarial text/attribute cases pass without content edits.
The missing-dependency native fixture now uses ESM dynamic import and checks
both the transform error and the actual missing `@svgr/core` package diagnostic.

## Unit coverage follow-up (strict branch gate pending)

`node --experimental-test-coverage --test-coverage-include='**/scripts/svgr-transform.cjs' --test tests/data/svgr_503/oracle.test.mjs`
passes 16 tests and reports **100% V8 lines/ranges/functions**
for the handwritten helper. V8 range coverage is secondary evidence: it can omit
an unexecuted implicit false edge. This is **not proof of strict branch coverage**.
The central Istanbul branch-map gate remains pending. `coverage-node.txt` retains the actual Node 26 report.
These include actual standalone/embedded helper children and a project exposing
only the real Vite plugin, so its transitive compiler fallback is exercised.

`src/svgr_tests.rs` adds eight direct unit tests for compiler request bytes and
UTF-8 paths, real pipes, missing/broken pipe cleanup, missing Node, the compiler
JSON/exit protocol, error quoting, content cache identity/write failure and actual
compiler output. Pipe testing exposed an early-return child cleanup bug; all
request failures now kill and reap the owned child. Non-UTF-8 paths now fail
explicitly instead of reaching a serde serialization panic.

Rust unit execution and actual instrumented Rust branch coverage remain pending
root's combined source-specific build. No 100% Rust claim is made from the Node
report or from source inspection.

## Strict JavaScript branch result

The central Istanbul preloader/aggregate gate passed on the actual helper:
**34/34 branches, 49/49 lines, 60/60 statements, 16/16 functions**, with all
16 unit/oracle tests passing. No selected-line filter, baseline exclusion or
coverage suppression was used. `strict-js-branches.json` pins the exact helper
hash and retained raw profiles. This supersedes the pending strict-JS statement
above; the V8 range report remains secondary evidence.

The Rust map reported six of six explicit branches but three uncovered code
regions. Follow-up tests now exercise a real `/usr/bin/false` child closing its
input reader during a large request, invoke-error propagation through compilation,
and the wait-output I/O error boundary. The last uses a normal `io::Result<Output>`
handler, without forcing a racy OS wait failure. Rust's final measured result is
still pending root's rerun.
