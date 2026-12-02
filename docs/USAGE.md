# Using turbo-test in a repo

Install the latest published package and replace `vitest run` with `turbo-test`:

```sh
npm install --save-dev @miaskiewicz/turbo-test
npx turbo-test
npx turbo-test src/button.test.tsx --jobs 4
```

The 0.8.8 branch is a release candidate, not a published version. Read the
[README](../README.md) for the short overview and the
[release notes](RELEASE-NOTES-v0.8.8.md) for changes.

| Task | Guide |
| --- | --- |
| Discovery, changed tests, reports and coverage | [CLI reference](CLI.md) |
| Aliases, environment switches, isolation and heap settings | [Configuration](CONFIGURATION.md) |
| Jest configuration, built-ins and compatibility limits | [Jest and Node](JEST-AND-NODE.md), [API matrix](../vitest.compat.md) |
| Globals and explicit-import TypeScript types | [Types](CLI.md#typescript-types-drop-the-vitest-devdependency) |
| Vue SFC tests | [Vue](CLI.md#vue-3-single-file-components) |
| Static DOM-to-PNG captures | [Raster](DOM-RASTER.md) |
| Legacy NAN addons | [Bridge setup](LEGACY-ADDON-BRIDGE.md) |
| Native source build and checks | [Building](BUILDING.md) |

Vitest/Jest APIs are implemented by the runner. They do not load the real framework at
runtime. Node environments have no DOM; DOM environments use turbo-dom and lazily activate
supported backend built-ins when needed. Config fields support documented static forms;
arbitrary Vite transform plugins are not a general execution pipeline. Affected-test graph
collection can execute installed Vite plugin hooks to discover registered watch files.

Run the project’s full suite first. The version-specific
[acceptance record](FIVE-REPO-ACCEPTANCE-v0.8.8.md) explains what was verified on the recorded
artifact and which consumer-only test correction was required.
