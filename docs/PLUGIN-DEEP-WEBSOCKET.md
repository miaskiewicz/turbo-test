# Opt-in deep mocks and WebSocket mocks (#504, #505)

The real installed packages already work for the tested surface. Optional missing-package
fallback bundles are described below. Defaults remain unchanged.

Pinned fixture dependencies: vitest-mock-extended 6.0.1, vitest-websocket-mock 0.8.0,
Vitest 5.1.2 and TypeScript 5.9.3. Install with `npm ci` in
`tests/plugin-deep-ws`, then run `npx vitest run oracle.test.ts`.
The same fixture passes with the existing turbo-test d4 candidate in Vitest mode.

The seven cases cover typed nested mocks, argument-specific async returns, unmatched
arguments, async rejection, reset of implementation and calls, WebSocket connection,
bidirectional messages, close and server cleanup/reuse. TypeScript no-emit checking
also passes. Assertions exercise the actual packages and mock-socket server; no real
network transport or accessibility/DOM behavior is claimed.

The d4 run below is a historical installed-package baseline. Current native
resolver regressions live in `tests/plugin_deep_ws.rs`; the ambient type/runtime
proof below covers imports with the package absent and installed-package priority.
Those checks do not claim every upstream API/option or whole-project acceptance.

Raw upstream and runner JSON reports are in `docs/evidence/plugin-deep-ws`.
The fixture's package-lock records exact transitive versions. Existing runner binary:
`B-turbo-test-0.8.11-d4d16b9f0-matched`, DOM source d4d16b9f0. It is a historical
baseline; no new native source build was needed because runtime source did not change.

## Opt-in bundled fallback

`TURBO_MOCK_EXTENDED=1` enables the pinned real deep-mock implementation when
`vitest-mock-extended` cannot be resolved. `TURBO_WEBSOCKET_MOCK=1` similarly enables
the actual WebSocket mock and mock-socket 9.3.1 implementation. Installed packages
have priority. Neither flag is implied by installed packages. The WebSocket fallback
is an in-memory server, not a network transport. React act integration remains optional.

Bundles were generated with esbuild 0.28.2, `--bundle --platform=node --format=esm
--external:vitest`, from the pinned entry points in this fixture. Package notices stay
alongside the bundles. The same seven oracle tests pass using these bundles through
`bundle.config.mjs`. Native resolver checks use the fresh integrated runner.
Source-content hashes isolate generated module caches across bundle changes.

For package-free type checking, add
`@miaskiewicz/turbo-test/types/vitest-mock-extended.d.ts` to `compilerOptions.types`.
Do not put the mock package in `compilerOptions.paths`: runtime TypeScript path
resolution would select the declaration file instead of the real module or fallback.
The ambient entry reexports the shipped upstream API with adapted Mock imports and
licensed ts-essentials helpers. Strict checking rejects wrong arguments, wrong async
values and missing members. The SAME runtime fixture passes strict tsc and native
runner with no mock package installed. Flag off fails; an installed sentinel package
wins with the flag on. See `ambient-runtime.json` for exact commands/source paths.

## Setup and examples

No mock package install is needed for either fallback. Keep Vitest imports as in
ordinary suites. Use the launcher so its normal native runtime inputs are set:

```sh
TURBO_MOCK_EXTENDED=1 TURBO_WEBSOCKET_MOCK=1 npx turbo-test --environment node
```

```ts
import { afterEach, expect, test } from 'vitest';
import { mockDeep, mockReset } from 'vitest-mock-extended';
import WS from 'vitest-websocket-mock';
afterEach(() => WS.clean());
test('deep async result', async () => {
  const api = mockDeep<{ nested: { get(key: string): Promise<number> } }>();
  api.nested.get.calledWith('ok').mockResolvedValue(7);
  expect(await api.nested.get('ok')).toBe(7);
  mockReset(api);
  expect(api.nested.get('ok')).toBeUndefined();
});
test('mock socket message', async () => {
  const server = new WS('ws://localhost:12345');
  const client = new WebSocket('ws://localhost:12345');
  await server.connected;
  client.send('hello');
  await expect(server).toReceiveMessage('hello');
  client.close();
  await server.closed;
});
```

For absent-package types, add the shipped ambient entry to `compilerOptions.types`
as described above, alongside any existing entries. This affects type checking,
not runtime resolution. Reproduce native cases with
`cargo test --locked --test plugin_deep_ws` after building the intended graph.

## Limits and troubleshooting

Mock-socket is an in-memory server, not a TCP/TLS or production WebSocket stack.
Clean servers after each test; a reused URL or retained global WebSocket can leak
state within an explicitly reused isolate. Reset deep mocks explicitly when their
implementations must be removed. React act support needs the real React package.
An unresolved import means the fallback flag is absent or a different subpath was
requested; only the documented package entry points are supplied. An installed
package wins, including its own version-specific errors. If TypeScript passes but
runtime imports fail, remove declaration-file `paths` mappings and use the ambient
`types` entry. No claim of all upstream versions or plugins is made.
