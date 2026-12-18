# Final Test 0.8.11: five app correctness suites

Runner f6c2299, binary SHA256 `85f737949da2ce6e3c7a2439a4fc0fad4256b32082d477fa9a63b81f7e8469b7`, verified producer4ad6519a2. One full configured suite per kept worktree. Four frontends use explicit `--compat vitest --environment turbo-dom`; Flux uses `--compat jest --environment node`. Prior configured worker counts and test inventory retained. Fresh runner/temp/prepass caches; original prepass restored afterward. No app source or assertions changed.

| Repo | Files | Passed | Failed | Existing skips |
|---|---:|---:|---:|---:|
| payroll-app | 2496 | 40550 | 0 | 1 |
| ui-design-components | 486 | 7551 | 0 | 0 |
| website-global | 140 | 2007 | 0 | 5 |
| standalone-chat-app | 79 | 867 | 0 | 0 |
| flux-apis | 1844 | 44400 | 0 | 0 |

Total: 5,045 files, 95,375 passed, zero failures, six unchanged skips. Each actual test process exited0 with report success=true. File/assertion/status inventories and frozen source hashes match.

## Retained title-audit flag

The extra historical literal-title comparator returned nonzero for Flux, despite all 44,400 test assertions passing. It compared a Dec16/pre-feature report with this Dec18 runner. Source review found exactly 27 calendar-generated title differences and 7 embedded internal `describe` stack offsets (`13757:9`→`13874:9`), with no other differences. File order, per-file assertion counts, ancestor titles and all statuses match. The original comparator failure is retained in flux-apis/result.json; rawreports/reference/tests were not edited. Detailed source-gated review is in flux-apis/title-audit.json. The old date regex also fails to mask a date immediately followed by `T` in an ISO timestamp. No product fix or ignored test was needed.

Producer AVIF coverage overlapped these pass/fail runs; no performance claim. This checks app suites, not a fresh native Turbo-Test Rust suite/coverage gate or producer full CI. Full commands, report/source hashes and cache restoration are in all-five-correctness.json and each repo directory.

[Compact source/command/report receipt](final-app-suites-0.8.11.json). Raw retained data: `/Users/grzegorz/github-flux/turbo-dom/.evidence/app-validation-4ad6519a2`.
