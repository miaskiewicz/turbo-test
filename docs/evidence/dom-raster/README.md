# React component capture acceptance

Historical, source-bound raster acceptance. The module coverage and UI counts below
describe the saved builds, not the current release graph or its coverage floor. See
[0.8.10 release notes](../../RELEASE-NOTES-v0.8.10.md) for later validation requirements.

`component.test.jsx` mounts a real React component with `createRoot`/`act`, starts
a green initial capture, performs a real click on its ordinary role-button
container, then paints the updated red state. Awaiting the initial capture after
the click exercises synchronous freeze. PNG signatures/dimensions and repeat
output are asserted. `inspect_png.py` additionally checks decoded pixel changes,
bounds and green/red background colors; it needs Pillow.

This consumer is an optional local acceptance fixture, not part of the default
suite. It requires React and react-dom installed in a consumer project; it does
not add either dependency to turbo-test. The local test uses the public
`@miaskiewicz/turbo-test/raster` subpath from a packed/extracted npm tarball and a
separately built `dom-raster` runner. It does not load a browser or modify the UI
or payroll benchmark checkout.

Example prepared local run (adjust the runner/chai path for another checkout):

```sh
cd /private/tmp/tt-raster-component-fixture
TURBO_DOM_RASTER=1 \
TURBO_CHAI=/Users/grzegorz/github-flux/turbo-test/node_modules/chai/index.js \
/private/tmp/tt-dom-raster-enabled --jobs 1 component.test.jsx
python3 /private/tmp/tt-dom-raster/docs/evidence/dom-raster/inspect_png.py
```

Artifacts are `/private/tmp/tt-raster-component-before.png`,
`/private/tmp/tt-raster-component-after.png` and
`/private/tmp/tt-raster-component-pixels.json`. The role-button is intentionally a
styled `<div>`: native form controls remain outside the restricted first milestone.

Final feature-runner acceptance passed 1/1 tests. The retained 360×200 images
changed 48,627 of 72,000 pixels after the click, within `[12,12,344,188)`.
At `(20,20)` the background changed from RGBA `(229,248,235,255)` to
`(255,228,230,255)`; outside the component it remained white. See `pixels.json`
and `component-run.txt`. The parent reviewer visually inspected both images.
The binary was built from base `02038f8` plus this isolated feature patch; the
separate later runner performance change is not attributed to this evidence.

The post-review combined release source was rebuilt with all five adversarial-review fixes.
`merged-provenance.json` and `merged-component-run.json` record that binary and its repeated
component acceptance. Both retained PNGs are from this merged rerun, with unchanged pixel
metrics. `topology-review.test.js` additionally verifies that the public helper refuses
paragraph/table nesting that an HTML parser would repair. The earlier `provenance.json`
is retained as historical isolated-feature evidence, not substituted for the merged proof.

Focused LLVM coverage passed 201/201 production module lines (100%), 13 unit and 2 native
integration checks, without changing the 99.80 threshold. See `coverage-summary.json`,
`coverage-report.json` and `coverage-run.txt`; this is module-only coverage.

Raster was subsequently enabled in Cargo default features. `standard-build.json` records
the normal (no explicit feature flags) build, matching npm tarball, runtime on/off checks
and all 7,526 UI tests passing with capture disabled. Older feature-disabled evidence
remains applicable to custom `--no-default-features` builds. Production raster code did not
change, so the focused coverage report remains applicable.
