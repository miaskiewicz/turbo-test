# Reusable performance profiles

Use `scripts/perf/profile.py` for saved native stacks, per-file V8 CPU samples and
process-tree resource samples. The older `harness.sh profile` command is native-only;
its historical hotspot map is not evidence for a newer source revision.

Profiles explain where work goes. They are **diagnostic runs**, with sampling overhead.
Keep the ordinary optimized release executable frozen and use it for separate A/B timings.
Never compare a diagnostic build against an ordinary build as a speed improvement.

## Prepare the exact graph

Run `npm ci` and follow [source/SDK preparation](BUILDING.md). Preserve explicit,
checksum-verified `RUSTY_V8_*` inputs. The tool does not guess an SDK or edit producer code.
Its source overlay must live outside this repository so discovery cannot pick up copied tests.
It rejects dependency manifests that differ from the current checkout, preserves the current
lock graph and local Cargo overrides, and records the archive/recipe/SDK/binary hashes.

```sh
work="$HOME/.local/share/turbo-test/profiles/my-label"
python3 scripts/perf/profile.py prepare \
  --base "$(git rev-parse HEAD)" --destination "$work/source"
python3 scripts/perf/profile.py build \
  --source "$work/source" --binary-output "$work/diagnostic-turbo-test"
```

The build defaults to release optimization. It uses Cargo's reported executable, stops on
build errors and refuses to overwrite a frozen output binary. Its `.profile-build.json`
sidecar identifies the source and actual SDK checksums. `--debug` is for testing the tool.

### Keep build targets tied to their source

Each source checkout or diagnostic overlay needs its own Cargo target directory. Sharing
`CARGO_TARGET_DIR` across worktrees can reuse stale primary-package artifacts, so tests
or captures may run another source tree's code. A recorded binary hash and Cargo's reported
executable path identify the artifact; neither alone proves that the requested source was built.
Verify built-source identity before accepting or attributing a result.

The profiling builder defaults to `<source>/target`, independently of inherited
`CARGO_TARGET_DIR`. It atomically claims an empty target with a persistent source-owner marker.
An explicit `--target-dir` is supported only when the target is new or already owned by the
same resolved source path. Another source's target and populated unowned targets are rejected.
For an older populated target without a marker, choose a fresh target path. Do not delete
or rewrite the marker to bypass this check. Ownership prevents reuse across source paths;
it is not a substitute for checking the intended source and built runtime identity.

## Capture a full workload

Native capture currently needs macOS `sample`, `/usr/bin/time -lp`, Python with `tomllib` and safe tar extraction filters (tested with 3.15),
Cargo and the repository's npm build dependencies. Prepare/build and JSON analysis are
separate commands; do not infer Windows/Linux native capture support from parser tests.

```sh
python3 scripts/perf/profile.py capture \
  --project ../my-app --binary "$work/diagnostic-turbo-test" \
  --output "$work/app" --cache "$work/cache-app" \
  --environment jsdom --jobs 4 --javascript
```

For Node/Jest tests use `--environment node --compat jest`. `--set-env KEY=VALUE`
passes explicit workload settings such as `TZ=UTC` or the supported legacy addon bridge.
Saved metadata records an allow-list of runner settings. It does not copy arbitrary
inherited application variables or unrelated `TURBO_*` credentials. Freeze any required
application environment separately without publishing secret values.
Extra runner arguments follow `--`. Use the same Node bridge executable/ABI, environment,
worker count and test inventory as the uninstrumented comparison.

Capture uses CI snapshot rules, rejects snapshot-update mode, performs one full warmup,
and then collects the full diagnostic run. It retains stdout, stderr, external native
wall/user/system CPU, maximum RSS, faults and context switches. It samples all threads of
the runner in successive native chunks and records the runner/child process tree each second.
It verifies source/binary hashes and exact per-file test identities/statuses before accepting
capture data. No test failure, missing file or compensating pass/fail count is ignored.

When runner arguments declare `--outputFile`, capture reads that exact JSON artifact; stdout
may contain only its status message. An existing declared report is preserved as
`preexisting-report.json` and removed from the declared path before each run, so an old
pass cannot stand in for missing new output. It does not scrape mixed output for a passing report.
Full test titles are the default comparison identity. If a parameterized test embeds random
UUIDs or runtime-specific Error stacks in its title, use `--declaration-file path/to/test.ts`
for that reviewed file only. This compares declaration order, suite ancestry and status,
with the same tracked-source hash; complete original titles remain in the raw JSON.
`--identity declaration` applies that policy to every file and needs an explicit workload
reason. Neither policy ignores failures, skips, file changes or count drift.

Discovered tests must belong to the source checkout. Saved worktrees and vendored tests can
match overly broad config globs. Use a clean, byte-identical checkout/copy with its original
config and dependencies rather than silently dropping failures or weakening tests.
For a copy, pass `--source-project /path/to/original-checkout`; the tool checks tracked bytes
against it. Stage intended new source tests before profiling them.

V8 profiles cover each fresh or reused file context, including its module/setup/test work.
Framework startup and global hooks outside those contexts need the native samples. Child
Node/transformer resource use is recorded; their JavaScript is not covered by the runner's
Inspector. Sampling can miss very short functions. Unknown native/JIT symbols remain explicit.
Summed process RSS double-counts shared pages; `ps` CPU percentages are lifetime averages.
Use external user+system CPU for the native command, not sums of those percentages.

## Save and reuse the result

```sh
python3 scripts/perf/profile.py summarize --capture "$work/app" \
  --output docs/evidence/perf-my-label/my-app.json
```

This writes a compact report with source/SDK/binary provenance, correctness, native buckets,
JS self/inclusive samples, largest sampled files and resource peaks. Keep raw profiles in
the durable capture directory or a retained artifact; record that location in the report.
Commit the compact JSON and a Markdown interpretation under `docs/evidence/perf-<label>/`.
Link them from the relevant release/performance document. A later source revision needs a
new capture; never relabel old data as current.

Saved raw captures can also be reanalyzed without running the app:

```sh
python3 scripts/perf/profile.py summarize \
  --native "$work/app/capture" --javascript "$work/app/javascript" \
  --resources "$work/app/capture/resource-samples.jsonl" --output "$work/reanalysis.json"
```

For performance decisions, freeze inputs and use separate warmed caches with the ordinary
release and candidate binaries. Run the full suite in the requested balanced order
(`A B B A B A A B` for the current release study), keep every sample and inspect noise.
A profile or isolated microbenchmark does not establish an application speed win.
Do not overlap timed comparisons with builds, profiles or other heavy test runs.

## Check the profiling tool

```sh
python3 -B -m unittest discover -s scripts/perf -p 'test_*.py'
```

These tests cover attribution, malformed/incomplete captures, resource units, per-file
correctness and dependency drift. The source hook recipe fails if runner structure changes;
update and exercise both fresh/reused Node and DOM capture paths before trusting a new recipe.

The 0.8.10 tooling [coverage receipt](evidence/perf-tooling-0810/README.md) records
100% statement/branch coverage for the four Python modules at their exact source hashes.
It is separate from application timing and Rust/JS runner coverage.

The [five-consumer 0.8.10 study protocol](evidence/perf-0810-study/README.md) fixes
the cold/warm blocks, baseline, correctness gate and five-trial acceptance process.
