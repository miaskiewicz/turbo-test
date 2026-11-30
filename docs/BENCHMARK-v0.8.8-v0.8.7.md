# Local 0.8.8 versus published 0.8.7

Measured 2026-11-30 on Apple M5 Max, 18 logical CPUs / 128GiB, macOS 27.3 arm64, Node 26.11.0.
Four test workers, CI=1, independently warmed version caches. A is the local 0.8.8 npm tarball;
B is the original published 0.8.7 tarball. Each repository ran exactly **A B B A B A A B**:
eight measured full-suite runs each, 16 total. Four successful full-suite correctness/warmups
(one per version/repository) are excluded from timing. No cold matrix or extra repetitions.

## Frozen graph and artifacts

- Turbo-test source: `636059c7ecf7cda863759276371790b259789366`, including aligned Cargo/npm 0.8.8 metadata.
- All three DOM crates: accepted `9e34ed0819de2be32b85edd8b9366b7c65c81c03` (bounded pin-buffer reuse included; unmerged prototypes excluded).
- Candidate V8: single generated 158.0.0 package with verified existing local SDK; archive SHA256 `c0fb08bd40b347ae58583c420193c9a1ef990221c58592d53b796fd2584d1665`.
- Candidate build: Rust 1.99.0, one Cargo job, standard release profile. Published baseline used as distributed; this is an end-to-end release comparison, not an isolated compiler or V8 experiment.
- Candidate defaults on this 18-CPU/four-worker setup allow background JIT, one Maglev and one TurboFan compiler thread, queue 2, foreground GC, default TurboFan tiering budget 3000 and semispace 32–128MB. No rejected tier-delay experiment or profiling instrumentation included.
- UI source `1bdb0d26ad9f117bb068862180d4900eedc08847`; payroll source `cdf185eda9def18e9c16f6d6f4b167624ce3925b` from origin/staging. Same fixtures/dependencies throughout both versions.

## Results

Means use four runs per version. Negative changes favor local 0.8.8.

| Repository | Published 0.8.7 wall | Local 0.8.8 wall | Wall change | Published child CPU | Local child CPU | CPU change |
|---|---:|---:|---:|---:|---:|---:|
| UI | 25.732s | 23.893s | -7.15% | 99.236s | 118.870s | +19.78% |
| Payroll | 72.365s | 72.508s | +0.20% | 282.472s | 353.798s | +25.25% |

UI improved in both balanced blocks: **-6.70% and -7.59% wall**, with approximately +19.8% CPU
in each. This supports the observed UI latency improvement for this four-worker setup.

Payroll is **effectively tied** overall (+0.20% wall), with contradictory block results:
**+5.83% then -4.70% wall**. Timing varied substantially in both versions (roughly 64–80s).
Do not treat the aggregate as a reliable payroll improvement or regression. CPU time increased
in both payroll blocks (+32.25% and +19.18%; pooled +25.25%), with variation affecting magnitude.
All individual runs remain included; no outlier removal or automatic reruns.

Normal desktop activity remained. A read-only process spot-check after the payroll drift showed
only the owned test process using substantial CPU, plus desktop/system processes; its cause
was not established. Other coordinated build/test/profile lanes held heavy work. These are
bounded practical sanity checks, not pristine-machine confidence intervals or universal claims.

## Correctness and restoration

Every UI run passed all 7,526 tests. Every payroll run passed 38,466 with one expected skip.
Full inventories matched exactly across versions/runs (ISO date-derived names normalized;
raw reports retained). The latest graph also passed the snapshot-cache switching regression,
Fast API semantics, all 23 Node/DOM compatibility regressions, single-V8 check, formatting and
all-target Clippy with warnings denied. Original isolated consumer packages were restored;
consumer manifests/lockfiles were verified unchanged.

## Raw run order

| Repository | Position | Build | Wall seconds | Child CPU seconds |
|---|---:|---|---:|---:|
| UI | 1 | A (local 0.8.8) | 23.825 | 117.290 |
| UI | 2 | B (published 0.8.7) | 25.586 | 98.487 |
| UI | 3 | B (published 0.8.7) | 25.631 | 99.121 |
| UI | 4 | A (local 0.8.8) | 23.959 | 119.382 |
| UI | 5 | B (published 0.8.7) | 25.816 | 99.483 |
| UI | 6 | A (local 0.8.8) | 23.274 | 116.395 |
| UI | 7 | A (local 0.8.8) | 24.513 | 122.413 |
| UI | 8 | B (published 0.8.7) | 25.897 | 99.854 |
| Payroll | 1 | A (local 0.8.8) | 64.135 | 313.161 |
| Payroll | 2 | B (published 0.8.7) | 68.334 | 265.772 |
| Payroll | 3 | B (published 0.8.7) | 66.229 | 258.796 |
| Payroll | 4 | A (local 0.8.8) | 78.275 | 380.595 |
| Payroll | 5 | B (published 0.8.7) | 79.798 | 312.067 |
| Payroll | 6 | A (local 0.8.8) | 73.591 | 360.153 |
| Payroll | 7 | A (local 0.8.8) | 74.032 | 361.283 |
| Payroll | 8 | B (published 0.8.7) | 75.100 | 293.254 |

## Local artifacts

Raw JSON reports, run CSV, exact graph, source hashes, package metadata and summaries are under
`/private/tmp/tt-release-bench/latest-release-compare/`. The local tarball is
`packages/miaskiewicz-turbo-test-0.8.8.tgz` in that directory.

- Local tarball SHA256: `e7b18a83c087281bcfa48d9a33c27fadf32cc0a7f17b6b2a6df029c6f24e36a3`.
- Local native binary SHA256: `0e0b913cfe0bcc120e639c7cf6ca9f465505ecc72e11f2d94cd1c9c227c6efc9`.
- Published 0.8.7 tarball SHA256: `1fd4a8bc79bdd8aee31a47f4ff68561d5af1797bd43accb7f1b94e4a502542b6`.
