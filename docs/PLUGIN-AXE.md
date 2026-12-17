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

The exact tested candidate `d4d16b9f0` lacks `window.screen`. Genuine axe-core
fails while generating environment metadata. The fallback reports this gap
clearly. The same pinned good/bad checks pass with real Jest/Vitest jsdom, and a
diagnostic-only screen injection isolates the missing host property in the
native candidate. The runner ships no screen fallback. A verified producer fix
and actual-archive good/bad rerun are required before claiming native end-to-end
axe support. Direct installed plugins keep their own original error behavior.

Pinned comparisons cover `image-alt` and `button-name`, real pass/fail results,
configuration precedence, invalid rule errors and body restoration. They are not
an audit of all axe rules, all reporters or all browser APIs. Concurrent audits
and frame/layout/color behavior retain the genuine engine/platform's limits.

See [the pinned oracle fixture](../tests/data/plugin_canvas_axe_oracle/README.md)
and [validation scope](evidence/plugins-canvas-axe/README.md).
