# Scoped frame-adapter review passes

These two adversarial passes cover the new runner frame change. They do not claim
complete browser conformance or an application performance result. Original consumer
assertions and configurations were not edited.

## First pass: callback and clock boundaries

After the initial 2/2 changed-branch gate, new red controls found that the adapter checked
invalid callbacks only when a timer fired, lost the strict callback's window receiver,
and read a page-mutable performance method during delivery. The fix validates at request
time, invokes with the window receiver, and captures the real clock/invocation primitives.
It preserves the selected fake-performance clock without consulting a page override.

The controls include real time, full fake performance, timer-only fake mode, cancellation
and host-provided frame identity. The corrected stage covered 8/8 changed outcomes.

## Second pass: fake-frame scheduling boundaries

After that gate, a partial fake-clock tick exposed another failure: advancing five
milliseconds, requesting a frame and advancing to the next frame left the callback pending
at 21ms. A red regression pins delivery at the controller's existing 16ms boundary.
The adapter now uses the same frame-grid calculation when timeout callbacks are faked.
Performance-only fake mode continues to leave callbacks on the real timer queue.
The intentional Node zero-delay timer setting was not changed.

## Final evidence

All 19 payload controls pass. All 39 native runtime/fake-timer/microtask checks pass,
including 16 frame assertions across fresh and reused contexts. The source-bound
[changed-branch receipt](../raf-scheduling-0810.json) covers all 12 changed outcomes.
The full JS complexity gate now includes the DOM payload and passes the existing limit
of seven. Rust formatting also passes.

The [final five-consumer receipt](correctness-doma2e-final.json) records 92,050 passing
tests, zero failures and six existing skips on this reviewed adapter and DOM `a2e18dde`.
Raw red/green logs, instrumentation controls and native receipts remain under
`/Users/grzegorz/github-flux/turbo-test/.local-work/app-perf-0810`.
Timing and hotspot claims require their own later captures and balanced comparisons.
