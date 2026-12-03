# Opt-in restricted DOM fixture painting

This experimental add-on paints a frozen ordinary light-DOM fixture using
`turbo-dom-raster`. It is a synthetic native render, not a browser screenshot or
a promise of Chrome pixel parity. Normal test execution does no raster work.

Standard npm binaries include raster support. Enable it for a run:

```sh
TURBO_DOM_RASTER=1 npx turbo-test
```

No custom Rust build is required for the standard package. Runtime opt-in is still
required: without it no capture callbacks are installed and no capture, layout,
font initialization, decode or painting occurs. Importing the helper is inert.
Custom minimal builds may exclude the dependency with
`cargo build --release --no-default-features`. To build standard support from source,
use `cargo build --release`; refresh the platform binary used by `cli.js` afterward.
The v0.8.8 release branch is not yet a published npm release; local consumers need
its packed npm package and matching binary until publication.

```js
// @vitest-environment jsdom
import { captureDOM } from '@miaskiewicz/turbo-test/raster';
import { writeFileSync } from 'node:fs';

it('paints a static fixture', async () => {
  document.body.innerHTML = '<div class="box">Hello</div>';
  const png = await captureDOM(document, {
    css: 'body{margin:0}.box{width:80px;height:30px;background:red;color:white}',
    viewport: { width: 100, height: 50 },
  });
  writeFileSync('box.png', png);
});
```

`captureDOM` validates and freezes synchronously before returning its Promise.
Later document mutations do not alter that capture. Painting happens in a later
microtask on the same worker thread, not a background thread. The result is PNG
bytes (`Uint8Array`). It does not automatically create artifacts or compare/update
goldens. Give files unique names across parallel tests. Existing text snapshot
matchers do not become image matchers.

The first milestone deliberately accepts only a live browsing-context HTML
Document with ordinary static HTML text/container elements. It rejects shadow roots (including closed
roots), popover elements (open or closed), form controls, canvas, frames, SVG/MathML, style/link/script nodes and
inline styles/CSSOM overrides, adopted stylesheets and animation presentation state.
Detached documents (including XML documents) are unsupported. Its explicit
`css` is the entire effective fixture stylesheet. The serialized snapshot must roundtrip through the HTML parser with
identical document compatibility mode and ordered native node kinds, parentage,
namespaces, names, attributes and text. API-created invalid nesting (for example a div inside a paragraph or a
foster-parented table child), merged adjacent text nodes and other parse repairs
are refused rather than painting a different DOM. This check does not mutate the
live document. CSS resource references, at-rules, comments, escapes, functional values,
transforms, filters, masks, blending, animations and interactive pseudo-classes
are unsupported and fail. Native painter support for other static declarations
still has synthetic-renderer limitations; acceptance is not CSS feature parity.

CSS imports and CSS Modules are currently stubs in turbo-test: imported class
names may work while no stylesheet is installed. The add-on does not recover
those styles or run Sass/PostCSS/Vite plugins. Supply fixture CSS explicitly
(`?raw` can import plain CSS text). It performs no network requests or filesystem
asset discovery. Images, custom fonts and canvas content are not supported in
this first milestone. Bundled fonts and scale 1 are fixed for reproducibility.

Viewport axes must be integers from 1 to 4096; area must not exceed 4,194,304 pixels.
Frozen HTML and CSS are each limited to 1 MiB, DOM depth to 128 and node count to
10,000. Inputs exceeding a limit fail rather than clamping or changing layout.
Use the same binary, viewport, fixture and CSS for deterministic comparisons.

Future milestones are a shared trusted full-state native capture adapter,
explicit assets/fonts, retained composed-tree scene selection and an image-golden
matcher with actual/expected/diff artifacts and CI-safe update semantics. Those
features are not provided by this restricted API.

## Focused acceptance checks

```sh
node --test test/raster.test.cjs
cargo test --locked --lib dom_raster
cargo test --locked --test dom_raster
cargo test --locked --no-default-features --test dom_raster
```

The feature-enabled integration check covers a real runner, default-disabled
callbacks, PNG output, synchronous freeze, forged/non-document arguments,
detached XML, adopted sheets, script animation, live form state and closed shadow
roots. The custom feature-disabled build check verifies no raster callbacks are registered;
`cargo tree --no-default-features -e normal` must contain no `turbo-dom-raster`.
