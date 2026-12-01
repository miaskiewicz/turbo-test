# Opt-in legacy addon callbacks and Promises

This protocol runs only when `TURBO_LEGACY_ADDON_BRIDGE=1` and the selected module
is loaded through the Node child. Normal tests neither start that child nor install
the callback poll service. The bridge preserves the existing package selection
configuration; it does not load native addons into Turbo-test's V8 isolate.

Node functions may call guest callbacks synchronously or later from the Node event
loop. Synchronous callback return values and thrown Errors return to the original
Node caller, including bounded nested calls back into the same selected module.
A callback can return a guest Promise without blocking Node: its fulfillment or
rejection is delivered later. Node Promise results are real guest Promises that
can be awaited. Native addon operations still execute in Node, so their timers and
I/O use real time even when the test enables fake timers.

The host never holds a Rust transport borrow across a guest callback. A dedicated
Node I/O worker owns the wire while the Node main thread handles nested requests
inside a synchronous callback wait. Request/callback depth is capped at 32;
reference maps are bounded at 4,096 and frames at 1 MiB. A stuck operation reaches
the transport deadline and disposes that worker. Error name, message, code and
stack are transported; guest Error objects are reconstructed in the receiving
runtime, using the native Error brand across realms. Non-Error thrown and rejected
values travel through the value codec instead of being wrapped in an Error.
Genuine foreign-realm and altered-prototype Promises returned through owner getters
retain Promise semantics; ordinary thenables are not reclassified by a prototype check.
Constructor callbacks are not supported.

`globalThis.__ttLegacyAddonBridge.cancel(promise)` rejects observation of a pending
remote Promise with `AbortError` / `ERR_BRIDGE_CANCELLED`. It does not generally
cancel the underlying native operation: side effects can continue until worker
teardown. Other pending Promises remain independent. Explicit `release(value)`
invalidates a retained reference. Releasing a pending remote Promise rejects its observer
with `ERR_BRIDGE_RELEASED` and stops polling for it; it does not cancel native side effects.
Callers should release listeners/callbacks they
no longer need. `__ttLegacyAddonReset()` rejects pending work and closes the worker.
An isolate's disposal also closes its worker. References from a failed or disposed
worker remain invalid when a fresh module is loaded.

With `--no-isolate`, cached module exports and the worker intentionally survive
between files. A resume hook restores the real poll service after framework timer
reset so previously retained callback and Promise references continue working.
The protocol does not serialize V8 handles or share objects across processes.

Selected ESM imports wait for the Node namespace before returning to the loader.
Export changes are reported to the synthetic module binding callback. Importing
an ESM module for the first time while Node is synchronously waiting on a guest
callback fails explicitly with `ERR_BRIDGE_REENTRANT_IMPORT`; the Node event loop
cannot finish that asynchronous import while the callback is blocked.

The raw worker protocol regressions are in
`tests/legacy_addon_async_worker.test.cjs`. The shared object/reflection contracts
are documented in `docs/LEGACY-ADDON-OBJECTS.md`. Native fixture and actual runner
acceptance are separate from these Node-only protocol checks. The portable
`tests/legacy_addon_async_runner.cjs` accepts a local runner binary and Chai path;
`TT_ASYNC_ENV=jsdom` repeats in DOM mode, `TT_ASYNC_REUSE=1` exercises cross-file
reuse, and `TT_ASYNC_LIBXML=/absolute/path/to/libxmljs2` adds real SAX callback and
native reentry acceptance. These switches configure the acceptance driver, not the
public test runner.
