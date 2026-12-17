import { defineConfig } from 'vitest/config';
import { fileURLToPath } from 'node:url';
export default defineConfig({ resolve: { alias: {
 'vitest-mock-extended': fileURLToPath(new URL('../../vendor/plugin-deep-ws/deep.mjs', import.meta.url)),
 'vitest-websocket-mock': fileURLToPath(new URL('../../vendor/plugin-deep-ws/websocket.mjs', import.meta.url))
} } });
