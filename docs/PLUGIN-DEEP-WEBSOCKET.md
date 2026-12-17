# Deep mocks and WebSocket mock baseline (#504, #505)

The real installed packages already work for the tested surface. No new runtime flag or
replacement implementation is added by this change. Defaults remain unchanged.

Pinned fixture dependencies: vitest-mock-extended 6.0.1, vitest-websocket-mock 0.8.0,
Vitest 5.1.2 and TypeScript 5.9.3. Install with `npm ci` in
`tests/plugin-deep-ws`, then run `npx vitest run oracle.test.ts`.
The same fixture passes with the existing turbo-test d4 candidate in Vitest mode.

The seven cases cover typed nested mocks, argument-specific async returns, unmatched
arguments, async rejection, reset of implementation and calls, WebSocket connection,
bidirectional messages, close and server cleanup/reuse. TypeScript no-emit checking
also passes. Assertions exercise the actual packages and mock-socket server; no real
network transport or accessibility/DOM behavior is claimed.

This is baseline evidence, not full issue completion. Not yet established: native
out-of-the-box equivalents without installed packages, every option/error diagnostic,
all asymmetric argument cases, and cross-file reused-isolate isolation. Those need
additional evidence before claiming parity. A new opt-in implementation must preserve
this working installed-package path and default behavior.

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
`bundle.config.mjs`; native resolver integration still needs the integrated runner build.
Source-content hashes isolate generated module caches across bundle changes.
