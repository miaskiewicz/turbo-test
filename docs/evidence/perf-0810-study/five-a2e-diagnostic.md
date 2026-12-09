# Five full-workload diagnostic captures — a2e graph

These captures identify candidate work on runner `8d1131a0ebdd4d20fa916efaaa31567a39f07e60` and DOM
`a2e18dde1bfc430445618099b38295047f68c680`. All five full warmups and captures match
the ordinary standard per-file test results. They are not final-release A/B receipts.
The exact graph, SDK, binary, commands, source hashes and raw paths are in each JSON report.
V8 CPU profiling was enabled during native sampling. All five
[ordinary-binary native controls](five-a2e-native-controls.md) are now complete too.
Concurrent upstream checks affect these runs; no speed or production resource claim follows.

| Workload | Files / V8 profiles | Passed | Existing skipped | Report |
| --- | ---: | ---: | ---: | --- |
| payroll-app | 2413 | 39396 | 1 | [JSON](payroll-a2e-diagnostic.json) |
| ui-design-components | 486 | 7551 | 0 | [JSON](ui-design-components-a2e-diagnostic.json) |
| website-global | 140 | 2007 | 5 | [JSON](website-global-a2e-diagnostic.json) |
| standalone-chat-app | 68 | 785 | 0 | [JSON](standalone-chat-app-a2e-diagnostic.json) |
| flux-apis | 1758 | 42311 | 0 | [JSON](flux-apis-a2e-diagnostic.json) |

## Sample attribution

Native values below are exclusive leaf sample weights. The non-wait denominator excludes
only the wait bucket; it retains all unclassified symbols. Classification is a heuristic.
All-thread wait samples include helper threads, not just main-thread idle. The filesystem heuristic misses some
suffixless Darwin symbols such as `__open`; these remain visible in raw unclassified symbols.
Inspector adds
compilation, logging and source-position overhead; confirm these paths with ordinary controls.

### payroll-app

Native: 40 valid chunks; 4,234,246 total leaf weights, 678,929 non-wait.

| Non-wait bucket | Weights | Share of non-wait |
| --- | ---: | ---: |
| unclassified | 367,750 | 54.17% |
| js_execution | 67,818 | 9.99% |
| properties_ic | 66,067 | 9.73% |
| v8_parse_compile | 62,355 | 9.18% |
| memory | 52,351 | 7.71% |
| native_dom | 36,783 | 5.42% |
| gc | 25,292 | 3.73% |
| filesystem | 513 | 0.08% |

Inspector self samples, aggregated across four workers. These are weighted sample seconds,
not wall seconds, native CPU seconds, or mutually comparable application timings.
Empty URLs and generic names may merge unrelated source frames. Inspect raw parent stacks.
V8 supplied 57 negative deltas; the analyzer retains them.

| Frame | URL / zero-based line | Weighted seconds |
| --- | --- | ---: |
| `req` | `(empty URL)` / 8129 | 246.533 |
| `(idle)` | `(empty URL)` / -1 | 230.713 |
| `(unnamed)` | `(empty URL)` / -1 | 193.306 |
| `(garbage collector)` | `(empty URL)` / -1 | 113.677 |
| `get style` | `(empty URL)` / -1 | 48.400 |
| `add` | `(empty URL)` / 33 | 41.530 |
| `(program)` | `(empty URL)` / -1 | 38.860 |
| `__ns.projectNativeNode` | `(empty URL)` / 7515 | 38.848 |
| `addEventListener` | `(empty URL)` / -1 | 35.266 |
| `bezierCurveTo` | `(empty URL)` / -1 | 34.825 |

Observed diagnostic wall 748.91s; user+system CPU 988.09s;
native max RSS 2,408,972,288 bytes. 681 process-tree samples;
peak summed RSS 2,339,328 KiB. These numbers include diagnostic/host effects.

### ui-design-components

Native: 10 valid chunks; 939,497 total leaf weights, 154,166 non-wait.

| Non-wait bucket | Weights | Share of non-wait |
| --- | ---: | ---: |
| unclassified | 82,144 | 53.28% |
| properties_ic | 15,969 | 10.36% |
| js_execution | 13,895 | 9.01% |
| memory | 13,088 | 8.49% |
| v8_parse_compile | 11,442 | 7.42% |
| native_dom | 8,836 | 5.73% |
| gc | 8,722 | 5.66% |
| filesystem | 70 | 0.05% |

