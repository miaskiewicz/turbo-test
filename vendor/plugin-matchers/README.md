# Pinned upstream matcher bundles

Rebuild with node scripts/build-plugin-matchers.mjs after npm ci in the pinned
fixture tests/data/plugin_matchers. This is actual upstream code bundled for the
runner's explicit opt-ins. There are no pretend matcher implementations.

inventory.json records bundle hashes and all 36 bundled package versions.
licenses/ retains each package license. THIRD_PARTY_LICENSES.txt combines them;
the top-level THIRD_PARTY_NOTICES.md also includes this full text so npm binary
distributions ship it. Node-only oracle dependencies are not embedded.

Emotion embeds real pretty-format 27.5.1 DOM plugins. Its automatic snapshot
serializer is installed separately to avoid duplicate registration when a project
already configures the real Emotion serializer.

All handwritten registration/reuse branches live in src/plugin_matcher_install.js;
bundle entries only call that adapter. The owned adapter has direct unit coverage.
