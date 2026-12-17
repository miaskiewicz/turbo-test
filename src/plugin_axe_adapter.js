// Optional API adapter. The engine is the project's installed, genuine axe-core.
const engine = require(__TT_AXE_CORE__);
const jestMode = __TT_AXE_JEST__;
function cloneBranch(previous, value) {
  return Array.isArray(value) ? [...(previous || [])] : { ...(previous || {}) };
}
function merge(target, source) {
  for (const [key, value] of Object.entries(source)) {
    if (['__proto__', 'prototype', 'constructor'].includes(key)) throw new TypeError('Unsafe axe option key');
    const nested = value && typeof value === 'object';
    const base = cloneBranch(target[key], value);
    target[key] = nested ? merge(base, value) : value;
  }
  return target;
}
function mount(input) {
  if (input && typeof input === 'object' && typeof input.tagName === 'string') {
    if (document.body.contains(input)) return [input, () => {}];
    input = input.outerHTML;
  }
  if (typeof input !== 'string' || !/<[^>]+>/.test(input)) throw new TypeError('axe requires an HTML element or markup string');
  const previous = document.body.innerHTML;
  document.body.innerHTML = input;
  return [document.body, () => { document.body.innerHTML = previous; }];
}
function configureAxe(options = {}) {
  const { globalOptions = {}, ...runOptions } = options;
  const defaults = jestMode ? engine.getRules(['cat.color']).map(({ ruleId }) => ({ id: ruleId, enabled: false })) : [];
  engine.configure({ ...globalOptions, rules: [...defaults, ...(globalOptions.rules || [])] });
  return (input, overrides = {}) => {
    if (!globalThis.document) throw new Error('TURBO_AXE requires a DOM environment');
    if (!globalThis.screen) throw new Error('TURBO_AXE: this DOM build lacks window.screen required by axe-core; use a producer build with screen support');
    const [context, restore] = mount(input);
    return new Promise((resolve, reject) => {
      const finish = (error, results) => { restore(); if (error) reject(error); else resolve(results); };
      try { engine.run(context, merge(merge({}, runOptions), overrides), finish); }
      catch (error) { restore(); reject(error); }
    });
  };
}
const axe = configureAxe();
const matcher = globalThis.__ttAxeMatcher;
if (typeof matcher !== 'function') throw new Error('TURBO_AXE: matcher installer did not run');
module.exports = { axe, configureAxe, toHaveNoViolations: jestMode ? { toHaveNoViolations: matcher } : matcher };
