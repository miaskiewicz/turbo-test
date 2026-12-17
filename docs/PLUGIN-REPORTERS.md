# Opt-in reporter compatibility

`TURBO_REPORTER_COMPAT=1` enables native equivalents for `jest-junit`,
`jest-html-reporters` and `jest-silent-reporter`. It never discovers or loads
reporter packages. Installing these packages alone changes nothing. The same
flag and reporters work in Jest and Vitest test modes.

```sh
TURBO_REPORTER_COMPAT=1 turbo-test --reporter jest-junit tests/example.test.ts
TURBO_REPORTER_COMPAT=1 turbo-test --reporter html --outputFile reports/tests.html
TURBO_REPORTER_COMPAT=1 turbo-test --reporter silent
```

With the flag off, all v0.8.10 defaults remain: `--reporter junit` emits the
existing Vitest-style XML to stdout unless `--outputFile` is given. Unknown
reporters, including `html`, keep the historical text fallback. With the flag
on, `junit` and `jest-junit` select the Jest-compatible naming/output mode;
`html`/`jest-html-reporters` and `silent`/`jest-silent-reporter` are aliases.
Unknown reporter names fail with usage exit code 2 in this mode.

## JUnit options

`--outputFile` wins over `JEST_JUNIT_OUTPUT_FILE`, which wins over
`JEST_JUNIT_OUTPUT_DIR` plus `JEST_JUNIT_OUTPUT_NAME` (defaults `.`/`junit.xml`).
Output paths support `<rootDir>` using `--root`/`TURBO_ROOT`, else the working
directory. Parent directories are made. A final write failure fails the run.

| Environment option | Default / scope |
|---|---|
| `JEST_SUITE_NAME` | `jest tests`, root suite name |
| `JEST_JUNIT_SUITE_NAME` | `{title}`, first enclosing describe |
| `JEST_JUNIT_CLASSNAME` | `{classname} {title}` |
| `JEST_JUNIT_TITLE` | `{classname} {title}` |
| `JEST_JUNIT_ANCESTOR_SEPARATOR` | one space |
| `JEST_JUNIT_ADD_FILE_ATTRIBUTE` | `false`, accepts `true`/`false` |
| `JEST_JUNIT_REPORT_TEST_SUITE_ERRORS` | `false`, accepts `true`/`false` |

Templates accept `{classname}`, `{title}`, `{filepath}`, `{filename}` and
`{suitename}`. As in jest-junit 17, each placeholder is replaced once. Unknown
or unclosed placeholders fail clearly. File names use the runner's display
path (`--root` controls it). Dynamic template functions and project display
names are unsupported. XML text/attributes are escaped and invalid XML control
characters removed.

Skipped/pending cases get `<skipped/>`. The pinned jest-junit 17 oracle emits
TODO testcases without `<skipped/>` and excludes TODO from suite/root counters;
this opt-in follows that quirk. Ordinary `junit` when the flag is off retains
its existing TODO-as-skipped behavior. Failed test messages remain failures.
Load/collection failures keep a failing process exit code. Like jest-junit,
they need `JEST_JUNIT_REPORT_TEST_SUITE_ERRORS=true` for a synthetic `<error>`
case in XML. No such error is converted to a passing run. Hook/file/run-level
errors beside collected tests also get synthetic error cases and error counters;
this keeps runner-specific failures visible even when individual tests passed.

## HTML options

`--outputFile` wins over `JEST_HTML_REPORTERS_PUBLIC_PATH` plus
`JEST_HTML_REPORTERS_FILE_NAME` (defaults `.`/`jest_html_reporters.html`).
`JEST_HTML_REPORTERS_PAGE_TITLE` sets the escaped title (default `Test Report`).
The artifact is a self-contained HTML test-result table with file/test names,
pass/fail/skip/TODO status, milliseconds, assertion failures and load errors.
Guest strings are escaped; they do not become HTML/script. It is a test report,
not an HTML coverage report. Each run replaces its output; it does not merge
old results. A crash placeholder says the run did not complete.

This supports the useful result/path contract, not the upstream interactive
React UI, attachments, images, browser auto-open, merged reports, coverage
links or custom metadata. Default title differs from upstream's empty title.

## Silent options

Silent mode prints no passing-task lines, guest console output, or summary.
Failed cases and load/file errors still print to stderr and keep the normal
failure exit code. `JEST_SILENT_REPORTER_DOTS` prints one dot per completed file;
`JEST_SILENT_REPORTER_SHOW_PATHS` prints the path before a failed file. These accept
only `true`/`1` (on) or `false`/`0`/empty (off); other values fail. This intentionally
differs from upstream's truthy-string behavior, where even `false` enables an option. Snapshot
and run-level failure exit codes stay with the runner. The upstream reporter's
custom snapshot status text is not replicated. `--outputFile` is unsupported
for silent mode and fails clearly.

## Limits and checks

Only the documented environment options are supported. Other options under
that reporter's `JEST_JUNIT_`, `JEST_HTML_REPORTERS_`, or
`JEST_SILENT_REPORTER_` prefix fail clearly. Reporter tuples, option callbacks,
package.json reporter configuration and external reporter classes are not
loaded; use the explicit CLI reporter and environment options above. With the flag
on, a selected config that declares `reporters` fails before guest tests instead of
silently dropping reporter tuples/options. Parsed config metadata is shared with the
transform opt-in when both are enabled, so this check does not evaluate it twice. This
keeps a real installed plugin available to Jest without replacing its files or
pretending to run arbitrary third-party reporter code.

Pinned fixtures live in `tests/data/reporter_plugins`: Jest 30.5.2,
jest-junit 17.0.0, jest-html-reporters 4.0.0 and jest-silent-reporter 0.6.0.
`npm ci --prefix tests/data/reporter_plugins --ignore-scripts` installs their
isolated oracle graph. `node tests/data/reporter_plugins/oracle.cjs <output>`
runs real Jest/reporters against pass, assertion-fail, skip, TODO and load-error
fixtures and verifies options/exit codes. Then
`TURBO_CHAI=<absolute chai/index.js> node tests/data/reporter_plugins/verify-native.cjs <fresh binary> <output>`
runs the native adapter with those real packages still installed, including
flag-off checks. `cargo test --locked --test reporter_plugins` covers native
paths, overwrite/reset, unsupported modes/options, output failures and quiet
console behavior. `cargo test --locked --lib plugin_reporters` covers rendering
and template/escaping boundaries.

## Troubleshooting

An unknown reporter is a usage error only in this explicit mode. Select a CLI
alias above rather than passing a reporter class/tuple in config. An output write
failure fails the run; check the selected output path and directory permissions.
`--coverage-reporter html` produces coverage, not this HTML test report. Silent
mode still shows failures on stderr; it must not turn a failed run green.
