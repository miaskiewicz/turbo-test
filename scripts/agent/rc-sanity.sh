#!/usr/bin/env bash
# rc-sanity.sh — correctness sanity for a turbo-dom RC: run the turbo-test DOM-env
# suites in the Flux consumer apps + the flux-apis backend jest suite, with the
# turbo-test binary this repo builds (bin/ or target/release, via cli.js), and
# print per-repo pass/fail counts. Exits non-zero if any suite fails.
#
# Usage: scripts/agent/rc-sanity.sh [app ...]
#   With no args, runs the four DOM apps + flux-apis. Each named app overrides that.
# Env:
#   FLUX_APPS_DIR   parent dir holding the app checkouts (default: $HOME/github-flux)
#   SKIP_FLUX_APIS  set to 1 to skip the flux-apis backend jest leg
set -uo pipefail

if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
  sed -n '2,11p' "$0" | sed 's/^# \{0,1\}//'
  exit 0
fi

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
CLI="$ROOT/cli.js"
APPS_DIR="${FLUX_APPS_DIR:-$HOME/github-flux}"
DOM_APPS=("${@:-payroll-app standalone-chat-app website-global ui-design-components}")
read -r -a DOM_APPS <<< "${DOM_APPS[*]}"

fail=0
echo "turbo-test RC sanity — node $(node --version), $(date)"
echo "binary via $CLI (bin/ or target/release)"

for app in "${DOM_APPS[@]}"; do
  d="$APPS_DIR/$app"
  if [[ ! -d "$d" ]]; then echo "  $app: MISSING ($d)"; fail=1; continue; fi
  out=$(cd "$d" && TURBO_CHAI="$d/node_modules/chai/index.js" node "$CLI" 2>&1); st=$?
  files=$(printf '%s\n' "$out" | grep -iE 'Test Files' | tail -1 | tr -s ' ' | sed 's/^ *//')
  tests=$(printf '%s\n' "$out" | grep -E '^ *Tests? +[0-9]' | tail -1 | tr -s ' ' | sed 's/^ *//')
  printf '  %-22s exit=%s | %s | %s\n' "$app" "$st" "$files" "$tests"
  [[ $st -ne 0 ]] && fail=1
done

if [[ "${SKIP_FLUX_APIS:-0}" != "1" ]]; then
  d="$APPS_DIR/flux-apis"
  if [[ -d "$d" ]]; then
    rep="$(mktemp).json"
    (cd "$d" && TZ=UTC TURBO_LEGACY_ADDON_BRIDGE=1 TURBO_LEGACY_ADDON_PACKAGES=libxmljs2 \
      node --max-old-space-size=4096 "$CLI" --jobs 4 --compat jest --environment node \
      --silent --reporter json --outputFile "$rep") >/dev/null 2>&1; st=$?
    line=$(node -e "const r=require('$rep');console.log('files:'+r.numTotalTestSuites+' suitesFail:'+r.numFailedTestSuites+' tests:'+r.numTotalTests+' pass:'+r.numPassedTests+' fail:'+r.numFailedTests)" 2>/dev/null) || line="(no report)"
    printf '  %-22s exit=%s | %s\n' "flux-apis (jest)" "$st" "$line"
    [[ $st -ne 0 ]] && fail=1
    rm -f "$rep"
  else
    echo "  flux-apis: MISSING ($d)"; fail=1
  fi
fi

[[ $fail -eq 0 ]] && echo "RC sanity: ALL GREEN" || echo "RC sanity: FAILURES above"
exit $fail
