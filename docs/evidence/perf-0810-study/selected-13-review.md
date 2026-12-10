# Selected 1 + 3: coverage and one review round

The user selected only direct Jest mock-state construction and the bounded TS leaf-config
memo. Buffer, source-LRU and bytecode changes are excluded. The code is integrated on
`release/0.8.10`; this does not authorize or claim main merge, tagging or publication.

## Coverage before review

The first measured pass passed 862 tests but found three untested Rust outcomes (17/20).
Behavior checks now cover a fresh ctime despite old mtime, an observed generation change
during reading, and updating an existing key in a full 128-entry memo. Inline tests moved
into the separate test module used by this repository; no production branch was excluded.
The next pass reached Rust20/20 and JavaScript2/2 before the formal review started.

## One adversarial review and follow-up

Reviewed exact selected source and its callers: Jest state keys/order/descriptors, independent
arrays, clear/reset and replacement, call receivers and Promise settlement; Vitest getter
and settlement behavior; config projection, canonical paths, inheritance, malformed/missing
files, generation invalidation, races and bounded cache behavior. No production defect
was found. Added a semantic regression for warmed-cache atomic replacement and symlink
retarget. The cache deliberately falls back to normal parsing for recent/future timestamps,
unsupported non-Unix stamps and any extends property. It is not a content-hash cache or
a guarantee against a filesystem that reports stale metadata. Full-cache misses fall back
to parsing rather than growing memory without bound. No performance shortcut was added
in review, so timing remains tied to the exact earlier binary rather than relabeled.

Final verification: 863 library tests plus two integration tests pass; the latter execute
Jest17 and Vitest6 fixture cases in both native DOM and Node environments. Changed
production branches remain Rust20/20 and JS2/2. Strict Clippy (`--lib --tests -D warnings`),
Rust/JS complexity <=7, formatting and diff checks pass. See the
[source-hash/counter receipt](selected-13-changed-branches.json).

These are local macOS branch measurements, not proof of the separate whole-source Linux
99.75% Tarpaulin gate or the four-platform release matrix. Final registry migration,
integrated consumer checks and package/CI gates remain publication preparation work.
Raw red/green profiles and logs are retained at
`/Users/grzegorz/github-flux/turbo-test/.local-work/app-perf-0810/coverage-selected13-v1`.
