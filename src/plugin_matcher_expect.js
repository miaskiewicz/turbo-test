function __ttMatcherExpect() {
  if (globalThis.expect) return globalThis.expect;
  return globalThis.__TT_MATCHER_PLUGIN_CAPTURES ? globalThis.__ttPluginExpect : undefined;
}
