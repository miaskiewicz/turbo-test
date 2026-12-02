# Benchmarks — historical snapshot (pre-consolidation)

These are the numbers the README carried before the 0.6.0 turbo-dom consolidation. They
were measured on **turbo-test 0.2.x** and have **not** been re-run on 0.6.0 (the re-run
for all four repos is planned for after the release, on a quiet machine). Read them as
history, not as a statement about 0.6.0.

## Full-suite wall time vs vitest (turbo-test 0.2.16, README refresh 2026-06-18)

Machine: Apple M-series workstation, 8 workers, same session for every column; each cell is
the median of repeated full-suite runs. turbo-test ran its all-Rust DOM (then opt-in via
`TURBO_RUST_DOM`; it is the only DOM now). The workstation was busy (a background VM held
~20% CPU, variance ±30%+ per run), so the seconds were marked tentative at the time; the
ratios are the more useful figure.

| Suite | Tests | vitest + jsdom | vitest + turbo-dom | turbo-test | vs jsdom | vs turbo-dom |
|---|---|---|---|---|---|---|
| payroll-app | 10,471 | ~252s | ~88s | ~20s | ~12× | ~4.4× |
| ui-design-components | 7,062 | ~173s | ~142s | ~36s | ~4.8× | ~3.9× |

All configurations passed 100% (10,471/0 and 7,062/0). On payroll-app, jsdom's `environment`
setup was 718s cumulative across workers vs turbo-dom's 33s.

## Isolate reuse (README, 2026-06-14, after v0.2.14)

An earlier A-B-B-A measurement on a quieter box put `isolate: false` (one isolate per worker)
on ui-design-components at ~1.5–1.6× over fresh isolation, against the same jsdom baseline.

## Jest compatibility (v0.2.11, 2026-06-13)

A NestJS + ts-jest backend (~7,150 tests): ~60s under turbo-test vs ~117s under jest (~1.9×)
on a clean box, with ~4,500 / 7,147 tests green (~63%) at the time.

## Profile hotspots

The warm-suite hotspot map (measured 2026-06) is in
[scripts/perf/README.md](../scripts/perf/README.md#hotspot-map-warm-suite-measured-2026-06).

## Benchmarks (0.8.2, 2026-11-10, macOS arm64)

Wall-clock on four real codebases: each app's own `vitest.config.ts`, the turbo-test column
running this repo's 0.8.2 build (`node cli.js --reporter=dot`), the vitest column running
`vitest@latest run --environment jsdom` with the plumbing (`vitest`, `vite`, `jsdom`,
`@vitejs/plugin-react-swc`) freshly installed into each app. Interleaved, best of three on
ui-design-components; single clean run on the others. Machine: Apple Silicon, quiet.

| App                   | Files |  Tests   | vitest (collected / wall / t/s)  | turbo-test 0.8.2 (collected / wall / t/s) | Throughput Δ |
|-----------------------|------:|---------:|---------------------------------:|------------------------------------------:|-------------:|
| standalone-chat-app   |    68 |      770 |      0 / 2.75 s / —          *(a)* |                   770 / 1.61 s / 478 t/s |      —       |
| website-global        |   109 |   1 551  |    515 / 7.73 s /  67 t/s    *(a)* |                 1 551 / 1.75 s / 886 t/s |      13×     |
| ui-design-components  |   459 |   7 334  |  7 334 / 36.6 s / 200 t/s          |                 7 334 / 15.5 s / 473 t/s |     2.4×     |
| payroll-app           | 1 942 |  24 494  |  7 657 / 68.5 s / 112 t/s    *(a)* |                24 494 / 25.7 s / 953 t/s |      8.5×    |

The last column is a per-test-throughput ratio (`turbo-test t/s ÷ vitest t/s`), *not* a
wall-time ratio — a wall-time ratio on rows where vitest ran a subset of the suite and
turbo-test ran all of it would be comparing different workloads. Throughput divides out the
test-count difference. On ui-design-components, where both runners collected the full 7 334
tests, the wall-time ratio and the throughput ratio are the same thing.

*(a)* Under vitest a share of each app's files fail to import (Next.js layout aliases,
generated types, framework path rewrites that vitest's default vite setup doesn't reproduce),
so vitest's wall and tests-collected cover only the files it *could* import. turbo-test
resolves and runs every file in the same suite. ui-design-components is the clean,
apples-to-apples row; the other three carry the throughput ratio so the absolute wall times
aren't misread as same-work speedups.

Historical numbers from the 0.2.x generation (June 2026) are kept, labelled with version, date
and machine, in [docs/BENCHMARKS-history.md](BENCHMARKS-history.md).