Inspector self samples, aggregated across four workers. These are weighted sample seconds,
not wall seconds, native CPU seconds, or mutually comparable application timings.
Empty URLs and generic names may merge unrelated source frames. Inspect raw parent stacks.
V8 supplied 56 negative deltas; the analyzer retains them.

| Frame | URL / zero-based line | Weighted seconds |
| --- | --- | ---: |
| `req` | `(empty URL)` / 8129 | 62.365 |
| `(unnamed)` | `(empty URL)` / -1 | 46.307 |
| `(garbage collector)` | `(empty URL)` / -1 | 43.048 |
| `(idle)` | `(empty URL)` / -1 | 34.857 |
| `__ns.projectNativeNode` | `(empty URL)` / 7515 | 18.980 |
| `add` | `(empty URL)` / 33 | 14.637 |
| `(unnamed)` | `(empty URL)` / 117 | 10.872 |
| `get style` | `(empty URL)` / -1 | 10.494 |
| `setAttribute` | `(empty URL)` / -1 | 9.413 |
| `appendChild` | `(empty URL)` / -1 | 8.465 |

Observed diagnostic wall 181.39s; user+system CPU 296.39s;
native max RSS 1,520,238,592 bytes. 167 process-tree samples;
peak summed RSS 1,480,336 KiB. These numbers include diagnostic/host effects.

### website-global

Native: 1 valid chunks; 98,780 total leaf weights, 17,192 non-wait.

| Non-wait bucket | Weights | Share of non-wait |
| --- | ---: | ---: |
| unclassified | 10,539 | 61.30% |
| memory | 1,441 | 8.38% |
| properties_ic | 1,223 | 7.11% |
| v8_parse_compile | 1,198 | 6.97% |
| js_execution | 1,079 | 6.28% |
| native_dom | 943 | 5.49% |
| gc | 759 | 4.41% |
| filesystem | 10 | 0.06% |

Inspector self samples, aggregated across four workers. These are weighted sample seconds,
not wall seconds, native CPU seconds, or mutually comparable application timings.
Empty URLs and generic names may merge unrelated source frames. Inspect raw parent stacks.
V8 supplied 2 negative deltas; the analyzer retains them.

| Frame | URL / zero-based line | Weighted seconds |
| --- | --- | ---: |
| `req` | `(empty URL)` / 8129 | 7.118 |
| `(program)` | `(empty URL)` / -1 | 4.327 |
| `(idle)` | `(empty URL)` / -1 | 3.642 |
| `(unnamed)` | `(empty URL)` / -1 | 2.906 |
| `(garbage collector)` | `(empty URL)` / -1 | 2.753 |
| `g.__captureKeyOrder` | `(empty URL)` / 16 | 2.188 |
| `(unnamed)` | `(empty URL)` / 7073 | 1.687 |
| `__ns.projectNativeNode` | `(empty URL)` / 7515 | 1.130 |
| `(unnamed)` | `(empty URL)` / 0 | 1.070 |
| `createElement` | `(empty URL)` / 6162 | 0.607 |

Observed diagnostic wall 16.27s; user+system CPU 28.38s;
native max RSS 942,391,296 bytes. 16 process-tree samples;
peak summed RSS 907,072 KiB. These numbers include diagnostic/host effects.

### standalone-chat-app

Native: 1 valid chunks; 96,165 total leaf weights, 14,396 non-wait.

| Non-wait bucket | Weights | Share of non-wait |
| --- | ---: | ---: |
| unclassified | 7,217 | 50.13% |
| v8_parse_compile | 1,629 | 11.32% |
| properties_ic | 1,602 | 11.13% |
| js_execution | 1,415 | 9.83% |
| memory | 1,115 | 7.75% |
| native_dom | 878 | 6.10% |
| gc | 528 | 3.67% |
| filesystem | 12 | 0.08% |

Inspector self samples, aggregated across four workers. These are weighted sample seconds,
not wall seconds, native CPU seconds, or mutually comparable application timings.
Empty URLs and generic names may merge unrelated source frames. Inspect raw parent stacks.
V8 supplied 1 negative deltas; the analyzer retains them.

