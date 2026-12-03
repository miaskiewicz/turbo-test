#!/usr/bin/env bash
# Compatibility entry point; Node handles native filenames and Cargo target directories.
set -euo pipefail
exec node "$(dirname "$0")/npm-build.cjs" "$@"
