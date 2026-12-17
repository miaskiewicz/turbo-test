// The only handwritten registration and reuse glue around pinned upstream code.
globalThis.__ttLoadPinnedMatcher = function (name, load) {
  const installed = globalThis.__ttPinnedMatcherInstalled ||= Object.create(null);
  if (installed[name]) return;
  load();
  installed[name] = true;
};

globalThis.__ttExtendPinnedMatchers = function (name, module, plugins) {
  const expect = globalThis.__ttPluginExpect || globalThis.expect;
  if (name !== 'emotion') {
    expect.extend(module);
    return;
  }
  expect.extend(module.matchers);
  for (const plugin of [plugins.DOMElement, plugins.DOMCollection]) expect.addSnapshotSerializer(plugin);
  Object.defineProperty(globalThis, '__ttPinnedEmotionSerializer', { value: module.createSerializer });
};
