// Separate opt-in avoids double-registering a project's real Emotion serializer.
(() => {
  const installed = globalThis.__ttPinnedMatcherInstalled;
  if (installed.emotionSnapshots) return;
  const expect = globalThis.__ttPluginExpect || globalThis.expect;
  expect.addSnapshotSerializer(globalThis.__ttPinnedEmotionSerializer());
  installed.emotionSnapshots = true;
})();
