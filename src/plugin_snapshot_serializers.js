// Real project serializers. Off unless the user names them.
const __ttSerializerPackages = Object.freeze({
  html: 'jest-serializer-html',
  react: 'vitest-react-serializer',
  vue: 'vue3-snapshot-serializer',
});
let __ttCompatSerializers = [];
function __ttSerializerNames(value) {
  if (!value) return [];
  const names = value.split(',').map((name) => name.trim());
  for (const name of names) {
    if (!Object.hasOwn(__ttSerializerPackages, name)) {
      throw new Error('Unsupported TURBO_SERIALIZER_COMPAT value: ' + JSON.stringify(name) + '. Expected html,react,vue.');
    }
  }
  return [...new Set(names)];
}
function __ttRemoveCompatSerializers() {
  for (const plugin of __ttCompatSerializers) {
    const index = __snapSerializers.lastIndexOf(plugin);
    if (index >= 0) __snapSerializers.splice(index, 1);
  }
  __ttCompatSerializers = [];
}
async function __ttProjectSerializer(name) {
  const spec = __ttSerializerPackages[name];
  const dir = globalThis.__ttEntryDir;
  const path = globalThis.__ttResolveSpec(dir, spec);
  if (!path) throw new Error('TURBO_SERIALIZER_COMPAT=' + name + ' requires installed package ' + spec);
  const namespace = await import(path);
  const plugin = namespace.default || namespace;
  if (typeof plugin.test !== 'function' || (typeof plugin.print !== 'function' && typeof plugin.serialize !== 'function')) {
    throw new TypeError('Invalid snapshot serializer from ' + spec + ': expected test and print or serialize functions');
  }
  return plugin;
}
globalThis.__ttInstallSnapshotCompat = async () => {
  __ttRemoveCompatSerializers();
  const names = __ttSerializerNames(globalThis.__TT_SERIALIZER_COMPAT);
  const loaded = [];
  for (const name of names) loaded.push(await __ttProjectSerializer(name));
  // Manual/config plugins win. Later names win among opt-in plugins.
  for (const plugin of loaded.reverse()) {
    if (__snapSerializers.includes(plugin)) continue;
    __snapSerializers.push(plugin);
    __ttCompatSerializers.push(plugin);
  }
};

function __ttSnapshotCompatTask() {
  if (globalThis.__TT_SERIALIZER_COMPAT || __ttCompatSerializers.length) return globalThis.__ttInstallSnapshotCompat();
  return undefined;
}
