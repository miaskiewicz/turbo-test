# Balanced timing driver guards

No application A/B run has started. Before the first run, the private study driver was
hardened so agreement between A and B cannot silently replace the saved green workload.
The [source-bound guard receipt](timing-guards.json) records driver/test hashes and raw logs.

The driver now rejects changed consumer tracked bytes before launching a runner. Every
warmup and measured result must match the saved full-suite source, per-file test identities,
statuses and counts in `correctness-doma2e-final.json`. Both sides agreeing on a new skip
or changed result cannot establish a new reference. JSON canonicalization only reconciles
Python tuples with their stored JSON arrays; it does not normalize any extra title fields.
The existing narrow generated-title rules remain unchanged. Each block retains its frozen
reference fingerprint, all warmups and every measured run. Failed blocks do not yield a win.

TDD exposed three failures: matching drift accepted in both cold and warm comparisons,
and source drift reaching runner launch. After the fix, ten guards pass, including the
prior exact-order, cache isolation, STOP-before-warmup and title-fragment guards. The actual
five stored full-suite reports also match the reference. This tests the private measurement
driver, not new runner behavior or application performance. No runner production code changed.

Raw source, tests and logs remain under:
`/Users/grzegorz/github-flux/turbo-test/.local-work/app-perf-0810`.
