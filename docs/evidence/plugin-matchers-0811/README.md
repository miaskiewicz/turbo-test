# Matcher baseline and focused validation

Base consumer branch: c301da0c6f65225f48316fa079ce83a317efa75f.
Producer source: exact d4d16b9f05886d881eda33dd2ca9450a491c740e RC.
The tested unchanged binary and its hash are in baseline-source.json.

## First record what already worked

The complete published DOM, extended and Emotion matcher export lists are recorded
in upstream-matcher-inventory.json. native-default-matcher-surface.json records
both instance and asymmetric/static forms on the unchanged native baseline.
No DOM or Emotion matcher was installed by default. Existing extended overlaps
include toBeNaN, toBeOneOf, mock call-order/count matchers and toSatisfy. Those old
defaults are preserved when flags are off.

The representative real-package setup already passed 6 matcher tests unchanged
on both oracles and native V8. Adding the real Emotion DOM serializer made native
produce correct CSS followed by HTMLDivElement {}, while Jest and Vitest produced
escaped DOM markup. native-real-packages-baseline.json retains that real red case:
6 passed, 1 snapshot failed. No package feature was called broken without a probe.

## Pinned real-package oracles

The fixture package-lock pins jest-dom 8.0.0, jest-extended 7.0.0, Emotion Jest
11.14.2, Emotion React 11.14.0, styled 11.14.1, React 19.2.1, Jest 30.5.2,
Vitest 5.1.2 and their dependencies. Commands, run from the worktree root:

```sh
npm ci --prefix tests/data/plugin_matchers
node tests/data/plugin_matchers/node_modules/jest/bin/jest.js --config tests/data/plugin_matchers/jest.config.cjs --runInBand
node tests/data/plugin_matchers/node_modules/vitest/vitest.mjs run --root tests/data/plugin_matchers --config vitest.config.mjs
```

Both oracles pass 11/11 with two shared snapshots. Tests include real Emotion-styled
React rendering under act, nested/media CSS rules, expected diagnostic failures,
invalid matcher inputs, all 16 DOM query matcher families, ordering/pressed/error
states, and rejected async matcher assertions. The JSON reports
are retained here. The underlying renderer and matcher packages are real.

## Native bundled payload checks

The exact new bundle files were explicitly loaded as fixture setup on the unchanged
native binary. native-bundled-package-coexistence.json records 11/11 passed and both
oracle snapshots compared unchanged, including real-package registration after
the bundled matchers. The setup command used --config bundle.config.cjs,
--environment turbo-dom, --compat vitest, --jobs 1 and isolated TURBO_CACHE_DIR.
TURBO_CHAI and TURBO_ESBUILD pointed to the pinned local package files.

native-bundled-auto-snapshot.json records a separate package-free fixture: only the
actual Emotion bundle and plugin_emotion_snapshots.js were loaded, no project
node_modules existed, and the same oracle snapshot passed. This proves the bundle
payload. It is not a claim that the old binary implements the new Rust env wiring.
The integrated source build must run cargo test --locked --test plugin_matchers.

## Reproducible source and licenses

vendor/plugin-matchers/inventory.json records exact bundle hashes, the fixture-lock
hash, 36 bundled package versions and every license hash. Rebuild with the pinned
fixture graph and scripts/build-plugin-matchers.mjs. All full license texts are
retained in vendor and copied into the shipped THIRD_PARTY_NOTICES.md.

No full browser, layout, accessibility, React renderer or exhaustive matcher parity
claim is made. New behavior requires explicit flags. See docs/PLUGIN-MATCHERS.md
for precedence, limits and the separate automatic Emotion snapshot flag.

The earlier focused native Jest-mode payload run passed 9/9 with both shared
snapshots; its receipt is native-bundled-package-coexistence-jest.json.

Handwritten registration and reuse glue now lives in src/plugin_matcher_install.js.
The regenerated upstream bundles contain only unconditional calls into that
adapter. The current native payload receipts above include that exact adapter.
Unit VM tests execute the owned files by their actual filenames; generator unit
cases use synthetic package metadata with real esbuild and make no upstream
semantic-parity claim. Strict Istanbul and Rust branch maps are separate gates.

## Owned unit branches

unit-branches.json records 21 passing Node unit cases and a strict Istanbul map
for all five owned JS/generator files at ad500f4: 34/34 branches, 83/83 statements,
69/69 lines and 17/17 functions. Both implicit branch outcomes are required; this
is not inferred from V8’s coarser branch counts. No branch or source suppression
is used. Thirteen Rust unit cases await root’s integrated build and nightly
branch map; no Rust 100% coverage claim is made by this receipt.
