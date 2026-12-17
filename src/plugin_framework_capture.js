// Retain the APIs before Jest hides the public framework globals.
Object.defineProperties(globalThis, {
  __ttPluginExpect: { value: globalThis.expect },
  __ttPluginVi: { value: globalThis.vi },
  __ttPluginJest: { value: globalThis.jest },
});
