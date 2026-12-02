#!/usr/bin/env bash
# build-release.sh — cargo build --release, then place the binary where cli.js looks for it.
#
# Uses a per-session CARGO_TARGET_DIR under the scratchpad (or $TMPDIR) so parallel
# sibling sessions don't thrash the shared target/ dir. Honors explicit matching
# RUSTY_V8_* SDK inputs; it does not select or guess a cached archive.
#
# Usage: scripts/agent/build-release.sh [--help]
set -euo pipefail

if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
  sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
  exit 0
fi

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

# Honor explicit RUSTY_V8_* inputs; never guess an archive from an older engine.
# Published fork builds use their own verified SDK resolution.

if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
  BASE="${TMPDIR:-/tmp}"
  export CARGO_TARGET_DIR="$BASE/turbo-test-agent-target-$$"
  mkdir -p "$CARGO_TARGET_DIR"
fi
echo "CARGO_TARGET_DIR=$CARGO_TARGET_DIR"

node scripts/npm-build.cjs
