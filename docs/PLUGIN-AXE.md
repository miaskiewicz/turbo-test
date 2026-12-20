# Accessibility checks (opt-in)

`TURBO_AXE=1 turbo-test --environment turbo-dom` installs
`expect(...).toHaveNoViolations()` and enables fallback `jest-axe`, `vitest-axe`
and `vitest-axe/matchers` APIs when those packages are absent. `true` also enables
it; `0`/`false` disable it. Other values fail. Discovery alone enables nothing.
Existing installed plugins always resolve before these fallbacks.

The fallback requires the project's real installed `axe-core`; install it or the
real upstream plugin. Missing engines fail explicitly. No accessibility engine,
result or successful audit is fabricated.

```js
import { axe } from 'vitest-axe'
const results = await axe('<button>Save</button>', {
  runOnly: { type: 'rule', values: ['button-name'] },
})
expect(results).toHaveNoViolations()
```

`configureAxe(defaultOptions)` accepts genuine axe global configuration and run
options. Per-call options merge with defaults, including indexed array merging.
Engine rule errors/rejections propagate. HTML strings and detached elements are
mounted temporarily; the prior body is restored on completion or engine failure.
Already attached elements are audited in place. The Jest fallback disables the
engine's color category by default, matching jest-axe; Vitest does not. This does
not promise that all layout-dependent rules work in an offline DOM.

The matcher supports `.not`, real violation diagnostics (rule id, target, markup,
failure summary) and `toolOptions.impactLevels`. Invalid result shapes throw.
Its diagnostic text is intentionally simpler than the upstream colored report.
Installed matchers may still be registered explicitly; they replace this one.
The flag adds no fake timers, DOM resets or automatic rule suppression.

## Producer dependency

Historical candidate `d4d16b9f0` lacked `window.screen`, causing real axe-core
environment reporting to fail. The runner shipped no screen fallback. Producer
source `d8ded834bfb8b4070e8b0e0b3f8aed0ebc78d259` fixes that native property.

Actual native runner source `1aff4c6` built against that producer passes four
isolated real-engine checks: installed Jest/Vitest plugins, and engine-only
Jest/Vitest fallbacks. Good and bad markup, configuration, rejection and body
restoration all pass without a screen injection. The immutable binary hash and
exact dependency/source evidence are in
[the D8 receipt](evidence/plugins-canvas-axe/d8-native-axe.json). Later producer
changes require their own affected checks; this is not a blanket final-pin claim.

Pinned comparisons cover `image-alt` and `button-name`, real pass/fail results,
configuration precedence, invalid rule errors and body restoration. They are not
an audit of all axe rules, all reporters or all browser APIs. Concurrent audits
and frame/layout/color behavior retain the genuine engine/platform's limits.

See [the pinned oracle fixture](../tests/data/plugin_canvas_axe_oracle/README.md)
and [validation scope](evidence/plugins-canvas-axe/README.md).

## Setup and troubleshooting

```sh
npm install --save-dev axe-core@4.10.3
TURBO_AXE=1 npx turbo-test --environment turbo-dom
```

Use the JavaScript example above in a normal test body. A missing `axe-core` error
needs the real engine installed in the tested project; the flag does not download
one. A `screen` error from the old d4 candidate needs the verified producer fix,
not a setup-file screen shim. Rule violations are actual failed audits: fix the
markup or explicitly select appropriate real engine rules. Layout-dependent
results need browser validation; no automatic rule suppression is added.
