var __create = Object.create;
var __defProp = Object.defineProperty;
var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
var __getOwnPropNames = Object.getOwnPropertyNames;
var __getProtoOf = Object.getPrototypeOf;
var __hasOwnProp = Object.prototype.hasOwnProperty;
var __commonJS = (cb, mod) => function __require() {
  try {
    return mod || (0, cb[__getOwnPropNames(cb)[0]])((mod = { exports: {} }).exports, mod), mod.exports;
  } catch (e) {
    throw mod = 0, e;
  }
};
var __copyProps = (to, from, except, desc) => {
  if (from && typeof from === "object" || typeof from === "function") {
    for (let key of __getOwnPropNames(from))
      if (!__hasOwnProp.call(to, key) && key !== except)
        __defProp(to, key, { get: () => from[key], enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable });
  }
  return to;
};
var __toESM = (mod, isNodeMode, target) => (target = mod != null ? __create(__getProtoOf(mod)) : {}, __copyProps(
  // If the importer is in node compatibility mode or this is not an ESM
  // file that has been converted to a CommonJS file using a Babel-
  // compatible transform (i.e. "__esModule" has not been set), then set
  // "default" to the CommonJS "module.exports" for node compatibility.
  isNodeMode || !mod || !mod.__esModule ? __defProp(target, "default", { value: mod, enumerable: true }) : target,
  mod
));

// fixtures/plugin-mocks/node_modules/glob-to-regexp/index.js
var require_glob_to_regexp = __commonJS({
  "fixtures/plugin-mocks/node_modules/glob-to-regexp/index.js"(exports, module) {
    module.exports = function(glob2, opts) {
      if (typeof glob2 !== "string") {
        throw new TypeError("Expected a string");
      }
      var str = String(glob2);
      var reStr = "";
      var extended = opts ? !!opts.extended : false;
      var globstar = opts ? !!opts.globstar : false;
      var inGroup = false;
      var flags = opts && typeof opts.flags === "string" ? opts.flags : "";
      var c;
      for (var i = 0, len = str.length; i < len; i++) {
        c = str[i];
        switch (c) {
          case "/":
          case "$":
          case "^":
          case "+":
          case ".":
          case "(":
          case ")":
          case "=":
          case "!":
          case "|":
            reStr += "\\" + c;
            break;
          case "?":
            if (extended) {
              reStr += ".";
              break;
            }
          case "[":
          case "]":
            if (extended) {
              reStr += c;
              break;
            }
          case "{":
            if (extended) {
              inGroup = true;
              reStr += "(";
              break;
            }
          case "}":
            if (extended) {
              inGroup = false;
              reStr += ")";
              break;
            }
          case ",":
            if (inGroup) {
              reStr += "|";
              break;
            }
            reStr += "\\" + c;
            break;
          case "*":
            var prevChar = str[i - 1];
            var starCount = 1;
            while (str[i + 1] === "*") {
              starCount++;
              i++;
            }
            var nextChar = str[i + 1];
            if (!globstar) {
              reStr += ".*";
            } else {
              var isGlobstar = starCount > 1 && (prevChar === "/" || prevChar === void 0) && (nextChar === "/" || nextChar === void 0);
              if (isGlobstar) {
                reStr += "((?:[^/]*(?:/|$))*)";
                i++;
              } else {
                reStr += "([^/]*)";
              }
            }
            break;
          default:
            reStr += c;
        }
      }
      if (!flags || !~flags.indexOf("g")) {
        reStr = "^" + reStr + "$";
      }
      return new RegExp(reStr, flags);
    };
  }
});

// fixtures/plugin-mocks/node_modules/@fetch-mock/vitest/dist/esm/index.js
import { vi } from "vitest";

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/Matchers.js
var import_glob_to_regexp = __toESM(require_glob_to_regexp(), 1);

