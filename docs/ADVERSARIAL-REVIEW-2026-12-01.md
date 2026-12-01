# December 1 release adversarial review

The requested review is against release/0.8.8, starting at `7fbd33c`, relative to
main's `82c9c0ff` merge base. No PR was opened. Dependency publication and temporary
pins are unchanged. A second fresh four-reviewer round follows the first fixes.

## First round

Four independent perspectives: native-addon lifecycle skeptic, visual-contract
raster auditor, incremental-CI maintainer, and Node compatibility/performance engineer.
Findings were confirmed by source reads and executed reproductions before fixes.

| Confirmed finding | Reproduced behavior | Narrow fix and retained regression |
| --- | --- | --- |
| Jest global hooks under `--changed` | Changed setup/teardown scripts or imported helpers were skipped while the full run failed | Include both resolved global scripts in the dependency walk; Git-backed controls |
| Teardown and last-run history | Teardown changes were missed; a failing teardown wrote successful history and the next run skipped | Capture teardown imports, run teardown before recording, keep failed runs eligible |
| Copy through a source alias | Recursive copy made output beneath its own source until a bounded filter stopped it; Node rejected before writing | Canonical destination-parent guard before mutation, including symlink aliases |
| Missing copy parents | File and symlink copies failed with ENOENT; Node created the destination directories | Create parents after filter/skip checks; file/link/verbatim and filtered-out controls |
| Blocking idle watch polls | Sixteen empty polls blocked 85 ms; a 20 ms timer took 226 ms, versus about 20 ms in Node | Nonblocking bounded iterator, preserving batches/overflow/errors and removing the intermediate nonempty-batch allocation |
| Foreign Promise owner returns | Same-realm getter worked; foreign-realm or altered-prototype Promise getter failed as an invalid local receiver | Supply native Promise-brand hooks on both sides; spoof/ordinary-thenable controls |
| VM cross-realm intrinsic calls | Native acceptance exposed main-realm Promise.then.call on a VM Promise failing with no-access, while Node passed | Give pristine Node VM contexts the caller token; retain distinct globals and then/catch/finally controls |
| Popover presentation loss | Closed/open live states produced identical frozen markup and PNG despite the open-state change | Reject popover elements and `:popover-open` CSS until presentation capture exists |

A suspected exact-path filtering defect was rejected: actual Vitest 5.1 selected the
same duplicate suffix matches, including canonical absolute input. Production filter
semantics were preserved. The repository's nested development worktrees contaminated
fixture counts; the isolated baseline passed 101 launcher tests plus 45 helper tests
(two optional fixture skips), without changing discovery behavior or expectations.

Node-level RED/GREEN controls before native rebuild: Promise branding 2 failures →
4/4 pass; copy regressions 2 failures → 2/2 pass; raster helper 1 failure → 6/6 pass.
The watcher timing is a targeted event-loop diagnostic, not a full-suite speed claim.
A four-input loaded A/B/B/A mechanism diagnostic observed the 20 ms timer at
204/206 ms before and 23/20 ms after the fix. Other correctness work overlapped;
these are diagnostic observations, not wall/CPU acceptance or a suite speedup claim.
The intentionally throwing fixture and raw binary-specific records are retained in
[evidence](evidence/review-2026-12-01/watch-loaded-abba.json).
The first native gate passed 748 library tests, 23 affected-run integrations, two raster
integrations and five filesystem integrations. Native addon acceptance then exposed the
separate VM intrinsic interoperability issue above; its final rebuilt acceptance now passes 10/10 addon cases in Node and DOM,
2/2 reused-file cases, and the direct VM intrinsic/global-isolation control.
The isolated npm gate passes 101 launcher tests and 49 helper tests (two optional
fixture skips). Strict all-target release Clippy, formatting and complexity <=7 pass.
All-target Clippy also caught an unnecessary clone in an existing launcher regression;
it now passes a borrowed single-item slice.

## Second round

Four fresh reviewers independently inspect language/protocol boundaries, CI history
and failure accounting, visual resources/presentation state, and filesystem/event-loop
lifetimes. Their executed findings and validation will be recorded after fixes; no
completion or safety guarantee is inferred from review alone.

The full Linux coverage gate remains separate. No floor or complexity limit is lowered.
