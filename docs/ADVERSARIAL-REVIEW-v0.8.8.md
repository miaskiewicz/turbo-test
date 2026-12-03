# v0.8.8 bounded adversarial review

One review round used three independent lanes: raster; Node/runtime/addon integration;
and affected-test selection/CLI. Temporary dependency publication/pins were outside scope.
Five concrete findings were reproduced before fixes; theoretical concerns were not counted.

| Finding | Reproduced failure | Fix / regression |
|---|---|---|
| Quoted-prefix computed imports | Editing the imported module made the full test fail, but `--changed` skipped it successfully | Conservative whole-argument classification; `tests/review_changed.rs` and graph unit tests |
| Forced custom config inputs | Changing a custom config's environment made the full test fail, but `--changed` skipped it | Forced config and static transitive imports are global inputs; launcher and Git-backed integration tests |
| Glob directory exclusions | Native glob returned a file beneath an excluded directory; Node excluded it | Prune before descent, including literal prefixes and Dirent callbacks; `tests/review_fs.rs` |
| Synchronous copy filters | Promise-returning filters copied files instead of throwing | V8 Promise brand check before mutation, with Node's ordinary return coercion preserved; filter-option type checks; `tests/review_fs.rs` |
| Raster parser repair | Live paragraph/div ancestry matched a red rule, but reparsing moved the div and painted blue | Reject changed canonical markup, ordered node structure or document mode; paragraph/table/mode and public capture regressions |

The filesystem return-value fix was checked against Node's actual behavior: ordinary thenables,
truthy values and objects inheriting `Promise.prototype` remain accepted; actual Promises,
including ones with a changed prototype, are rejected. Candidate symlink-overwrite concerns
were ruled out by the Node oracle and did not become findings.

## Executed validation

- Three selection unit checks and two Git-backed selection regressions passed.
- Three filesystem integration checks and all 23 issue-466 controls passed.
- Background-JIT snapshot, DOM Fast API semantics and both teardown controls passed.
- Both default raster guards passed, including runtime opt-in against a build without the feature.
- All 11 raster unit checks passed, including parser repair, document mode and animation-state inverses.
- The combined feature-enabled release binary passed a real React before/click/after test and
  public parser-repair refusal. Both PNGs were visually inspected; 48,627 of 72,000 pixels changed.
- Standard and raster-enabled release builds, strict Clippy, formatting and changed Rust/JS
  complexity checks passed. Six public helper tests and package-content checks passed.

See [raster evidence](evidence/dom-raster/README.md) for code, PNGs, source/binary hashes and
reproducible commands. Focused raster LLVM coverage is recorded separately when complete;
this checklist does not claim that a full release-wide coverage gate ran.

README, changelog and release notes were audited against the branch's feature commits;
stale V8 150, old status and “no Cargo features” statements were corrected. Existing historical
changelog entries retain the versions they actually described.

The final full default library run passed **720/720** with localhost sockets permitted.
The first coverage attempt exposed four stale emitter assertions left behind by intentional
native `import()` preservation; those assertions now verify escaped specifiers, nested imports,
eager computed-specifier ordering, and helper/source-map behavior. Production import behavior
was retained, and its real nested-top-level-await integration control passed.

Final focused raster LLVM coverage passed **201/201 lines (100%)**, with 13 unit tests and
2 real-runner integration checks. The 99.80 threshold and project configuration were unchanged.
The measured production module is byte-identical to the merged release module; source hash,
raw report and log are in `docs/evidence/dom-raster/coverage-*`. This is not a full release-wide
coverage measurement.