// fixtures/plugin-mocks/node_modules/regexparam/dist/index.mjs
function parse(input, loose) {
  if (input instanceof RegExp) return { keys: false, pattern: input };
  var c, o, tmp, ext, keys = [], pattern = "", arr = input.split("/");
  arr[0] || arr.shift();
  while (tmp = arr.shift()) {
    c = tmp[0];
    if (c === "*") {
      keys.push(c);
      pattern += tmp[1] === "?" ? "(?:/(.*))?" : "/(.*)";
    } else if (c === ":") {
      o = tmp.indexOf("?", 1);
      ext = tmp.indexOf(".", 1);
      keys.push(tmp.substring(1, !!~o ? o : !!~ext ? ext : tmp.length));
      pattern += !!~o && !~ext ? "(?:/([^/]+?))?" : "/([^/]+?)";
      if (!!~ext) pattern += (!!~o ? "?" : "") + "\\" + tmp.substring(ext);
    } else {
      pattern += "/" + tmp;
    }
  }
  return {
    keys,
    pattern: new RegExp("^" + pattern + (loose ? "(?=$|/)" : "/?$"), "i")
  };
}

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/TypeDescriptor.js
var valueTypes = /* @__PURE__ */ new Set([
  "boolean",
  "number",
  "null",
  "string",
  "undefined"
]);
var referenceTypes = /* @__PURE__ */ new Set(["array", "function", "object", "symbol"]);
var detectableTypes = /* @__PURE__ */ new Set([
  "boolean",
  "function",
  "number",
  "string",
  "symbol"
]);
var typeConstructors = /* @__PURE__ */ new Set([Boolean, Number, String]);
var TypeDescriptor = class _TypeDescriptor {
  constructor(value) {
    this.name = _TypeDescriptor.of(value);
    this.isValueType = _TypeDescriptor.isValueType(value);
    this.isReferenceType = _TypeDescriptor.isReferenceType(value);
    this.isArray = _TypeDescriptor.isArray(value);
    this.isBoolean = _TypeDescriptor.isBoolean(value);
    this.isFunction = _TypeDescriptor.isFunction(value);
    this.isNull = _TypeDescriptor.isNull(value);
    this.isNumber = _TypeDescriptor.isNumber(value);
    this.isObject = _TypeDescriptor.isObject(value);
    this.isString = _TypeDescriptor.isString(value);
    this.isSymbol = _TypeDescriptor.isSymbol(value);
    this.isUndefined = _TypeDescriptor.isUndefined(value);
  }
  static of(value) {
    if (value === null) {
      return "null";
    }
    if (value === void 0) {
      return "undefined";
    }
    const detectedType = typeof value;
    if (detectableTypes.has(detectedType)) {
      return detectedType;
    }
    if (detectedType === "object") {
      if (Array.isArray(value)) {
        return "array";
      }
      if (typeConstructors.has(value.constructor)) {
        return value.constructor.name.toLowerCase();
      }
      return detectedType;
    }
    throw new Error("Failed due to an unknown type.");
  }
  static from(value) {
    return new _TypeDescriptor(value);
  }
  static isValueType(value) {
    return valueTypes.has(_TypeDescriptor.of(value));
  }
  static isReferenceType(value) {
    return referenceTypes.has(_TypeDescriptor.of(value));
  }
  static isArray(value) {
    return _TypeDescriptor.of(value) === "array";
  }
  static isBoolean(value) {
    return _TypeDescriptor.of(value) === "boolean";
  }
  static isFunction(value) {
    return _TypeDescriptor.of(value) === "function";
  }
  static isNull(value) {
    return _TypeDescriptor.of(value) === "null";
  }
  static isNumber(value) {
    return _TypeDescriptor.of(value) === "number";
  }
  static isObject(value) {
    return _TypeDescriptor.of(value) === "object";
  }
  static isString(value) {
    return _TypeDescriptor.of(value) === "string";
  }
  static isSymbol(value) {
    return _TypeDescriptor.of(value) === "symbol";
  }
  static isUndefined(value) {
    return _TypeDescriptor.of(value) === "undefined";
  }
};

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/IsSubsetOf.js
var allowedTypes = /* @__PURE__ */ new Set(["array", "object", "function", "null"]);
var isSubsetOf = function(subset, superset, visited = []) {
  const subsetType = TypeDescriptor.of(subset);
  const supersetType = TypeDescriptor.of(superset);
  if (!allowedTypes.has(subsetType)) {
    throw new Error(`Type '${subsetType}' is not supported.`);
  }
  if (!allowedTypes.has(supersetType)) {
    throw new Error(`Type '${supersetType}' is not supported.`);
  }
  if (TypeDescriptor.isFunction(subset)) {
    if (!TypeDescriptor.isFunction(superset)) {
      throw new Error(`Types '${subsetType}' and '${supersetType}' do not match.`);
    }
    return subset.toString() === superset.toString();
  }
  if (TypeDescriptor.isArray(subset)) {
    if (!TypeDescriptor.isArray(superset)) {
      throw new Error(`Types '${subsetType}' and '${supersetType}' do not match.`);
    }
    if (subset.length > superset.length) {
      return false;
    }
    for (const subsetItem of subset) {
      const subsetItemType = TypeDescriptor.of(subsetItem);
      let isItemInSuperset;
      switch (subsetItemType) {
        case "array":
        case "object":
        case "function": {
          if (visited.includes(subsetItem)) {
            continue;
          }
          visited.push(subsetItem);
          isItemInSuperset = superset.some((supersetItem) => {
            try {
              return isSubsetOf(subsetItem, supersetItem, visited);
            } catch {
              return false;
            }
          });
          break;
        }
        default: {
          isItemInSuperset = superset.includes(subsetItem);
        }
      }
      if (!isItemInSuperset) {
        return false;
      }
    }
    return true;
  }
  if (TypeDescriptor.isObject(subset)) {
    if (!TypeDescriptor.isObject(superset) || TypeDescriptor.isArray(superset)) {
      throw new Error(`Types '${subsetType}' and '${supersetType}' do not match.`);
    }
    if (Object.keys(subset).length > Object.keys(superset).length) {
      return false;
    }
    for (const [subsetKey, subsetValue] of Object.entries(subset)) {
      const supersetValue = superset[subsetKey];
      const subsetValueType = TypeDescriptor.of(subsetValue);
      switch (subsetValueType) {
        case "array":
        case "object":
        case "function": {
          if (visited.includes(subsetValue)) {
            continue;
          }
          visited.push(subsetValue);
          try {
            const isInSuperset = isSubsetOf(subsetValue, supersetValue, visited);
            if (!isInSuperset) {
              return false;
            }
          } catch {
            return false;
          }
          break;
        }
        default: {
          if (subsetValue !== supersetValue) {
            return false;
          }
        }
      }
    }
    return true;
  }
  if (TypeDescriptor.isNull(subset)) {
    if (!TypeDescriptor.isNull(superset)) {
      throw new Error(`Types '${subsetType}' and '${supersetType}' do not match.`);
    }
    return true;
  }
  throw new Error("Invalid operation.");
};
isSubsetOf.structural = function(subset, superset, visited = []) {
  if (!TypeDescriptor.isObject(subset)) {
    throw new Error(`Type '${TypeDescriptor.of(subset)}' is not supported.`);
  }
  if (!TypeDescriptor.isObject(superset)) {
    throw new Error(`Type '${TypeDescriptor.of(superset)}' is not supported.`);
  }
  for (const [subsetKey, subsetValue] of Object.entries(subset)) {
    if (superset[subsetKey] === void 0) {
      return false;
    }
    const subsetValueType = TypeDescriptor.of(subsetValue);
    const supersetValue = superset[subsetKey];
    if (subsetValueType === "object") {
      if (visited.includes(subsetValue)) {
        continue;
      }
      visited.push(subsetValue);
      try {
        const isInSuperset = isSubsetOf.structural(subsetValue, supersetValue, visited);
        if (!isInSuperset) {
          return false;
        }
      } catch {
        return false;
      }
    }
  }
  return true;
};

