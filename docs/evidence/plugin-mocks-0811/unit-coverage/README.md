# Unit branch coverage

Node 26 command from the issue checkout:

```
node --test --experimental-test-coverage \
  --test-coverage-include=src/plugin_mocks_runtime.js \
  test/plugin-mocks-runtime.test.mjs
```

Five behavior tests pass. The report lists the actual VM script filename
`src/plugin_mocks_runtime.js` at100% lines, branches and functions. The VM loads the real
fragment bytes, not a copied implementation. Cases include captured host flag states,
missing process, dictionary kinds, numeric conversion, bounds, getters and null-body errors.

Rust unit tests are `plugin_mocks::tests` in `src/plugin_mocks_tests.rs`. They assert package
selection, positive/negative flags, cache roots, content-addressed paths, verified cache hits,
invalid-UTF8 repair, changed-source identity, CJS/ESM selection and fail-closed filesystem
errors. The host-environment test spawns the same unit binary with explicit child-only
variables, avoiding unsafe mutation of the parent process environment while other unit tests
run. Root owns the actual nightly Rust branch coverage run and result; this receipt does not
claim Rust100% before that run.

Generator units load the real exported generator and use real esbuild against five tiny
isolated package fixtures. They assert package-root lookup, license-file/README collection
and errors, all output formats, external API imports, inventory hashes, deterministic rebuilds,
and both CLI root forms. No mock bundler certifies upstream compatibility. The actual pinned
upstream rebuild (`node scripts/bundle-plugin-mocks.mjs`) was also rerun and retained bundle
hashes unchanged. The combined Node26 report lists both handwritten files at100%, but V8's
branch totals do not prove every implicit else. Root's Istanbul branch map audit is the
strict acceptance check; this receipt alone does not claim that audit passed.
