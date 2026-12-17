// Optional recorder around the SDK's real canvas context. No paint implementation here.
(() => {
  const bridgedClasses = new WeakSet();
  let matrixTypes = null;
  const names = {
    fillRect: ['x', 'y', 'width', 'height'], clearRect: ['x', 'y', 'width', 'height'],
    strokeRect: ['x', 'y', 'width', 'height'], moveTo: ['x', 'y'], lineTo: ['x', 'y'],
    rect: ['x', 'y', 'width', 'height'], arc: ['x', 'y', 'radius', 'startAngle', 'endAngle', 'anticlockwise'],
    arcTo: ['x1', 'y1', 'x2', 'y2', 'radius'],
    quadraticCurveTo: ['cpx', 'cpy', 'x', 'y'],
    bezierCurveTo: ['cp1x', 'cp1y', 'cp2x', 'cp2y', 'x', 'y'],
    ellipse: ['x', 'y', 'radiusX', 'radiusY', 'rotation', 'startAngle', 'endAngle', 'anticlockwise'],
    translate: ['x', 'y'], scale: ['x', 'y'], rotate: ['angle'],
    transform: ['a', 'b', 'c', 'd', 'e', 'f'], setTransform: ['a', 'b', 'c', 'd', 'e', 'f'],
    fillText: ['text', 'x', 'y', 'maxWidth'], strokeText: ['text', 'x', 'y', 'maxWidth'],
    measureText: ['text'], setLineDash: ['segments'],
  };
  const paths = new Set(['closePath', 'moveTo', 'lineTo', 'rect', 'arc', 'arcTo', 'quadraticCurveTo', 'bezierCurveTo', 'ellipse']);
  const draws = new Set(['fillRect', 'strokeRect', 'clearRect', 'fill', 'stroke', 'drawImage', 'fillText', 'strokeText', 'putImageData']);
  const identity = () => [1, 0, 0, 1, 0, 0];
  const event = (type, transform, props) => ({ type, transform: transform.slice(), props });
  const initialPath = () => [event('beginPath', identity(), {})];
  const newState = () => ({ events: [], draws: [], path: initialPath(), matrix: identity(), stack: [] });
  function multiply(a, b) {
    return [a[0]*b[0]+a[2]*b[1], a[1]*b[0]+a[3]*b[1],
      a[0]*b[2]+a[2]*b[3], a[1]*b[2]+a[3]*b[3],
      a[0]*b[4]+a[2]*b[5]+a[4], a[1]*b[4]+a[3]*b[5]+a[5]];
  }
  const matrices = {
    translate: (a) => [1, 0, 0, 1, Number(a[0]), Number(a[1])],
    scale: (a) => [Number(a[0]), 0, 0, Number(a[1]), 0, 0],
    rotate: (a) => [Math.cos(a[0]), Math.sin(a[0]), -Math.sin(a[0]), Math.cos(a[0]), 0, 0],
    transform: (a) => a.slice(0, 6).map(Number),
  };
  function updateStack(state, type) {
    if (type === 'save') state.stack.push(state.matrix.slice());
    if (type === 'restore' && state.stack.length) state.matrix = state.stack.pop();
  }
  function updateMatrix(state, type, args) {
    updateStack(state, type);
    if (matrices[type]) state.matrix = multiply(state.matrix, matrices[type](args));
    if (type === 'resetTransform') state.matrix = identity();
    if (type === 'setTransform') state.matrix = args.length ? args.map(Number) : identity();
  }
  function properties(type, args, state) {
    if (type === 'stroke') return { path: state.path.slice() };
    if (type === 'fill') return { path: state.path.slice(), fillRule: args[0] || 'nonzero' };
    if (!names[type]) return args.length ? { args: args.slice() } : {};
    const props = {};
    names[type].forEach((key, index) => { if (index < args.length) props[key] = args[index]; });
    return props;
  }
  function record(state, type, args) {
    updateMatrix(state, type, args);
    const item = event(type, state.matrix, properties(type, args, state));
    if (type === 'beginPath') state.path = [item];
    if (paths.has(type)) state.path.push(item);
    if (draws.has(type)) state.draws.push(item);
    state.events.push(item);
  }
  function helpers(ctx, state) {
    const methods = {
      __getEvents: () => state.events.slice(), __getDrawCalls: () => state.draws.slice(),
      __getPath: () => state.path.slice(), __clearEvents: () => { state.events = []; },
      __clearDrawCalls: () => { state.draws = []; },
      __clearPath: () => { state.path = [event('beginPath', state.matrix, {})]; },
      __getClippingRegion: () => { throw new Error('TURBO_CANVAS_MOCK does not support clipping-region snapshots; use the installed canvas mock package'); },
    };
    for (const [name, value] of Object.entries(methods)) Object.defineProperty(ctx, name, { value, configurable: true });
  }
  function unsupportedTransform(name, args) {
    if (name !== 'setTransform') return;
    if (args.length === 0 || args.length === 6) return;
    throw new Error('TURBO_CANVAS_MOCK: setTransform recorder supports zero or six numeric arguments; object-form transforms are unsupported');
  }
  function unsupportedCall(name, args) {
    unsupportedTransform(name, args);
    if (['fill', 'stroke', 'clip'].includes(name) && args[0] !== null && typeof args[0] === 'object') {
      throw new Error('TURBO_CANVAS_MOCK: Path2D snapshots are unsupported; use the installed canvas mock package');
    }
    if (name === 'roundRect') throw new Error('TURBO_CANVAS_MOCK: roundRect path snapshots are unsupported');
  }
  function hostMatrixArguments(name, args) {
    if (name !== 'setTransform' || args.length !== 1) return args;
    if (!matrixTypes.some(Type => args[0] instanceof Type)) return args;
    return ['a', 'b', 'c', 'd', 'e', 'f'].map(key => args[0][key]);
  }
  function isMockCanvasClass(value) {
    return typeof value === 'function' && value.prototype && typeof value.prototype.__getEvents === 'function';
  }
  function bridgeInstalledClass(value) {
    if (!isMockCanvasClass(value) || bridgedClasses.has(value)) return value;
    const prototype = value.prototype;
    const descriptor = Object.getOwnPropertyDescriptor(prototype, 'setTransform');
    if (!descriptor || typeof descriptor.value !== 'function') return value;
    const implementation = descriptor.value;
    const bridged = function (...args) { return Reflect.apply(implementation, this, hostMatrixArguments('setTransform', args)); };
    Object.defineProperty(prototype, 'setTransform', { ...descriptor, value: bridged });
    bridgedClasses.add(value);
    return value;
  }
  function classDescriptor(descriptor) {
    return { configurable: descriptor?.configurable ?? true, enumerable: descriptor?.enumerable ?? true };
  }
  function captureMatrixTypes() {
    if (matrixTypes) return;
    matrixTypes = [globalThis.DOMMatrix, globalThis.DOMMatrixReadOnly].filter(Type => typeof Type === 'function');
  }
  function observeInstalledClass() {
    const currentDescriptor = Object.getOwnPropertyDescriptor(globalThis, 'CanvasRenderingContext2D');
    if (currentDescriptor?.get?.__ttCanvasClassObserver) return;
    let current = globalThis.CanvasRenderingContext2D;
    if (typeof current === 'function') { bridgeInstalledClass(current); return; }
    const get = () => current;
    Object.defineProperty(get, '__ttCanvasClassObserver', { value: true });
    Object.defineProperty(globalThis, 'CanvasRenderingContext2D', {
      ...classDescriptor(currentDescriptor),
      get, set(value) { current = bridgeInstalledClass(value); },
    });
  }
  function wrapMethod(ctx, name, descriptor, state) {
    const original = descriptor.value;
    const implementation = function (...args) {
      const delegated = hostMatrixArguments(name, args);
      unsupportedCall(name, delegated);
      let result;
      state.muted = true;
      try { result = Reflect.apply(original, this, delegated); } finally { state.muted = false; }
      record(state, name, delegated);
      return result;
    };
    Object.defineProperty(ctx, name, { ...descriptor, value: (globalThis.__ttPluginVi || globalThis.vi).fn(implementation) });
  }
  function wrapProperty(ctx, name, descriptor, state) {
    Object.defineProperty(ctx, name, { ...descriptor, set(value) {
      Reflect.apply(descriptor.set, this, [value]);
      if (!state.muted) state.events.push(event(name, state.matrix, { value: Reflect.apply(descriptor.get, this, []) }));
    } });
  }
  function wrapDescriptor(ctx, name, descriptor, state) {
    if (typeof descriptor.value === 'function') wrapMethod(ctx, name, descriptor, state);
    if (descriptor.get && descriptor.set && descriptor.configurable) wrapProperty(ctx, name, descriptor, state);
  }
  function decorate(ctx) {
    if (!ctx || typeof ctx !== 'object') return ctx;
    if (typeof ctx.__getEvents === 'function') return ctx;
    const state = newState();
    for (const [name, descriptor] of Object.entries(Object.getOwnPropertyDescriptors(ctx))) {
      wrapDescriptor(ctx, name, descriptor, state);
    }
    helpers(ctx, state);
    return ctx;
  }
  function installCanvas() {
    if (!globalThis.HTMLCanvasElement) throw new Error('TURBO_CANVAS_MOCK requires a DOM environment');
    const prototype = globalThis.HTMLCanvasElement.prototype;
    captureMatrixTypes();
    observeInstalledClass();
    if (isMockCanvasClass(globalThis.CanvasRenderingContext2D)) return;
    if (typeof prototype.getContext !== 'function' || prototype.getContext.__ttNativeCanvasRecorder) return;
    const original = prototype.getContext;
    const wrapped = function (...args) {
      const result = Reflect.apply(original, this, args);
      return args[0] === '2d' ? decorate(result) : result;
    };
    Object.defineProperty(wrapped, '__ttNativeCanvasRecorder', { value: true });
    Object.defineProperty(prototype, 'getContext', { ...Object.getOwnPropertyDescriptor(prototype, 'getContext'), value: wrapped });
  }
  function violations(results) {
    if (!results || !Array.isArray(results.violations)) throw new TypeError('Expected real axe results with a violations array');
    const levels = results.toolOptions?.impactLevels;
    if (!Array.isArray(levels) || !levels.length) return results.violations;
    return results.violations.filter((item) => levels.includes(item.impact));
  }
  function toHaveNoViolations(results) {
    const actual = violations(results);
    return { pass: actual.length === 0, actual, message: () => {
      if (!actual.length) return 'Expected at least one accessibility violation';
      return actual.map((item) => `${item.id}: ${item.help}\n${item.nodes.map((node) => `${node.target.join(', ')}\n${node.html}\n${node.failureSummary || ''}`).join('\n')}`).join('\n\n');
    } };
  }
  globalThis.__ttInstallCanvasMock = installCanvas;
  globalThis.__ttAxeMatcher = toHaveNoViolations;
  let axeInstalled = false;
  globalThis.__ttInstallAxeMatcher = () => {
    if (axeInstalled) return;
    (globalThis.__ttPluginExpect || globalThis.expect).extend({ toHaveNoViolations });
    axeInstalled = true;
  };
})();