// fixtures/plugin-mocks/node_modules/dequal/dist/index.mjs
var has = Object.prototype.hasOwnProperty;
function find(iter, tar, key) {
  for (key of iter.keys()) {
    if (dequal(key, tar)) return key;
  }
}
function dequal(foo, bar) {
  var ctor, len, tmp;
  if (foo === bar) return true;
  if (foo && bar && (ctor = foo.constructor) === bar.constructor) {
    if (ctor === Date) return foo.getTime() === bar.getTime();
    if (ctor === RegExp) return foo.toString() === bar.toString();
    if (ctor === Array) {
      if ((len = foo.length) === bar.length) {
        while (len-- && dequal(foo[len], bar[len])) ;
      }
      return len === -1;
    }
    if (ctor === Set) {
      if (foo.size !== bar.size) {
        return false;
      }
      for (len of foo) {
        tmp = len;
        if (tmp && typeof tmp === "object") {
          tmp = find(bar, tmp);
          if (!tmp) return false;
        }
        if (!bar.has(tmp)) return false;
      }
      return true;
    }
    if (ctor === Map) {
      if (foo.size !== bar.size) {
        return false;
      }
      for (len of foo) {
        tmp = len[0];
        if (tmp && typeof tmp === "object") {
          tmp = find(bar, tmp);
          if (!tmp) return false;
        }
        if (!dequal(len[1], bar.get(tmp))) {
          return false;
        }
      }
      return true;
    }
    if (ctor === ArrayBuffer) {
      foo = new Uint8Array(foo);
      bar = new Uint8Array(bar);
    } else if (ctor === DataView) {
      if ((len = foo.byteLength) === bar.byteLength) {
        while (len-- && foo.getInt8(len) === bar.getInt8(len)) ;
      }
      return len === -1;
    }
    if (ArrayBuffer.isView(foo)) {
      if ((len = foo.byteLength) === bar.byteLength) {
        while (len-- && foo[len] === bar[len]) ;
      }
      return len === -1;
    }
    if (!ctor || typeof foo === "object") {
      len = 0;
      for (ctor in foo) {
        if (has.call(foo, ctor) && ++len && !has.call(bar, ctor)) return false;
        if (!(ctor in bar) || !dequal(foo[ctor], bar[ctor])) return false;
      }
      return Object.keys(bar).length === len;
    }
  }
  return foo !== foo && bar !== bar;
}

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/RequestUtils.js
var absoluteUrlRX = new RegExp("^[a-z]+://|^data:", "i");
var protocolRelativeUrlRX = new RegExp("^//", "i");
function hasCredentialsInUrl(url) {
  const urlObject = new URL(url, !absoluteUrlRX.test(url) ? "http://dummy" : void 0);
  return Boolean(urlObject.username || urlObject.password);
}
function normalizeUrl(url, allowRelativeUrls) {
  if (url instanceof URL) {
    return url.href;
  }
  const primitiveUrl = String(url).valueOf();
  if (absoluteUrlRX.test(primitiveUrl)) {
    return new URL(primitiveUrl).href;
  }
  if (protocolRelativeUrlRX.test(primitiveUrl)) {
    return new URL(primitiveUrl, "http://dummy").href.replace(/^[a-z]+:/, "");
  }
  if ("location" in globalThis) {
    if (primitiveUrl.startsWith("/")) {
      return `${globalThis.location.origin}${primitiveUrl}`;
    } else {
      return `${globalThis.location.href}/${primitiveUrl}`;
    }
  } else if (allowRelativeUrls) {
    const urlInstance = new URL(primitiveUrl, "http://dummy");
    return urlInstance.pathname + urlInstance.search;
  } else {
    throw new Error("Relative urls are not support by default in node.js tests. Either use a utility such as jsdom to define globalThis.location or set `fetchMock.config.allowRelativeUrls = true`");
  }
}
function createCallLogFromUrlAndOptions(url, options) {
  const pendingPromises = [];
  if (typeof url === "string" || url instanceof String || url instanceof URL) {
    const normalizedUrl = normalizeUrl(url, true);
    const derivedOptions = options ? { ...options } : {};
    if (derivedOptions.headers) {
      derivedOptions.headers = normalizeHeaders(derivedOptions.headers);
    }
    derivedOptions.method = derivedOptions.method ? derivedOptions.method.toLowerCase() : "get";
    return {
      args: [url, options],
      url: normalizedUrl,
      queryParams: new URLSearchParams(getQuery(normalizedUrl)),
      options: derivedOptions,
      signal: derivedOptions.signal,
      pendingPromises
    };
  }
  if (typeof url === "object") {
    throw new TypeError("fetch-mock: Unrecognised Request object. Read the Config and Installation sections of the docs");
  } else {
    throw new TypeError("fetch-mock: Invalid arguments passed to fetch");
  }
}
async function createCallLogFromRequest(request, options) {
  const pendingPromises = [];
  const derivedOptions = {
    method: request.method
  };
  try {
    try {
      derivedOptions.body = await request.clone().formData();
    } catch {
      derivedOptions.body = await request.clone().text();
    }
  } catch {
  }
  if (request.headers) {
    derivedOptions.headers = normalizeHeaders(request.headers);
  }
  const url = normalizeUrl(request.url, true);
  const callLog = {
    args: [request, options],
    url,
    queryParams: new URLSearchParams(getQuery(url)),
    options: Object.assign(derivedOptions, options || {}),
    request,
    signal: options && options.signal || request.signal,
    pendingPromises
  };
  return callLog;
}
function getPath(url) {
  const u = absoluteUrlRX.test(url) ? new URL(url) : new URL(url, "http://dummy");
  return u.pathname;
}
function getHost(url) {
  if (absoluteUrlRX.test(url)) {
    return new URL(url).host;
  } else if ("location" in globalThis) {
    return globalThis.location.host;
  }
  return null;
}
function getQuery(url) {
  const u = absoluteUrlRX.test(url) ? new URL(url) : new URL(url, "http://dummy");
  return u.search ? u.search.substr(1) : "";
}
function normalizeHeaders(headers) {
  let entries;
  if (headers instanceof Headers) {
    entries = [...headers.entries()];
  } else if (Array.isArray(headers)) {
    entries = headers;
  } else {
    entries = Object.entries(headers);
  }
  return Object.fromEntries(entries.map(([key, val]) => [key.toLowerCase(), String(val).valueOf()]));
}

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/Matchers.js
var isUrlMatcher = (matcher) => matcher instanceof RegExp || typeof matcher === "string" || typeof matcher === "object" && "href" in matcher;
var isFunctionMatcher = (matcher) => typeof matcher === "function";
var stringMatchers = {
  begin: (targetString) => ({ url }) => url.startsWith(targetString),
  end: (targetString) => ({ url }) => url.endsWith(targetString),
  include: (targetString) => ({ url }) => url.includes(targetString),
  glob: (targetString) => {
    const urlRX = (0, import_glob_to_regexp.default)(targetString);
    return ({ url }) => urlRX.test(url);
  },
  express: (targetString) => {
    const urlRX = parse(targetString);
    return (callLog) => {
      const vals = urlRX.pattern.exec(getPath(callLog.url));
      if (!vals) {
        callLog.expressParams = {};
        return false;
      }
      vals.shift();
      callLog.expressParams = urlRX.keys.reduce((map, paramName, i) => vals[i] ? Object.assign(map, { [paramName]: vals[i] }) : map, {});
      return true;
    };
  },
  path: (targetString) => {
    const dotlessTargetString = getPath(targetString);
    return ({ url }) => {
      const path = getPath(url);
      return path === targetString || path === dotlessTargetString;
    };
  },
  host: (targetString) => {
    return ({ url }) => targetString === getHost(url);
  }
};
var getHeaderMatcher = ({ headers: expectedHeaders }) => {
  if (!expectedHeaders) {
    return;
  }
  const expectation = normalizeHeaders(expectedHeaders);
  return ({ options: { headers = {} } }) => {
    const lowerCaseHeaders = normalizeHeaders(headers);
    return Object.keys(expectation).every((headerName) => lowerCaseHeaders[headerName] === expectation[headerName]);
  };
};
var getMissingHeaderMatcher = ({ missingHeaders: expectedMissingHeaders }) => {
  if (!expectedMissingHeaders) {
    return;
  }
  const expectation = expectedMissingHeaders.map((header) => header.toLowerCase());
  return ({ options: { headers = {} } }) => {
    const lowerCaseHeaders = normalizeHeaders(headers);
    return expectation.every((headerName) => !(headerName in lowerCaseHeaders));
  };
};
var getMethodMatcher = ({ method: expectedMethod }) => {
  if (!expectedMethod) {
    return;
  }
  return ({ options: { method } = {} }) => {
    const actualMethod = method ? method.toLowerCase() : "get";
    return expectedMethod === actualMethod;
  };
};
var getQueryParamsMatcher = ({ query: passedQuery }) => {
  if (!passedQuery) {
    return;
  }
  const expectedQuery = new URLSearchParams();
  for (const [key, value] of Object.entries(passedQuery)) {
    if (Array.isArray(value)) {
      for (const item of value) {
        expectedQuery.append(key, typeof item === "object" || typeof item === "undefined" ? "" : item.toString());
      }
    } else {
      expectedQuery.append(key, typeof value === "object" || typeof value === "undefined" ? "" : value.toString());
    }
  }
  const keys = Array.from(expectedQuery.keys());
  return ({ queryParams }) => {
    return keys.every((key) => {
      const expectedValues = expectedQuery.getAll(key).sort();
      const actualValues = queryParams.getAll(key).sort();
      if (expectedValues.length !== actualValues.length) {
        return false;
      }
      if (Array.isArray(passedQuery[key])) {
        return expectedValues.every((expected, index) => expected === actualValues[index]);
      }
      return dequal(actualValues, expectedValues);
    });
  };
};
var getExpressParamsMatcher = ({ params: expectedParams, url }) => {
  if (!expectedParams) {
    return;
  }
  if (!(typeof url === "string" && /express:/.test(url))) {
    throw new Error("fetch-mock: matching on params is only possible when using an express: matcher");
  }
  const expectedKeys = Object.keys(expectedParams);
  return ({ expressParams = {} }) => {
    return expectedKeys.every((key) => expressParams[key] === expectedParams[key]);
  };
};
var formDataToObject = (formData) => {
  const fields = [...formData];
  const result = {};
  fields.forEach(([key, value]) => {
    result[key] = result[key] || [];
    result[key].push(value);
  });
  return result;
};
var getBodyMatcher = (route) => {
  let { body: expectedBody } = route;
  let expectedBodyType = "json";
  if (!expectedBody) {
    return;
  }
  if (expectedBody instanceof FormData) {
    expectedBodyType = "formData";
    expectedBody = formDataToObject(expectedBody);
  }
  return ({ options: { body, method = "get" } }) => {
    if (["get", "head"].includes(method.toLowerCase())) {
      return false;
    }
    let sentBody;
    try {
      if (typeof body === "string") {
        sentBody = JSON.parse(body);
        if (expectedBodyType !== "json") {
          return false;
        }
      }
    } catch {
    }
    if (body instanceof FormData) {
      if (expectedBodyType !== "formData") {
        return false;
      }
      sentBody = formDataToObject(body);
    }
    return sentBody && (route.matchPartialBody ? isSubsetOf(expectedBody, sentBody) : dequal(expectedBody, sentBody));
  };
};
var getFunctionMatcher = ({ matcherFunction }) => matcherFunction;
var getRegexpMatcher = (regexp) => ({ url }) => regexp.test(url);
var getFullUrlMatcher = (route, matcherUrl, query) => {
  const expectedUrl = normalizeUrl(matcherUrl, route.allowRelativeUrls);
  if (route.url === matcherUrl) {
    route.url = expectedUrl;
  }
  return ({ url }) => {
    if (query && expectedUrl.indexOf("?")) {
      return getPath(url) === getPath(expectedUrl);
    }
    return normalizeUrl(url, true) === expectedUrl;
  };
};
var getUrlMatcher = (route) => {
  const { url: matcherUrl, query } = route;
  if (matcherUrl === "*") {
    return () => true;
  }
  if (matcherUrl instanceof RegExp) {
    return getRegexpMatcher(matcherUrl);
  }
  if (matcherUrl instanceof URL) {
    if (matcherUrl.href) {
      return getFullUrlMatcher(route, matcherUrl.href, query);
    }
  }
  if (typeof matcherUrl === "string") {
    for (const shorthand in stringMatchers) {
      if (matcherUrl.indexOf(`${shorthand}:`) === 0) {
        const urlFragment = matcherUrl.replace(new RegExp(`^${shorthand}:`), "");
        return stringMatchers[shorthand](urlFragment);
      }
    }
    return getFullUrlMatcher(route, matcherUrl, query);
  }
  if (typeof matcherUrl === "object") {
    const matchers = Object.entries(matcherUrl).map(([key, pattern]) => {
      if (key === "regexp") {
        return getRegexpMatcher(pattern);
      } else if (key in stringMatchers) {
        return stringMatchers[key](pattern);
      } else {
        throw new Error(`unrecognised url matching pattern: ${key}`);
      }
    });
    return (route2) => matchers.every((matcher) => matcher(route2));
  }
};
var builtInMatchers = [
  { name: "url", matcher: getUrlMatcher },
  { name: "query", matcher: getQueryParamsMatcher },
  { name: "method", matcher: getMethodMatcher },
  { name: "headers", matcher: getHeaderMatcher },
  { name: "missingHeaders", matcher: getMissingHeaderMatcher },
  { name: "params", matcher: getExpressParamsMatcher },
  { name: "body", matcher: getBodyMatcher, usesBody: true },
  { name: "matcherFunction", matcher: getFunctionMatcher }
];

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/StatusTextMap.js
var statusTextMap = {
  100: "Continue",
  101: "Switching Protocols",
  102: "Processing",
  200: "OK",
  201: "Created",
  202: "Accepted",
  203: "Non-Authoritative Information",
  204: "No Content",
  205: "Reset Content",
  206: "Partial Content",
  207: "Multi-Status",
  208: "Already Reported",
  226: "IM Used",
  300: "Multiple Choices",
  301: "Moved Permanently",
  302: "Found",
  303: "See Other",
  304: "Not Modified",
  305: "Use Proxy",
  307: "Temporary Redirect",
  308: "Permanent Redirect",
  400: "Bad Request",
  401: "Unauthorized",
  402: "Payment Required",
  403: "Forbidden",
  404: "Not Found",
  405: "Method Not Allowed",
  406: "Not Acceptable",
  407: "Proxy Authentication Required",
  408: "Request Timeout",
  409: "Conflict",
  410: "Gone",
  411: "Length Required",
  412: "Precondition Failed",
  413: "Payload Too Large",
  414: "URI Too Long",
  415: "Unsupported Media Type",
  416: "Range Not Satisfiable",
  417: "Expectation Failed",
  418: "I'm a teapot",
  421: "Misdirected Request",
  422: "Unprocessable Entity",
  423: "Locked",
  424: "Failed Dependency",
  425: "Unordered Collection",
  426: "Upgrade Required",
  428: "Precondition Required",
  429: "Too Many Requests",
  431: "Request Header Fields Too Large",
  451: "Unavailable For Legal Reasons",
  500: "Internal Server Error",
  501: "Not Implemented",
  502: "Bad Gateway",
  503: "Service Unavailable",
  504: "Gateway Timeout",
  505: "HTTP Version Not Supported",
  506: "Variant Also Negotiates",
  507: "Insufficient Storage",
  508: "Loop Detected",
  509: "Bandwidth Limit Exceeded",
  510: "Not Extended",
  511: "Network Authentication Required"
};
var StatusTextMap_default = statusTextMap;

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/Route.js
var __classPrivateFieldSet = function(receiver, state, value, kind, f) {
  if (kind === "m") throw new TypeError("Private method is not writable");
  if (kind === "a" && !f) throw new TypeError("Private accessor was defined without a setter");
  if (typeof state === "function" ? receiver !== state || !f : !state.has(receiver)) throw new TypeError("Cannot write private member to an object whose class did not declare it");
  return kind === "a" ? f.call(receiver, value) : f ? f.value = value : state.set(receiver, value), value;
};
var __classPrivateFieldGet = function(receiver, state, kind, f) {
  if (kind === "a" && !f) throw new TypeError("Private accessor was defined without a getter");
  if (typeof state === "function" ? receiver !== state || !f : !state.has(receiver)) throw new TypeError("Cannot read private member from an object whose class did not declare it");
  return kind === "m" ? f : kind === "a" ? f.call(receiver) : f ? f.value : state.get(receiver);
};
var _Route_instances;
var _a;
var _Route_responseSubscriptions;
var _Route_validate;
var _Route_sanitize;
var _Route_generateMatcher;
var _Route_limit;
var _Route_delayResponse;
var RouteConfigWrapper = class {
  constructor(config) {
    Object.assign(this, config);
  }
};
function isBodyInit(body) {
  return body instanceof Blob || body instanceof ArrayBuffer || ArrayBuffer.isView(body) || body instanceof DataView || body instanceof FormData || body instanceof ReadableStream || body instanceof URLSearchParams || body instanceof String || typeof body === "string" || body === null;
}
function sanitizeStatus(status) {
  if (status === 0) {
    return 200;
  }
  if (!status) {
    return 200;
  }
  if (typeof status === "number" && parseInt(String(status), 10) !== status && status >= 200 || status < 600) {
    return status;
  }
  throw new TypeError(`fetch-mock: Invalid status ${status} passed on response object.
To respond with a JSON object that has status as a property assign the object to body
e.g. {"body": {"status: "registered"}}`);
}
var Route = class {
  constructor(config) {
    _Route_instances.add(this);
    _Route_responseSubscriptions.set(this, void 0);
    this.init(config);
  }
  init(config) {
    this.config = config;
    __classPrivateFieldSet(this, _Route_responseSubscriptions, [], "f");
    __classPrivateFieldGet(this, _Route_instances, "m", _Route_sanitize).call(this);
    __classPrivateFieldGet(this, _Route_instances, "m", _Route_validate).call(this);
    __classPrivateFieldGet(this, _Route_instances, "m", _Route_generateMatcher).call(this);
    __classPrivateFieldGet(this, _Route_instances, "m", _Route_limit).call(this);
    __classPrivateFieldGet(this, _Route_instances, "m", _Route_delayResponse).call(this);
  }
  reset() {
  }
  waitFor(awaitedRoutes) {
    const { response } = this.config;
    this.config.response = Promise.all(awaitedRoutes.map((awaitedRoute) => new Promise((res) => awaitedRoute.onRespond(() => {
      res(void 0);
    })))).then(() => response);
  }
  onRespond(func) {
    __classPrivateFieldGet(this, _Route_responseSubscriptions, "f").push(func);
  }
  constructResponse(responseInput) {
    const responseOptions = this.constructResponseOptions(responseInput);
    const body = this.constructResponseBody(responseInput, responseOptions);
    const responsePackage = {
      response: new this.config.Response(body, responseOptions),
      responseOptions,
      responseInput
    };
    __classPrivateFieldGet(this, _Route_responseSubscriptions, "f").forEach((func) => func());
    return responsePackage;
  }
  constructResponseOptions(responseInput) {
    const options = responseInput.options || {};
    options.status = sanitizeStatus(responseInput.status);
    options.statusText = StatusTextMap_default[options.status];
    options.headers = new this.config.Headers(responseInput.headers);
    return options;
  }
  constructResponseBody(responseInput, responseOptions) {
    let body = responseInput.body;
    const bodyIsBodyInit = isBodyInit(body);
    if (!bodyIsBodyInit) {
      if (typeof body === "undefined") {
        body = null;
      } else if (typeof body === "object") {
        body = JSON.stringify(body);
        if (!responseOptions.headers.has("Content-Type")) {
          responseOptions.headers.set("Content-Type", "application/json");
        }
      } else {
        throw new TypeError("Invalid body provided to construct response");
      }
    }
    if (this.config.includeContentLength && !responseOptions.headers.has("Content-Length") && !(body instanceof ReadableStream) && !(body instanceof FormData)) {
      let length = 0;
      if (body instanceof Blob) {
        length = body.size;
      } else if (body instanceof ArrayBuffer || ArrayBuffer.isView(body) || body instanceof DataView) {
        length = body.byteLength;
      } else if (body instanceof URLSearchParams) {
        length = body.toString().length;
      } else if (typeof body === "string" || body instanceof String) {
        length = body.length;
      }
      responseOptions.headers.set("Content-Length", length.toString());
    }
    return body;
  }
  static defineMatcher(matcher) {
    _a.registeredMatchers.push(matcher);
  }
};
_a = Route, _Route_responseSubscriptions = /* @__PURE__ */ new WeakMap(), _Route_instances = /* @__PURE__ */ new WeakSet(), _Route_validate = function _Route_validate2() {
  if (["matched", "unmatched"].includes(this.config.name)) {
    throw new Error(`fetch-mock: Routes cannot use the reserved name \`${this.config.name}\``);
  }
  if (!("response" in this.config)) {
    throw new Error("fetch-mock: Each route must define a response");
  }
  if (!_a.registeredMatchers.some(({ name }) => name in this.config)) {
    throw new Error("fetch-mock: Each route must specify some criteria for matching calls to fetch. To match all calls use '*'");
  }
}, _Route_sanitize = function _Route_sanitize2() {
  if (this.config.method) {
    this.config.method = this.config.method.toLowerCase();
  }
}, _Route_generateMatcher = function _Route_generateMatcher2() {
  const activeMatchers = _a.registeredMatchers.filter(({ name }) => name in this.config).map(({ matcher, usesBody }) => ({
    matcher: matcher(this.config),
    usesBody
  }));
  this.config.usesBody = activeMatchers.some(({ usesBody }) => usesBody);
  this.matcher = (normalizedRequest) => activeMatchers.every(({ matcher }) => matcher(normalizedRequest));
}, _Route_limit = function _Route_limit2() {
  if (!this.config.repeat) {
    return;
  }
  const originalMatcher = this.matcher;
  let timesLeft = this.config.repeat;
  this.matcher = (callLog) => {
    const match = timesLeft && originalMatcher(callLog);
    if (match) {
      timesLeft--;
      return true;
    }
  };
  this.reset = () => {
    timesLeft = this.config.repeat;
  };
}, _Route_delayResponse = function _Route_delayResponse2() {
  if (this.config.delay) {
    const { response } = this.config;
    this.config.response = () => {
      return new Promise((res) => setTimeout(() => res(response), this.config.delay));
    };
  }
};
Route.registeredMatchers = [];
builtInMatchers.forEach(Route.defineMatcher);
var Route_default = Route;

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/Router.js
var responseConfigProps = [
  "body",
  "headers",
  "throws",
  "status",
  "redirectUrl"
];
function nameToOptions(options) {
  return typeof options === "string" ? { name: options } : options;
}
function isPromise(response) {
  return typeof response.then === "function";
}
function normalizeResponseInput(responseInput) {
  if (typeof responseInput === "number") {
    return {
      status: responseInput
    };
  } else if (typeof responseInput === "string" || shouldSendAsObject(responseInput)) {
    return {
      body: responseInput
    };
  }
  return responseInput;
}
function shouldSendAsObject(responseInput) {
  if (responseConfigProps.some((prop) => prop in responseInput)) {
    if (Object.keys(responseInput).every((key) => responseConfigProps.includes(key))) {
      return false;
    }
    return true;
  }
  return true;
}
function throwSpecExceptions({ url, options: { headers, method, body } }) {
  if (headers) {
    Object.entries(headers).forEach(([key]) => {
      if (/\s/.test(key)) {
        throw new TypeError("Invalid name");
      }
    });
  }
  if (hasCredentialsInUrl(url)) {
    throw new TypeError(`Request cannot be constructed from a URL that includes credentials: ${url}`);
  }
  if (["get", "head"].includes(method) && body) {
    throw new TypeError("Request with GET/HEAD method cannot have body.");
  }
}
var resolveUntilResponseConfig = async (callLog) => {
  let response = callLog.route.config.response;
  while (true) {
    if (typeof response === "function") {
      response = response(callLog);
    } else if (isPromise(response)) {
      response = await response;
    } else {
      return response;
    }
  }
};
var Router = class {
  constructor(fetchMockConfig, { routes, fallbackRoute } = {}) {
    this.config = fetchMockConfig;
    this.routes = routes || [];
    this.fallbackRoute = fallbackRoute;
  }
  needsToReadBody(request) {
    return Boolean(request && this.routes.some((route) => route.config.usesBody));
  }
  execute(callLog) {
    throwSpecExceptions(callLog);
    return new Promise(async (resolve, reject) => {
      const { url, options, request, pendingPromises } = callLog;
      let eventListenerAbortController;
      if (callLog.signal) {
        const abort = () => {
          const error = new DOMException("The operation was aborted.", "AbortError");
          const requestBody = request?.body || options?.body;
          if (requestBody instanceof ReadableStream) {
            if (requestBody.locked) {
              console.warn("fetch-mock: Locked request body can't be cancelled");
            } else {
              requestBody.cancel(error);
            }
          }
          if (callLog?.response?.body) {
            if (callLog.response.body.locked) {
              console.warn("fetch-mock: Locked response body can't be cancelled");
            } else {
              callLog.response.body.cancel(error);
            }
          }
          reject(error);
        };
        if (callLog.signal.aborted) {
          abort();
        }
        eventListenerAbortController = new AbortController();
        callLog.signal.addEventListener("abort", abort, {
          once: true,
          signal: eventListenerAbortController.signal
        });
      }
      if (this.needsToReadBody(request)) {
        options.body = await options.body;
      }
      const routesToTry = this.fallbackRoute ? [...this.routes, this.fallbackRoute] : this.routes;
      const route = routesToTry.find((route2) => route2.matcher(callLog));
      if (route) {
        try {
          callLog.route = route;
          const { response, responseOptions, responseInput } = await this.generateResponse(callLog);
          const observableResponse = this.createObservableResponse(response, responseOptions, responseInput, url, pendingPromises);
          callLog.response = response;
          resolve(observableResponse);
        } catch (err) {
          reject(err);
        } finally {
          eventListenerAbortController?.abort();
        }
      } else {
        reject(new Error(`fetch-mock: No response or fallback rule to cover ${options && options.method || "GET"} to ${url}`));
      }
    });
  }
  async generateResponse(callLog) {
    const responseInput = await resolveUntilResponseConfig(callLog);
    if (responseInput instanceof Response) {
      return {
        response: responseInput.clone(),
        responseOptions: {},
        responseInput: {}
      };
    }
    const responseConfig = normalizeResponseInput(responseInput);
    if (responseConfig.throws) {
      throw responseConfig.throws;
    }
    return callLog.route.constructResponse(responseConfig);
  }
  createObservableResponse(response, responseConfig, responseInput, responseUrl, pendingPromises) {
    return new Proxy(response, {
      get: (originalResponse, name) => {
        if (responseInput.redirectUrl) {
          if (name === "url") {
            return responseInput.redirectUrl;
          }
          if (name === "redirected") {
            return true;
          }
        } else {
          if (name === "url") {
            return responseUrl;
          }
          if (name === "redirected") {
            return false;
          }
        }
        if (responseInput.status === 0) {
          if (name === "status")
            return 0;
          if (name === "statusText")
            return "";
        }
        if (typeof response[name] === "function") {
          return new Proxy(response[name], {
            apply: (func, thisArg, args) => {
              const result = func.apply(response, args);
              if (result.then) {
                pendingPromises.push(result.catch(() => void 0));
              }
              return result;
            }
          });
        }
        return originalResponse[name];
      }
    });
  }
  addRoute(matcher, response, nameOrOptions) {
    const config = {};
    if (matcher instanceof RouteConfigWrapper) {
      Object.assign(config, matcher);
    }
    if (isUrlMatcher(matcher)) {
      config.url = matcher;
    } else if (isFunctionMatcher(matcher)) {
      config.matcherFunction = matcher;
    } else {
      Object.assign(config, matcher);
    }
    if (typeof response !== "undefined") {
      config.response = response;
    }
    if (nameOrOptions) {
      Object.assign(config, typeof nameOrOptions === "string" ? nameToOptions(nameOrOptions) : nameOrOptions);
    }
    const route = new Route_default({
      ...this.config,
      ...config
    });
    if (route.config.name && this.routes.some(({ config: { name: existingName } }) => route.config.name === existingName)) {
      throw new Error("fetch-mock: Adding route with same name as existing route.");
    }
    if (route.config.waitFor) {
      const routeNamesToWaitFor = Array.isArray(route.config.waitFor) ? route.config.waitFor : [route.config.waitFor];
      const routesToAwait = [];
      routeNamesToWaitFor.forEach((routeName) => {
        const routeToAwait = this.routes.find(({ config: { name: existingName } }) => routeName === existingName);
        if (routeToAwait) {
          routesToAwait.push(routeToAwait);
        } else {
          throw new Error(`Cannot wait for route \`${routeName}\`: route of that name does not exist`);
        }
      });
      route.waitFor(routesToAwait);
    }
    this.routes.push(route);
  }
  setFallback(response) {
    if (this.fallbackRoute) {
      console.warn("calling fetchMock.catch() twice - are you sure you want to overwrite the previous fallback response");
    }
    this.fallbackRoute = new Route_default({
      matcherFunction: () => true,
      response: response || "ok",
      ...this.config
    });
    this.fallbackRoute.config.isFallback = true;
  }
  removeRoutes({ names, includeSticky, includeFallback } = {}) {
    includeFallback = includeFallback ?? true;
    this.routes = this.routes.filter(({ config: { sticky, name } }) => {
      if (sticky && !includeSticky) {
        return true;
      }
      if (!names) {
        return false;
      }
      return !names.includes(name);
    });
    if (includeFallback) {
      delete this.fallbackRoute;
    }
  }
  modifyRoute(routeName, options) {
    const route = this.routes.find(({ config: { name } }) => name === routeName);
    if (!route) {
      throw new Error(`Cannot call modifyRoute() on route \`${routeName}\`: route of that name not found`);
    }
    if (route.config.sticky) {
      throw new Error(`Cannot call modifyRoute() on route \`${routeName}\`: route is sticky and cannot be modified`);
    }
    if ("name" in options) {
      throw new Error(`Cannot rename the route \`${routeName}\` as \`${options.name}\`: renaming routes is not supported`);
    }
    if ("sticky" in options) {
      throw new Error(`Altering the stickiness of route \`${routeName}\` is not supported`);
    }
    const newConfig = { ...route.config, ...options };
    Object.entries(options).forEach(([key, value]) => {
      if (value === null) {
        delete newConfig[key];
      }
    });
    route.init(newConfig);
  }
};

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/CallHistory.js
var isName = (filter) => typeof filter === "string" && /^[\da-zA-Z-]+$/.test(filter) && !["matched", "unmatched"].includes(filter);
var isMatchedOrUnmatched = (filter) => typeof filter === "boolean" || ["matched", "unmatched"].includes(filter);
var CallHistory = class {
  constructor(config, router) {
    this.callLogs = [];
    this.config = config;
    this.router = router;
  }
  recordCall(callLog) {
    this.callLogs.push(callLog);
  }
  clear() {
    this.callLogs.forEach(({ route }) => {
      if (route) {
        route.reset();
      }
    });
    this.callLogs = [];
  }
  async flush(waitForResponseMethods) {
    const queuedPromises = this.callLogs.flatMap((call) => call.pendingPromises);
    await Promise.allSettled(queuedPromises);
    if (waitForResponseMethods) {
      await Promise.resolve();
      await this.flush();
    }
  }
  calls(filter, options) {
    let calls = [...this.callLogs];
    if (typeof filter === "undefined" && !options) {
      return calls;
    }
    if (isMatchedOrUnmatched(filter)) {
      if ([true, "matched"].includes(filter)) {
        calls = calls.filter(({ route }) => !route?.config || !route.config.isFallback);
      } else if ([false, "unmatched"].includes(filter)) {
        calls = calls.filter(({ route }) => Boolean(route?.config && route.config.isFallback));
      }
      if (!options) {
        return calls;
      }
    } else if (isName(filter)) {
      calls = calls.filter(({ route }) => route?.config?.name === filter);
      if (!options) {
        return calls;
      }
    } else {
      if (isUrlMatcher(filter)) {
        options = { url: filter, ...options || {} };
      } else {
        options = { ...filter, ...options || {} };
      }
    }
    const { matcher } = new Route_default({
      response: "ok",
      ...options
    });
    calls = calls.filter(({ url, options: options2 }) => {
      return matcher(createCallLogFromUrlAndOptions(url, options2));
    });
    return calls;
  }
  called(filter, options) {
    return Boolean(this.calls(filter, options).length);
  }
  lastCall(filter, options) {
    return this.calls(filter, options).pop();
  }
  done(routeNames) {
    let routesToCheck = this.router.routes;
    if (routeNames) {
      routeNames = Array.isArray(routeNames) ? routeNames : [routeNames];
      routesToCheck = this.router.routes.filter(({ config: { name } }) => routeNames.includes(name));
    }
    return routesToCheck.map((route) => {
      const calls = this.callLogs.filter(({ route: routeApplied }) => routeApplied === route);
      if (!calls.length) {
        console.warn(`Warning: ${route.config.name} not called`);
        return false;
      }
      const expectedTimes = route.config.repeat;
      if (!expectedTimes) {
        return true;
      }
      const actualTimes = calls.length;
      if (expectedTimes > actualTimes) {
        console.warn(`Warning: ${route.config.name} only called ${actualTimes} times, but ${expectedTimes} expected`);
        return false;
      }
      return true;
    }).every((isDone) => isDone);
  }
};
var CallHistory_default = CallHistory;

