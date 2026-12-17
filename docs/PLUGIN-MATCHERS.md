# Opt-in upstream matchers

Installing or finding a package does not activate new behavior. These flags load
pinned, real upstream implementations before project setup files. Defaults stay as
before. No project package install is needed for these built-ins.

| Flag | Pinned implementation | Effect |
| --- | --- | --- |
| `TURBO_JEST_DOM=1` | `@testing-library/jest-dom` 8.0.0 | DOM matchers. |
| `TURBO_JEST_EXTENDED=1` | `jest-extended` 7.0.0 | Extended matcher exports. |
| `TURBO_EMOTION=1` | `@emotion/jest` 11.14.2 | Style-rule matchers and real DOM snapshot formatters. |
| `TURBO_EMOTION_SNAPSHOTS=1` | `@emotion/jest` 11.14.2 | Its default snapshot serializer; implies Emotion support. |

Flags accept exactly `1`/`true` (on) or `0`/`false` (off). Unset means off.
Other values cause a clear load error naming the flag.

```sh
TURBO_JEST_DOM=1 TURBO_JEST_EXTENDED=1 turbo-test --environment turbo-dom
TURBO_EMOTION_SNAPSHOTS=1 turbo-test --environment turbo-dom
```

```js
expect(document.querySelector('button')).toHaveAccessibleName('Save');
expect({ count: 4 }).toEqual({ count: expect.toBeEven() });
await expect(Promise.resolve(4)).resolves.toBeEven();
expect(element).toHaveStyleRule('color', 'blue', { target: ':hover' });
```

## Existing packages and setup

Real package imports still work with flags off, including `expect.extend` and
custom asymmetric matchers. Setup files run after pinned matcher installation and
can replace those matchers. Jest and Vitest retain their existing runner contracts,
including `injectGlobals: false` and imports from `@jest/globals`.

If a project already calls `expect.addSnapshotSerializer(createSerializer())` from
`@emotion/jest`, use **`TURBO_EMOTION=1`**, not `TURBO_EMOTION_SNAPSHOTS=1`. This keeps
one Emotion serializer, adds real DOM pretty-format plugins, and avoids adding CSS
twice. Duplicate serializer registration is not deduplicated. Custom serializer
options remain available through the real package API; the automatic snapshots
flag uses upstream defaults.

With both extended and DOM flags, extended registers first, DOM second. Their
shared deprecated `toBeEmpty` name thus means the DOM matcher. Prefer
`toBeEmptyDOMElement` and explicit collection matchers. Existing built-ins stay
unchanged when off; the explicit extended flag replaces overlapping names with
its pinned upstream versions.

## Verified scope and limits

The full exported matcher lists live in
[`evidence/plugin-matchers-0811/upstream-matcher-inventory.json`](evidence/plugin-matchers-0811/upstream-matcher-inventory.json).
All exports are real upstream code, not success stubs. The inventory does not claim
every DOM, CSS, accessibility, or serializer edge case has been tested.

Pinned Jest and Vitest cases cover content, attributes, classes, forms, validity,
checked state, accessible name/description, role, visibility, focus, computed style,
negation, asymmetric matches, expected failures, scalar/collection/async matchers,
and Emotion base/nested/media CSS rules. One unchanged Emotion DOM snapshot is
shared by both oracles. Native tests cover on/off/invalid flags, fresh/reused
isolates, process isolation, both compatibility modes, hidden globals, and
package-free snapshot installation.

The unchanged native runner already passed the representative real-package
matcher cases. Its real Emotion serializer produced correct CSS followed by
`HTMLDivElement {}`. The explicit Emotion flag supplies actual pretty-format DOM
plugins, so nested DOM uses markup and escaped text as the oracle does. Browser
behavior remains owned by turbo-dom; no DOM behavior is patched here.

The flags add no browser layout, rendering, accessibility engine, React renderer,
or Vue compiler. Upstream invalid-argument and diagnostic behavior is retained.
No arbitrary plugin options are exposed; use the installed package API for those.
TypeScript users can import upstream type augmentation as in normal package setup;
flags do not change TypeScript compiler configuration.

## Rebuild and oracle checks

```sh
npm ci --prefix tests/data/plugin_matchers
node scripts/build-plugin-matchers.mjs
npm run oracle:jest --prefix tests/data/plugin_matchers
npm run oracle:vitest --prefix tests/data/plugin_matchers
cargo test --locked --test plugin_matchers
```

The fixture lock pins the complete graph. The generated inventory records bundle
hashes, dependency versions, the fixture-lock hash, and each bundled package's
license. Full bundled licenses also ship in `THIRD_PARTY_NOTICES.md`. Rebuild with
the pinned fixture graph and esbuild version. Baseline receipts live in
[`evidence/plugin-matchers-0811/README.md`](evidence/plugin-matchers-0811/README.md).

## Troubleshooting

An unknown matcher usually means the flag was not set on the runner process, or a
setup file replaced `expect`/that matcher. Use `--environment turbo-dom` for DOM
matchers; flags do not create a browser in Node mode. A duplicated Emotion CSS
snapshot often means both automatic and manual serializers were registered; use
only `TURBO_EMOTION=1` with manual registration. Invalid flag values fail before
tests; use the documented boolean values rather than package names.
