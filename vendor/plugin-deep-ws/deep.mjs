// tests/plugin-deep-ws/node_modules/vitest-mock-extended/lib/esm/index.js
import { vi } from "vitest";
var Matcher = class {
  asymmetricMatch;
  description;
  $$typeof;
  inverse;
  constructor(asymmetricMatch, description) {
    this.asymmetricMatch = asymmetricMatch;
    this.description = description;
    this.$$typeof = /* @__PURE__ */ Symbol.for("vi.asymmetricMatcher");
  }
  toString() {
    return this.description;
  }
  toAsymmetricMatcher() {
    return this.description;
  }
  getExpectedType() {
    return "undefined";
  }
};
var CaptorMatcher = class {
  $$typeof;
  asymmetricMatch;
  value;
  values = [];
  constructor() {
    this.$$typeof = /* @__PURE__ */ Symbol.for("vi.asymmetricMatcher");
    this.asymmetricMatch = (actualValue) => {
      this.value = actualValue;
      this.values.push(actualValue);
      return true;
    };
  }
  getExpectedType() {
    return "Object";
  }
  toString() {
    return "captor";
  }
  toAsymmetricMatcher() {
    return "captor";
  }
};
var any = () => new Matcher(() => true, "any()");
var anyBoolean = () => new Matcher((actualValue) => typeof actualValue === "boolean", "anyBoolean()");
var anyNumber = () => new Matcher((actualValue) => typeof actualValue === "number" && !Number.isNaN(actualValue), "anyNumber()");
var anyString = () => new Matcher((actualValue) => typeof actualValue === "string", "anyString()");
var anyFunction = () => new Matcher((actualValue) => typeof actualValue === "function", "anyFunction()");
var anySymbol = () => new Matcher((actualValue) => typeof actualValue === "symbol", "anySymbol()");
var anyObject = () => new Matcher((actualValue) => typeof actualValue === "object" && actualValue !== null, "anyObject()");
var anyArray = () => new Matcher((actualValue) => Array.isArray(actualValue), "anyArray()");
var anyMap = () => new Matcher((actualValue) => actualValue instanceof Map, "anyMap()");
var anySet = () => new Matcher((actualValue) => actualValue instanceof Set, "anySet()");
var isA = (clazz) => new Matcher((actualValue) => actualValue instanceof clazz, "isA()");
var arrayIncludes = (arrayVal) => new Matcher((actualValue) => Array.isArray(actualValue) && actualValue.includes(arrayVal), "arrayIncludes()");
var setHas = (arrayVal) => new Matcher((actualValue) => anySet().asymmetricMatch(actualValue) && actualValue.has(arrayVal), "setHas()");
var mapHas = (mapVal) => new Matcher((actualValue) => anyMap().asymmetricMatch(actualValue) && actualValue.has(mapVal), "mapHas()");
var objectContainsKey = (key) => new Matcher((actualValue) => anyObject().asymmetricMatch(actualValue) && actualValue[key] !== void 0, "objectContainsKey()");
var objectContainsValue = (value) => new Matcher((actualValue) => anyObject().asymmetricMatch(actualValue) && Object.values(actualValue).includes(value), "objectContainsValue()");
var notNull = () => new Matcher((actualValue) => actualValue !== null, "notNull()");
var notUndefined = () => new Matcher((actualValue) => actualValue !== void 0, "notUndefined()");
var notEmpty = () => new Matcher((actualValue) => actualValue !== null && actualValue !== void 0 && actualValue !== "", "notEmpty()");
var captor = () => new CaptorMatcher();
var matches = (matcher) => new Matcher(matcher, "matches()");
function isVitestAsymmetricMatcher(obj) {
  return !!obj && typeof obj === "object" && "asymmetricMatch" in obj && typeof obj.asymmetricMatch === "function";
}
var checkCalledWith = (calledWithStack, actualArgs, fallbackMockImplementation) => {
  const calledWithInstance = calledWithStack.find((instance) => instance.args.every((matcher, i) => {
    if (matcher instanceof Matcher) return matcher.asymmetricMatch(actualArgs[i]);
    if (isVitestAsymmetricMatcher(matcher)) return matcher.asymmetricMatch(actualArgs[i]);
    return actualArgs[i] === matcher;
  }));
  return calledWithInstance ? calledWithInstance.calledWithFn(...actualArgs) : fallbackMockImplementation?.(...actualArgs);
};
var decoratedMocks = /* @__PURE__ */ new WeakMap();
var calledWithFn = ({ fallbackMockImplementation, mock: existingMock } = {}) => {
  if (existingMock) {
    const decoratedMock2 = decoratedMocks.get(existingMock);
    if (decoratedMock2) return decoratedMock2;
  }
  const fn = existingMock ?? (fallbackMockImplementation ? vi.fn(fallbackMockImplementation) : vi.fn());
  const existingMockImplementation = existingMock?.getMockImplementation();
  const effectiveFallbackMockImplementation = fallbackMockImplementation ?? existingMockImplementation;
  let calledWithStack = [];
  let hasCalledWithImplementation = false;
  fn.calledWith = (...args) => {
    const calledWithFn2 = fallbackMockImplementation ? vi.fn(fallbackMockImplementation) : vi.fn();
    const mockImplementation = fn.getMockImplementation();
    if (existingMock && (!hasCalledWithImplementation || !mockImplementation) || !existingMock && (!mockImplementation || fn.getMockImplementation()?.name === "implementation" || mockImplementation === fallbackMockImplementation)) {
      fn.mockImplementation((...args2) => checkCalledWith(calledWithStack, args2, effectiveFallbackMockImplementation));
      calledWithStack = [];
      hasCalledWithImplementation = true;
    }
    calledWithStack.unshift({
      args,
      calledWithFn: calledWithFn2
    });
    return calledWithFn2;
  };
  const decoratedMock = fn;
  decoratedMocks.set(fn, decoratedMock);
  return decoratedMock;
};
var DEFAULT_CONFIG = { ignoreProps: ["then"] };
var GLOBAL_CONFIG = DEFAULT_CONFIG;
var VitestMockExtended = {
  DEFAULT_CONFIG,
  configure: (config) => {
    GLOBAL_CONFIG = {
      ...DEFAULT_CONFIG,
      ...config
    };
  },
  resetConfig: () => {
    GLOBAL_CONFIG = DEFAULT_CONFIG;
  }
};
var mockClear = (mock2) => {
  for (const key of Object.keys(mock2)) {
    const value = mock2[key];
    if (value === null || value === void 0) continue;
    if (value._isMockObject) mockClear(value);
    if (value._isMockFunction && "mockClear" in value) value.mockClear();
  }
  if (!mock2._isMockObject) return mock2.mockClear();
};
var mockReset = (mock2) => {
  for (const key of Object.keys(mock2)) {
    if (mock2[key] === null || mock2[key] === void 0) continue;
    if (mock2[key]._isMockObject) mockReset(mock2[key]);
    if (mock2[key]._isMockFunction) mock2[key].mockReset();
  }
  if (!mock2._isMockObject) return mock2.mockReset();
};
function mockDeep(arg1, arg2) {
  const [opts, mockImplementation] = typeof arg1 === "object" && (typeof arg1.fallbackMockImplementation === "function" || arg1.funcPropSupport === true) ? [arg1, arg2] : [{}, arg1];
  return mock(mockImplementation, {
    deep: true,
    fallbackMockImplementation: opts.fallbackMockImplementation
  });
}
var isAssignable = (obj, name) => {
  const descriptor = Object.getOwnPropertyDescriptor(obj, name);
  return descriptor?.writable === true || descriptor?.set !== void 0;
};
var overrideMockImp = (obj, opts) => {
  const proxy = new Proxy(obj, handler(opts));
  for (const name of Object.keys(obj)) {
    const value = obj[name];
    if (typeof value === "object" && value !== null && Object.isExtensible(value) && isAssignable(obj, name)) proxy[name] = overrideMockImp(value, opts);
  }
  return proxy;
};
var handler = (opts) => ({
  ownKeys(target) {
    return Reflect.ownKeys(target);
  },
  set: (obj, property, value) => {
    obj[property] = value;
    return true;
  },
  get: (obj, property) => {
    if (!(property in obj)) {
      if (property === "_isMockObject" || property === "_isMockFunction") return;
      if (GLOBAL_CONFIG.ignoreProps?.includes(property)) return;
      if (property === Symbol.iterator) return obj[property];
      if (opts?.useActualToJSON && property === "toJSON") return JSON.stringify(obj);
      const fn = calledWithFn({ fallbackMockImplementation: opts?.fallbackMockImplementation });
      if (opts?.deep && property !== "calls") {
        obj[property] = new Proxy(fn, handler(opts));
        obj[property]._isMockObject = true;
      } else obj[property] = fn;
    }
    if (obj instanceof Date && typeof obj[property] === "function") return obj[property].bind(obj);
    return obj[property];
  }
});
var mock = (mockImplementation = {}, opts) => {
  mockImplementation._isMockObject = true;
  return overrideMockImp(mockImplementation, opts);
};
var mockFn = (existingMock) => {
  if (existingMock !== void 0 && !vi.isMockFunction(existingMock)) throw new TypeError("mockFn expects a Vitest mock function");
  return calledWithFn({ mock: existingMock });
};
var isMockObject = (obj) => {
  if ((typeof obj !== "object" || obj === null) && typeof obj !== "function") return false;
  return "_isMockObject" in obj;
};
function mocked(obj, _deep) {
  return obj;
}
function mockedFn(obj) {
  return obj;
}
var stub = () => {
  return new Proxy({}, { get: (obj, property) => {
    if (property in obj) return obj[property];
    return vi.fn();
  } });
};
export {
  CaptorMatcher,
  Matcher,
  VitestMockExtended,
  any,
  anyArray,
  anyBoolean,
  anyFunction,
  anyMap,
  anyNumber,
  anyObject,
  anySet,
  anyString,
  anySymbol,
  arrayIncludes,
  calledWithFn,
  captor,
  isA,
  isMockObject,
  mapHas,
  matches,
  mock,
  mockClear,
  mockDeep,
  mockFn,
  mockReset,
  mocked,
  mockedFn,
  notEmpty,
  notNull,
  notUndefined,
  objectContainsKey,
  objectContainsValue,
  setHas,
  stub
};