// fixtures/plugin-mocks/node_modules/fetch-mock/dist/esm/FetchMock.js
var defaultFetchMockConfig = {
  includeContentLength: true,
  matchPartialBody: false,
  Request: globalThis.Request,
  Response: globalThis.Response,
  Headers: globalThis.Headers,
  fetch: globalThis.fetch
};
var defineShorthand = (shorthandOptions) => {
  function shorthand(matcher, response, options) {
    return this.route(matcher, response, Object.assign(options || {}, shorthandOptions));
  }
  return shorthand;
};
var defineGreedyShorthand = (shorthandOptions) => {
  return function(response, options) {
    return this.route("*", response, Object.assign(options || {}, shorthandOptions));
  };
};
var FetchMock = class _FetchMock {
  constructor(config, router) {
    this.sticky = defineShorthand({ sticky: true });
    this.once = defineShorthand({ repeat: 1 });
    this.any = defineGreedyShorthand({});
    this.anyOnce = defineGreedyShorthand({ repeat: 1 });
    this.get = defineShorthand({ method: "get" });
    this.getOnce = defineShorthand({ method: "get", repeat: 1 });
    this.post = defineShorthand({ method: "post" });
    this.postOnce = defineShorthand({ method: "post", repeat: 1 });
    this.put = defineShorthand({ method: "put" });
    this.putOnce = defineShorthand({ method: "put", repeat: 1 });
    this.delete = defineShorthand({ method: "delete" });
    this.deleteOnce = defineShorthand({ method: "delete", repeat: 1 });
    this.head = defineShorthand({ method: "head" });
    this.headOnce = defineShorthand({ method: "head", repeat: 1 });
    this.patch = defineShorthand({ method: "patch" });
    this.patchOnce = defineShorthand({ method: "patch", repeat: 1 });
    this.config = config;
    this.router = new Router(this.config, {
      routes: router ? [...router.routes] : [],
      fallbackRoute: router ? router.fallbackRoute : null
    });
    this.callHistory = new CallHistory_default(this.config, this.router);
    this.fetchHandler = this.fetchHandler.bind(this);
    Object.assign(this.fetchHandler, { fetchMock: this });
  }
  createInstance() {
    return new _FetchMock({ ...this.config }, this.router);
  }
  async fetchHandler(requestInput, requestInit) {
    let callLog;
    if (requestInput instanceof this.config.Request) {
      callLog = await createCallLogFromRequest(requestInput, requestInit);
    } else {
      callLog = createCallLogFromUrlAndOptions(requestInput, requestInit);
    }
    this.callHistory.recordCall(callLog);
    const responsePromise = this.router.execute(callLog);
    callLog.pendingPromises.push(responsePromise);
    return responsePromise;
  }
  route(matcher, response, options) {
    this.router.addRoute(matcher, response, options);
    return this;
  }
  catch(response) {
    this.router.setFallback(response);
    return this;
  }
  defineMatcher(matcher) {
    Route_default.defineMatcher(matcher);
  }
  removeRoutes(options) {
    this.router.removeRoutes(options);
    return this;
  }
  removeRoute(routeName) {
    this.router.removeRoutes({ names: [routeName] });
    return this;
  }
  modifyRoute(routeName, options) {
    this.router.modifyRoute(routeName, options);
    return this;
  }
  clearHistory() {
    this.callHistory.clear();
    return this;
  }
  mockGlobal() {
    globalThis.fetch = this.fetchHandler;
    return this;
  }
  unmockGlobal() {
    globalThis.fetch = this.config.fetch;
    return this;
  }
  hardReset(options) {
    this.clearHistory();
    this.removeRoutes(options);
    this.unmockGlobal();
    return this;
  }
  spy(matcher, name) {
    const boundFetch = this.config.fetch.bind(globalThis);
    if (matcher) {
      this.route(matcher, ({ args }) => boundFetch(...args), name);
    } else {
      this.catch(({ args }) => boundFetch(...args));
    }
    return this;
  }
  spyGlobal() {
    this.mockGlobal();
    return this.spy();
  }
};
var fetchMock = new FetchMock({
  ...defaultFetchMockConfig
});

