# Profiling tool validation

The four Python profiling modules have 100% statement and branch coverage in
[the source-bound receipt](coverage.json), with 42 behavior checks. This covers
source/build/SDK provenance, profiler routing, native/V8 attribution, process trees,
explicit JSON artifacts, stale-output protection, environment metadata filtering and
failed/mismatched test rejection.
The receipt records exact source/test hashes and the measurement command. The new checks
cover source-specific defaults, source-cwd Cargo configuration, shared/unowned-target
rejection and an atomic ownership race. The [older 39-check receipt](coverage-39-checks.json)
remains tied to its original source.

This is tooling validation. It does not claim whole-runner coverage, five-consumer
correctness or an application performance win. The fixture capture with real
`--outputFile` is retained at
`/Users/grzegorz/.local/share/turbo-test/app-perf-0810/public-capture-smoke-output-v3`.
It used the earlier diagnostic fixture binary, not a timing control.

Run the behavior checks with:

```sh
python3 -B -m unittest discover -s scripts/perf -p 'test_*.py'
```

For branch measurement, use coverage.py 7.13.5 with the command in the JSON receipt.
No exclusions or coverage-only production paths were added.
