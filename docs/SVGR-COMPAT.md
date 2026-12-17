# SVG React transform (issue #503)

The default `icon.svg?react` import still returns the existing content-free,
render-safe component. Installing `vite-plugin-svgr` does not change it.
Ordinary SVG and `?url` imports keep their existing asset behavior.

Set `TURBO_SVGR=1` to compile the actual SVG using the project's real SVGR:

```sh
npm install --save-dev @svgr/core@8.1.0 @svgr/plugin-jsx@8.1.0 esbuild@0.28.2
TURBO_SVGR=1 turbo-test
TURBO_SVGR=1 TURBO_SVGR_OPTIONS='{"ref":true,"titleProp":true}' turbo-test
```

A project with `vite-plugin-svgr` may use its installed compiler dependencies
instead. React must resolve from the SVG's project. The opt-in compiler requires
Node (the launcher's current Node by default; `TURBO_NODE_EXECUTABLE` may override
it). No packages are installed at runtime. Missing packages, invalid SVG and
invalid options become explicit module load errors; compilation never falls back
to the content-free stub.

`TURBO_SVGR_OPTIONS` is a JSON object. Supported SVGR options are `dimensions`,
`expandProps`, `icon`, `ref`, `memo`, `titleProp`, `descProp`, `svgProps`,
`replaceAttrValues`, `exportType` and `namedExport`. Default export is SVGR's
normal default. Unlike the old stub, it does not also invent a `ReactComponent`
export; request `{"exportType":"named","namedExport":"ReactComponent"}`
when that export is required. Boolean options require booleans. `expandProps`
accepts `true`, `false`, `"start"` or `"end"`; `icon` accepts a boolean, string
or finite number. `svgProps` and `replaceAttrValues` require string-valued JSON
objects. `exportType` is `"default"` or `"named"`; `namedExport` must be a nonempty
ASCII JavaScript identifier. Invalid values fail explicitly. This is intentionally
stricter than upstream's unchecked/coerced values (for example `ref:"yes"`,
`expandProps:"garbage"` or `exportType:"wrong"`). SVG children, attributes, props and refs come from
the upstream transform. The generated module binds to the SVG project's React
instance using the runner's resolved React path (including configured aliases),
even when its cache is outside that project.

This path uses classic React JSX lowering. It does not execute Vite hooks,
read `.svgrrc`, run custom Babel/SVGO plugins, or consume a Vite plugin's options.
Pass the supported options explicitly. Unknown option keys fail, including
`plugins`, `template`, `jsxRuntime` and `svgo`. No SVG source coverage-map parity
is claimed. New behavior is active only for `.svg?react` (also the existing
`?react&...` form), with `TURBO_SVGR=1`.

## Checks

The fixture at `tests/data/svgr_503` pins `vite-plugin-svgr` 5.2.0, SVGR core/JSX
8.1.0, esbuild 0.28.2 and React/ReactDOM 19.3.1 in its lockfile. Run:

```sh
npm ci --prefix tests/data/svgr_503
npm test --prefix tests/data/svgr_503
cargo test --locked --test svgr_503
```

The Node oracle calls the real Vite plugin and compares rendered output for
attributes, nested children, escaping, prop overrides, title/description,
refs, named exports and memo. It also checks ignored plain/URL imports,
malformed SVG/options, option isolation, changed source and missing dependencies.
The native regression checks opt-in/off behavior, coexistence with installed
packages, legacy stub/plain URL behavior, errors, ref/export options and source
changes with a warm cache. The native regression needs the fixture install above.

## Import example and troubleshooting

```tsx
import Icon from './icon.svg?react';
import { expect, test } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
test('real SVG content', () => {
  expect(renderToStaticMarkup(<Icon title="Save" />)).toContain('<svg');
});
```

If the component is content-free, check `TURBO_SVGR=1` and the `?react` suffix.
A plain `.svg` import remains an asset. Missing compiler errors need real project
SVGR dependencies, not a global install. A missing `ReactComponent` export needs
explicit named-export options above. Invalid JSON/options fail instead of silently
falling back; `.svgrrc` and Vite plugin options are not read by this mode.

## Validation receipts

The [pre-change baseline](evidence/issue-503/baseline.json) records the old
content-free component stub. Real upstream oracle output and source-bound helper
results remain under `docs/evidence/issue-503/`. The completed native and strict
changed-code gates are recorded in [the aggregate receipt](evidence/opt-in-0811-coverage.json);
older Node range reports do not establish strict branch coverage. Native regression
commands and the required real fixture packages are listed above.