// fixtures/plugin-mocks/node_modules/@fetch-mock/vitest/dist/esm/vitest-extensions.js
import "vitest";
import { expect } from "vitest";
function getFetchMockFromInput(input) {
  const fetchMock2 = input["fetchMock"] ? input.fetchMock : input;
  if (!fetchMock2 || !(fetchMock2 instanceof FetchMock)) {
    throw new Error("Unable to get fetchMock instance!  Please make sure you passed a patched fetch or fetchMock!");
  }
  return fetchMock2;
}
var methodlessExtensions = {
  toHaveFetched: (input, filter, options) => {
    const fetchMock2 = getFetchMockFromInput(input);
    if (fetchMock2.callHistory.called(filter, options)) {
      return { pass: true, message: () => "fetch was called as expected" };
    }
    return {
      pass: false,
      message: () => `fetch should have been called with ${filter} and ${JSON.stringify(options)}`
    };
  },
  toHaveLastFetched: (input, filter, options) => {
    const fetchMock2 = getFetchMockFromInput(input);
    const allCalls = fetchMock2.callHistory.calls();
    if (!allCalls.length) {
      return {
        pass: false,
        message: () => `No calls made to fetch`
      };
    }
    const lastCall = [...allCalls].pop();
    const lastMatchingCall = [
      ...fetchMock2.callHistory.calls(filter, options)
    ].pop();
    if (lastCall === lastMatchingCall) {
      return { pass: true, message: () => "fetch was last called as expected" };
    }
    return {
      pass: false,
      message: () => `Last call to fetch should have matched ${filter} and ${JSON.stringify(options)} but was ${JSON.stringify(lastCall)}`
    };
  },
  toHaveNthFetched: (input, n, filter, options) => {
    const fetchMock2 = getFetchMockFromInput(input);
    const nthCall = fetchMock2.callHistory.calls()[n - 1];
    const matchingCalls = fetchMock2.callHistory.calls(filter, options);
    if (matchingCalls.some((call) => call === nthCall)) {
      return {
        pass: true,
        message: () => `fetch's ${n}th call was as expected`
      };
    }
    return {
      pass: false,
      message: () => `${n}th call to fetch should have matched ${filter} and ${JSON.stringify(options)} but was ${JSON.stringify(nthCall)}`
    };
  },
  toHaveFetchedTimes: (input, times, filter, options) => {
    const fetchMock2 = getFetchMockFromInput(input);
    const calls = fetchMock2.callHistory.calls(filter, options);
    if (calls.length === times) {
      return {
        pass: true,
        message: () => `fetch was called ${times} times as expected`
      };
    }
    return {
      pass: false,
      message: () => `fetch should have made ${times} calls matching ${filter} and ${JSON.stringify(options)}, but it only made ${calls.length}`
    };
  }
};
expect.extend(methodlessExtensions);
expect.extend({
  toBeDone: (input, routes) => {
    const fetchMock2 = getFetchMockFromInput(input);
    const done = fetchMock2.callHistory.done(routes);
    if (done) {
      return { pass: true, message: () => "" };
    }
    return {
      pass: false,
      message: () => `fetch has not been called the expected number of times ${routes ? `for ${routes}` : "in total"}`
    };
  }
});
function scopeExpectationFunctionToMethod(func, method) {
  return (...args) => {
    const opts = args[func.length - 1] || {};
    args[func.length - 1] = { ...opts, method };
    return func(...args);
  };
}
function scopeExpectationNameToMethod(name, humanVerb) {
  return name.replace("Fetched", humanVerb);
}
var expectMethodNameToMethodMap = {
  Got: "get",
  Posted: "post",
  Put: "put",
  Deleted: "delete",
  FetchedHead: "head",
  Patched: "patch"
};
Object.entries(expectMethodNameToMethodMap).forEach(([humanVerb, method]) => {
  const extensions = Object.fromEntries(Object.entries(methodlessExtensions).map(([name, func]) => [
    scopeExpectationNameToMethod(name, humanVerb),
    scopeExpectationFunctionToMethod(func, method)
  ]));
  expect.extend(extensions);
});