| Frame | URL / zero-based line | Weighted seconds |
| --- | --- | ---: |
| `req` | `(empty URL)` / 8129 | 6.212 |
| `(idle)` | `(empty URL)` / -1 | 6.064 |
| `(unnamed)` | `(empty URL)` / -1 | 3.782 |
| `(garbage collector)` | `(empty URL)` / -1 | 2.177 |
| `__ns.projectNativeNode` | `(empty URL)` / 7515 | 1.799 |
| `importActual` | `(empty URL)` / 11084 | 1.118 |
| `get style` | `(empty URL)` / -1 | 0.966 |
| `(program)` | `(empty URL)` / -1 | 0.886 |
| `setAttribute` | `(empty URL)` / -1 | 0.873 |
| `appendChild` | `(empty URL)` / -1 | 0.820 |

Observed diagnostic wall 16.27s; user+system CPU 18.82s;
native max RSS 774,291,456 bytes. 15 process-tree samples;
peak summed RSS 737,712 KiB. These numbers include diagnostic/host effects.

### flux-apis

Native: 12 valid chunks; 1,403,407 total leaf weights, 249,050 non-wait.

| Non-wait bucket | Weights | Share of non-wait |
| --- | ---: | ---: |
| unclassified | 165,844 | 66.59% |
| gc | 26,591 | 10.68% |
| v8_parse_compile | 16,567 | 6.65% |
| memory | 14,379 | 5.77% |
| properties_ic | 13,841 | 5.56% |
| js_execution | 11,367 | 4.56% |
| filesystem | 441 | 0.18% |
| native_dom | 20 | 0.01% |

Inspector self samples, aggregated across four workers. These are weighted sample seconds,
not wall seconds, native CPU seconds, or mutually comparable application timings.
Empty URLs and generic names may merge unrelated source frames. Inspect raw parent stacks.
V8 supplied 22 negative deltas; the analyzer retains them.

| Frame | URL / zero-based line | Weighted seconds |
| --- | --- | ---: |
| `req` | `(empty URL)` / 8129 | 148.921 |
| `(unnamed)` | `(empty URL)` / -1 | 136.254 |
| `(garbage collector)` | `(empty URL)` / -1 | 97.446 |
| `(idle)` | `(empty URL)` / -1 | 27.953 |
| `__mockMakeState` | `(empty URL)` / 9819 | 15.975 |
| `(unnamed)` | `/Users/grzegorz/github-flux/flux-apis/node_modules/class-validator/cjs/index.js` / 361 | 9.935 |
| `getTargetValidationMetadatas` | `/Users/grzegorz/github-flux/flux-apis/node_modules/class-validator/cjs/index.js` / 121 | 9.868 |
| `(program)` | `(empty URL)` / -1 | 6.341 |
| `get` | `/Users/grzegorz/github-flux/flux-apis/node_modules/class-validator/cjs/index.js` / 360 | 6.151 |
| `__ttParseJSON` | `(empty URL)` / 2 | 5.655 |

Observed diagnostic wall 188.25s; user+system CPU 396.95s;
native max RSS 4,982,800,384 bytes. 181 process-tree samples;
peak summed RSS 4,858,944 KiB. These numbers include diagnostic/host effects.

## Limits and next step

Do not select five optimizations from a function name alone. Map hot native/JS parent stacks
to exact runner source and distinguish runner work from upstream DOM and application code.
The payroll-specific [interpretation](payroll-a2e-diagnostic.md) records its extra context.
Native attach misses some startup. Child Node JavaScript is outside the runner Inspector.
Summed process RSS can double-count shared pages; ps CPU percentages are lifetime averages.
Source drift needs review and, for material runtime changes, new profiles. Preserve old receipts.

The user-requested 20-minute Astra pass now uses both profile sets on this validated
provisional source for five independent, behavior-checked microbenchmark proposals.
Final-source cold/warm A/B sanity blocks remain pending; this reordered analysis makes
no claim about an application speed result. A microbench
is only a lead; each branch must pass all five consumer suites and its own cold/warm balanced
A/B blocks against the unchanged standard before acceptance.
