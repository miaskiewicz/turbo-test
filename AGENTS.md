# Agent workflow

Follow [CLAUDE.md](CLAUDE.md) for build, test, source ownership and release rules.
Use [docs/AGENTS.md](docs/AGENTS.md) for the shared source/SDK and verification workflow.

## Performance work

Read [performance profiling](docs/PERFORMANCE-PROFILING.md) and
[the performance tools](scripts/perf/README.md) before measuring or changing hot paths.
Use the reusable `scripts/perf/profile.py` commands for native/V8 stacks and resource data.
Keep diagnostic builds out of A/B timing decisions. Freeze the ordinary release control,
source/SDK, full test inventory, worker count and cache policy; retain every measured run.
Validate per-file correctness, not just totals. Never hide failures or drop tests to gain speed.

Save compact profile JSON plus its Markdown interpretation in `docs/evidence/perf-<label>/`.
Keep raw profiles in a persistent directory or retained artifact and record their location.
Historical profiles apply only to their recorded source and graph. Recapture after material changes.
