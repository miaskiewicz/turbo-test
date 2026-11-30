# v0.8.8 release notes — draft

## Experimental legacy native-addon compatibility

The release branch is developing an optional bridge for legacy NAN addons. A separate Node
process supplies the Node/V8 addon environment, avoiding unsafe V8 C++ symbol shims. Calls
across that process boundary add overhead and can slow tests that use the bridge heavily.
The bridge is off by default, and most backend tests and Node-API addons do not need it.

This is a draft, not a release announcement. On Unix, opt in with
`TURBO_LEGACY_ADDON_BRIDGE=1 TURBO_LEGACY_ADDON_PACKAGES=libxmljs2` (or a comma-separated list
of exact CommonJS package specifiers). The selected package runs in Node, so it needs a compatible
Node executable and addon binary. Some object behaviors and callbacks are unsupported.

An unchanged CFDI certifier suite passed 19/19 against an isolated local consumer checkout with
the bridge enabled; without it, 6 passed and 13 failed on the legacy addon boundary. See
[the project checklist](LEGACY-ADDON-BRIDGE.md) for the verified scope and remaining work.

## Background compilation with spare cores

Runs on hosts with at least 8 logical CPUs and at most half as many test workers can compile
optimized JavaScript in the background. GC stays on the test worker. A full four-worker UI
ABBA comparison measured 11.96% less elapsed time (27.26s to 24.00s) with 15.51% more CPU time;
all 7,526 tests passed with matching inventories. Full-core worker pools and small hosts keep
the previous policy. This trades spare CPU capacity for latency and does not promise a gain
on every suite. `TURBO_BACKGROUND_JIT=0` disables it on shared hosts; `=1` forces it.

The four-worker payroll block measured 6.92% less elapsed time (68.68s to 63.92s), with 17.17%
more CPU time and 38,466 passes/one expected skip throughout. Normal desktop activity and a brief
profile parse from another lane qualify the short payroll timing block. See
[the measurement record](PERFORMANCE-v0.8.8.md) for source, controls and limitations.

### Lower CPU cost with bounded compilation

Background compilation now limits Maglev and TurboFan concurrency to one thread each and the
concurrent recompilation queue to two jobs. A second four-run UI ABBA comparison against the
initial faster background-JIT build used 3.63% less CPU time and finished 2.58% sooner. Both pair
orders favored the candidate. Payroll elapsed time was unchanged; its small mean CPU reduction
was not consistent across pair orders and is treated as flat. All test inventories matched.
These results are separate comparisons; their percentages should not be added to the initial
speedup. The existing spare-core policy, opt-out, foreground GC and heap settings remain.

Background JIT also uses a regular cumulative TurboFan inline budget of 460 (small-function
inlining unchanged). The bounded UI screen improved wall/CPU; payroll was approximately flat
with opposite pair directions. See [follow-up evidence](BENCHMARK-v0.8.8-JIT-FOLLOWUPS.md).
The 32 MB initial young-generation floor remains unchanged; neither tested larger floor was accepted.
