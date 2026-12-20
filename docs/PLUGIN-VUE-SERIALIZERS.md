# Opt-in Vue and snapshot compatibility

## Vue SFC compatibility (#502)

Existing `TURBO_VUE=1` behavior stays unchanged. Installing `@vitejs/plugin-vue`
does not enable either loader. Use both flags for the additional forms:

```sh
TURBO_VUE=1 TURBO_VUE_COMPAT=1 turbo-test
```

The compatibility mode uses the tested project's actual Vue 3 compiler. It adds
relative external normal-script, template and style blocks, template preprocessing
(including Pug), style preprocessing (including Sass/SCSS), and named/default CSS
modules. Install each preprocessor in that project. Missing files, missing
preprocessors, invalid syntax, invalid flag values, and unsupported script languages
fail explicitly. `TURBO_VUE_COMPAT=0` or an unset value preserves the existing loader.
An external normal script stays a real imported module, so its imports resolve from
its own directory. External template asset imports are rebased to their source file.
External blocks use local relative `src` paths; package/absolute `src` paths are not
supported. Vue's compiler still rejects external `script setup` blocks.

CSS-module names and generated CSS come from Vue's real asynchronous compiler, not
mock class names. Both `$style` and `<style module="theme">` maps are attached to the
component. The current style-injection mechanism remains in use. This is not a full
Vite CSS pipeline: CSS asset-URL rewriting and arbitrary Vite hooks are not provided.

External block and preprocessor dependencies can change without changing the SFC.
Compatibility mode bypasses the existing in-process SFC compile memo so such edits
do not reuse stale output. The normal mode keeps its existing cache.

With both Vue flags, the compiler's coverage mode retains genuine Vue script and
HTML-template source maps, offsets inline template locations back into the SFC,
and retains external HTML template paths. Real esbuild lowering composes those
maps into the final ESM/CJS map. Intermediate generated TypeScript and its raw
lowering map remain available to the native coverage pipeline so branch arms are
counted before projection. Generated Vue scaffolding, styles, and loader helpers
stay unmapped; they are not reported as authored SFC code. External normal scripts
remain real modules and use their ordinary module coverage.

Preprocessed template coverage fails clearly when no original preprocessor map
exists. Vue 3.5.45's Pug compiler map refers to generated HTML, not the original Pug;
this mode refuses to relabel those positions as Pug coverage. Ordinary Pug tests
still run. Coverage without `TURBO_VUE_COMPAT=1` retains the previous explicit
unsupported error. CSS itself is not JavaScript coverage.

With `--coverage-all` and an include glob containing `.vue` files, unused SFCs are
compiled through the same map pipeline and retain zero hits for authored code.
A compiler or map failure makes coverage fail, rather than dropping the file from
the denominator. Existing per-file coverage-ignore directives still apply.

The native decision inventory retains both conditional outcomes, including the
false outcome of a template `v-if`. The pinned Vitest V8 oracle currently reports
only one template outcome for that case; its raw counters are retained in
`docs/evidence/plugin-vue-serializers/vue-coverage-oracle.lcov`. No native outcome is
removed merely to match that upstream denominator. Generated render/setup wrapper
declarations remain unmapped and are not presented as authored functions.


## Real snapshot serializers (#500)

Manual `expect.addSnapshotSerializer` and config `snapshotSerializers` already work
with the three tested real packages. Those paths remain available with the flag off.
The opt-in convenience mode loads the selected real installed packages before tests:

```sh
npm install --save-dev jest-serializer-html vitest-react-serializer vue3-snapshot-serializer
TURBO_SERIALIZER_COMPAT=html,react,vue turbo-test
```

Values are `html`, `react`, and `vue`, separated by commas. Select just the packages
you need. Package discovery alone enables nothing; `1` and unknown names are errors.
A selected missing dependency fails clearly. Real plugin options and APIs remain
upstream-owned; this flag does not add a substitute formatter or virtual package.
React's async module/WASM initialization is awaited before running tests.

Manual/config serializers retain priority. Among automatic selections, later names
win, matching serializer registration order. Repeated names are deduplicated. A
plugin already registered by object identity is kept in its existing position. On
a subsequent file/run the automatic registrations are removed before the current
selection is installed; disabling the flag leaves manual registrations alone.
If HTML and Vue serializers are both selected, they both recognize HTML strings;
put the desired formatter last. Package configuration globals (for example
`vueSnapshots`) continue to be handled by the real package.

## Tests and exact versions

The oracle fixture pins Vue **3.5.45**, `@vitejs/plugin-vue` **6.0.11**, Vitest
**5.1.2**, `jest-serializer-html` **7.1.0**, `vitest-react-serializer` **1.3.3**,
`vue3-snapshot-serializer` **2.13.4**, React/ReactDOM **19.2.0**, Sass **1.97.1**,
Pug **3.0.3**, esbuild **0.28.2**, and `@vitest/coverage-v8` **5.1.2**. Its committed npm lock pins all transitive packages.

```sh
npm ci --prefix test/fixtures/plugin-vue-serializers
node --test test/vue-transform.test.mjs tests/oracles/plugin-vue-serializers.test.mjs tests/oracles/plugin-vue-helper-units.test.mjs tests/oracles/plugin-vue-maps.test.mjs
node test/fixtures/plugin-vue-serializers/node_modules/vitest/vitest.mjs run --root test/fixtures/plugin-vue-serializers
TURBO_TEST_BIN=/absolute/path/to/fresh/turbo-test node --test tests/oracles/plugin-vue-native.test.mjs
```

The last command needs the ordinary native runner's `TURBO_CHAI` and
`TURBO_ESBUILD` environment inputs when invoked directly, as in BUILDING.md.
These are focused oracles; they do not prove all Vite plugin or serializer options.
See [recorded evidence](evidence/plugin-vue-serializers/results.json).

## Vue setup example and troubleshooting

```sh
npm install --save-dev vue@3.5.45 pug@3.0.3 sass@1.97.1
TURBO_VUE=1 TURBO_VUE_COMPAT=1 npx turbo-test
```

For example, `Component.vue` can use local external blocks:

```vue
<script src="./component.js"></script>
<template src="./template.pug" lang="pug"></template>
<style src="./theme.scss" module lang="scss"></style>
```

The script must export a Vue component and each external file must exist. Import
that SFC from a normal test as `import Component from './Component.vue'`; it is a
real component, not a stub. A missing preprocessor needs a project dependency.
An unsupported Pug coverage-map error is intentional: ordinary compilation works,
but generated HTML positions must not be relabeled as original Pug source.

For serializer setup, the install/flag command above selects real project packages.
Use `expect(value).toMatchSnapshot()` in a test. Missing packages or unknown names
fail explicitly. If a string uses the wrong formatter, check selection order and
manual/config priority. A selected plugin's own options and errors remain upstream
behavior; the flag does not make all object types serialize identically.
