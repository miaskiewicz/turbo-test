const __ttMatcherPluginFlags = ['TURBO_JEST_DOM', 'TURBO_JEST_EXTENDED', 'TURBO_EMOTION', 'TURBO_EMOTION_SNAPSHOTS', 'TURBO_AXE', 'TURBO_MOCK_EXTENDED', 'TURBO_WEBSOCKET_MOCK'];
function __ttMatcherExpect() {
  if (globalThis.expect) return globalThis.expect;
  const active = __ttMatcherPluginFlags.some(name => ['1', 'true'].includes(globalThis.process.env[name]));
  return active ? globalThis.__ttPluginExpect : undefined;
}