// fixtures/plugin-mocks/node_modules/@fetch-mock/vitest/dist/esm/index.js
var FetchMockVitest = class extends FetchMock {
  mockClear() {
    this.clearHistory();
    return this;
  }
  mockReset(options = { includeSticky: false }) {
    this.removeRoutes({
      ...options,
      includeFallback: true
    });
    return this.mockClear();
  }
  mockRestore(options) {
    this.unmockGlobal();
    return this.mockReset(options);
  }
};
function manageFetchMockGlobally() {
  const { clearAllMocks, resetAllMocks, restoreAllMocks, unstubAllGlobals } = vi;
  vi.clearAllMocks = () => {
    clearAllMocks.apply(vi);
    fetchMockVitest.mockClear();
    return vi;
  };
  vi.resetAllMocks = () => {
    resetAllMocks.apply(vi);
    fetchMockVitest.mockReset();
    return vi;
  };
  vi.restoreAllMocks = () => {
    restoreAllMocks.apply(vi);
    fetchMockVitest.mockRestore();
    return vi;
  };
  vi.unstubAllGlobals = () => {
    unstubAllGlobals.apply(vi);
    fetchMockVitest.mockRestore();
    return vi;
  };
}
var fetchMockVitest = new FetchMockVitest({
  ...defaultFetchMockConfig
});
var index_default = fetchMockVitest;
export {
  index_default as default,
  manageFetchMockGlobally
};
