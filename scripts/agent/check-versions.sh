#!/usr/bin/env bash
# check-versions.sh — verify all five manifest/lock root versions and the newest changelog entry.
#
# These are the files CI's release-guard reads on a tag: a release where they disagree
# is a bug (CLAUDE.md). Also grep for suspicious drift in CHANGELOG.md's newest section
# heading. Exits non-zero on any mismatch.
#
# Usage: scripts/agent/check-versions.sh [--help]
set -euo pipefail

if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
  sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
  exit 0
fi

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

version=$(node scripts/release-preflight.cjs versions "$ROOT")
echo "All five manifest/lock versions: $version"
changelog_v=$(grep -E '^## \[[0-9]+\.[0-9]+\.[0-9]+\]' CHANGELOG.md | head -n1 | sed -E 's/^## \[([^]]+)\].*/\1/')
if [[ "$changelog_v" != "$version" ]]; then
  echo "error: newest CHANGELOG.md entry ($changelog_v) != $version" >&2
  exit 1
fi
echo "CHANGELOG.md newest: $changelog_v"
