# Local pre-publish checks, December 10

This [phase-labelled receipt](prepublish-local.json) records local work before the release
PR. It is not a claim that remote CI or publication has completed.

Published DOM 0.8.10 archives, checksums and producer VCS934b67ef were independently
verified. The registry migration preserved dependency versions. A later targeted refresh
replaces four yanked Serde/pin-project-lite lock entries; no other package version changes.
The SDK was restored afresh through the same immutable public helper used in CI.

Full registry Rust checks passed1732/0 before the last byte-identical Tinybench dependency
relocation and lock refresh. Focused checks on the final lock pass868/0, including native
benchmark parity. All nine native DOM fixtures pass52/0 and the Vue oracle passes5/0.
The clean normalized crate builds without node_modules or local Cargo source overrides;
its pinned Tinybench asset and build-identity invalidation have executable guards.

The [five-consumer receipt](selected13-registry-consumers.json) retains92050passes,
0failures and6existing skips on its exact frozen app source and recorded binary. Subsequent
packaging and lock changes do not relabel those runs. Final release checks are tied to the
actual PR/build inputs. The [owned changed-branch gate](registry-final-changed-branches.json)
measures20/20Rust and4/4JavaScript outcomes; the external Tinybench dependency is an
unmodified byte-for-byte asset, not a new experimental implementation. LLVM's retained
multi-object warning is explicit in the receipt. No measured branch was excluded.

Rust/JS complexity <=7, formatting, strict all-target Clippy and five-way version validation
pass. Full required PR CI, including four platforms and Linux99.75%whole-source coverage,
remains mandatory before the actual main merge, tag and publication.
