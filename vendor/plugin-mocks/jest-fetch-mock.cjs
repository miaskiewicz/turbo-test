var __getOwnPropNames = Object.getOwnPropertyNames;
var __commonJS = (cb, mod) => function __require() {
  try {
    return mod || (0, cb[__getOwnPropNames(cb)[0]])((mod = { exports: {} }).exports, mod), mod.exports;
  } catch (e) {
    throw mod = 0, e;
  }
};

// fixtures/plugin-mocks/node_modules/jest-fetch-mock/src/createFetchMock.js
var require_createFetchMock = __commonJS({
  "fixtures/plugin-mocks/node_modules/jest-fetch-mock/src/createFetchMock.js"(exports2, module2) {
    var resolvePrimitives = () => {
      const g = globalThis;
      if (typeof g.fetch === "function" && typeof g.Response === "function" && typeof g.Request === "function" && typeof g.Headers === "function") {
        return {
          fetch: g.fetch,
          Response: g.Response,
          Request: g.Request,
          Headers: g.Headers,
          usingFallback: false
        };
      }
      const crossFetch = require("cross-fetch");
      return {
        fetch: crossFetch.fetch,
        Response: crossFetch.Response,
        Request: crossFetch.Request,
        Headers: crossFetch.Headers,
        usingFallback: true
      };
    };
    function createFetchMock2(jestLike) {
      if (!jestLike || typeof jestLike.fn !== "function") {
        throw new TypeError(
          "createFetchMock expects the jest object (or anything with a jest-compatible fn())"
        );
      }
      const primitives = resolvePrimitives();
      const ActualResponse = primitives.Response;
      const ActualRequest = primitives.Request;
      const abortError = (signal) => {
        const reason = signal && signal.reason;
        if (reason !== void 0 && !(reason && reason.name === "AbortError")) {
          return reason;
        }
        return new DOMException("The operation was aborted. ", "AbortError");
      };
      const throwIfAborted = (signal) => {
        if (signal && signal.aborted) {
          throw abortError(signal);
        }
      };
      const applyNonstandardInit = (response, init) => {
        if (init) {
          if (init.url !== void 0 && response.url !== init.url) {
            Object.defineProperty(response, "url", {
              value: init.url,
              configurable: true
            });
          }
          if (init.counter >= 1 && !response.redirected) {
            Object.defineProperty(response, "redirected", {
              value: true,
              configurable: true
            });
          }
        }
        return response;
      };
      const withDefaults = (init) => fetch.defaultResponseInit ? Object.assign({}, fetch.defaultResponseInit, init) : init;
      function responseWrapper(body, init) {
        if (body instanceof ActualResponse) {
          return body;
        }
        if (body && typeof body.constructor === "function" && body.constructor.__isFallback) {
          const response = new ActualResponse(null, init);
          response.body = body;
          const actualClone = response.clone;
          response.clone = () => {
            const clone = actualClone.call(response);
            const [body1, body2] = body.tee();
            response.body = body1;
            clone.body = body2;
            return clone;
          };
          return applyNonstandardInit(response, init);
        }
        return applyNonstandardInit(new ActualResponse(body, init), init);
      }
      function responseInit(resp, init) {
        if (typeof resp.init === "object") {
          return withDefaults(resp.init);
        }
        const merged = withDefaults(Object.assign({}, init));
        for (const field of ["status", "statusText", "headers", "url"]) {
          if (field in resp) {
            merged[field] = resp[field];
          }
        }
        return merged;
      }
      const buildRequest = (url, init) => {
        try {
          return new ActualRequest(url, init);
        } catch (error) {
          return new ActualRequest(new URL(url, "http://localhost/"), init);
        }
      };
      const normalizeRequest = (input, reqInit) => {
        if (input instanceof ActualRequest) {
          throwIfAborted(input.signal);
          return input;
        }
        const url = typeof input === "string" ? input : input != null && typeof input.toString === "function" ? input.toString() : null;
        if (url === null) {
          throw new TypeError("Unable to parse input as string or Request");
        }
        throwIfAborted(reqInit && reqInit.signal);
        return buildRequest(url, reqInit);
      };
      const toPredicate = (urlOrPredicate) => urlOrPredicate instanceof RegExp ? (input) => urlOrPredicate.test(input.url) : typeof urlOrPredicate === "string" ? (input) => input.url === urlOrPredicate : urlOrPredicate;
      const routes = [];
      const findRoute = (request) => {
        for (let i = 0; i < routes.length; i++) {
          if (routes[i].predicate(request)) {
            const route = routes[i];
            if (route.once) {
              routes.splice(i, 1);
            }
            return route;
          }
        }
      };
      function requestMatches(urlOrPredicate) {
        const predicate = toPredicate(urlOrPredicate);
        return (input, reqInit) => {
          const req = normalizeRequest(input, reqInit);
          return [predicate(req), req];
        };
      }
      function requestNotMatches(urlOrPredicate) {
        const matches = requestMatches(urlOrPredicate);
        return (input, reqInit) => {
          const [matched, request] = matches(input, reqInit);
          return [!matched, request];
        };
      }
      function staticMatches(value) {
        return (input, reqInit) => {
          return [value, normalizeRequest(input, reqInit)];
        };
      }
      const isFn = (unknown) => typeof unknown === "function";
      const toPromise = (val) => val instanceof Promise ? val : Promise.resolve(val);
      const isMocking = jestLike.fn(staticMatches(true));
      const abortAsync = () => Promise.reject(abortError());
      const respondWith = (bodyOrFunction, init, request) => isFn(bodyOrFunction) ? toPromise(bodyOrFunction(request)).then((resp) => {
        if (request.signal && request.signal.aborted) {
          throw abortError(request.signal);
        }
        if (resp instanceof ActualResponse) {
          return resp;
        }
        return typeof resp === "string" ? responseWrapper(resp, withDefaults(init)) : responseWrapper(resp.body, responseInit(resp, init));
      }) : Promise.resolve(responseWrapper(bodyOrFunction, withDefaults(init)));
      const normalizeResponse = (bodyOrFunction, init, consultRoutes) => (input, reqInit) => {
        let request;
        try {
          request = normalizeRequest(input, reqInit);
        } catch (error) {
          return Promise.reject(error);
        }
        if (consultRoutes) {
          const route = findRoute(request);
          if (route) {
            return respondWith(route.bodyOrFunction, route.init, request);
          }
        }
        let mockResult;
        try {
          mockResult = isMocking(input, reqInit);
        } catch (error) {
          return Promise.reject(error);
        }
        const [mocked, mockedRequest] = mockResult;
        return mocked ? respondWith(bodyOrFunction, init, mockedRequest) : fetch.realFetch(input, reqInit);
      };
      const defaultImplementation = normalizeResponse("", void 0, true);
      const fetch = jestLike.fn(defaultImplementation);
      fetch.mockImplementation(defaultImplementation);
      fetch.Headers = primitives.Headers;
      fetch.Response = responseWrapper;
      fetch.Request = ActualRequest;
      for (const staticMethod of ["error", "redirect", "json"]) {
        if (typeof ActualResponse[staticMethod] === "function") {
          responseWrapper[staticMethod] = ActualResponse[staticMethod].bind(ActualResponse);
        }
      }
      fetch.realFetch = primitives.fetch;
      fetch.defaultResponseInit = void 0;
      fetch.usingNativeFetch = !primitives.usingFallback;
      fetch.mockResponse = (bodyOrFunction, init) => fetch.mockImplementation(normalizeResponse(bodyOrFunction, init, true));
      fetch.mockReject = (errorOrFunction) => fetch.mockImplementation(
        isFn(errorOrFunction) ? errorOrFunction : () => Promise.reject(errorOrFunction)
      );
      fetch.mockAbort = () => fetch.mockImplementation(abortAsync);
      fetch.mockAbortOnce = () => fetch.mockImplementationOnce(abortAsync);
      const mockResponseOnce = (bodyOrFunction, init) => fetch.mockImplementationOnce(normalizeResponse(bodyOrFunction, init, false));
      fetch.mockResponseOnce = mockResponseOnce;
      fetch.once = mockResponseOnce;
      fetch.mockRejectOnce = (errorOrFunction) => fetch.mockImplementationOnce(
        isFn(errorOrFunction) ? errorOrFunction : () => Promise.reject(errorOrFunction)
      );
      fetch.mockResponses = (...responses) => {
        responses.forEach((response) => {
          if (Array.isArray(response)) {
            const [body, init] = response;
            fetch.mockImplementationOnce(normalizeResponse(body, init, false));
          } else {
            fetch.mockImplementationOnce(normalizeResponse(response, void 0, false));
          }
        });
        return fetch;
      };
      fetch.route = (urlOrPredicate, bodyOrFunction, init) => {
        routes.push({
          predicate: toPredicate(urlOrPredicate),
          bodyOrFunction: bodyOrFunction === void 0 ? "" : bodyOrFunction,
          init,
          once: false
        });
        return fetch;
      };
      fetch.routeOnce = (urlOrPredicate, bodyOrFunction, init) => {
        routes.push({
          predicate: toPredicate(urlOrPredicate),
          bodyOrFunction: bodyOrFunction === void 0 ? "" : bodyOrFunction,
          init,
          once: true
        });
        return fetch;
      };
      fetch.clearRoutes = () => {
        routes.length = 0;
        return fetch;
      };
      fetch.isMocking = (req, reqInit) => isMocking(req, reqInit)[0];
      const configureMocking = (once, matcher, bodyOrFunction, init) => {
        isMocking[once ? "mockImplementationOnce" : "mockImplementation"](matcher);
        if (bodyOrFunction) {
          const respond = once ? mockResponseOnce : fetch.mockResponse;
          respond(bodyOrFunction, init);
        }
        return fetch;
      };
      fetch.mockIf = fetch.doMockIf = (urlOrPredicate, body, init) => configureMocking(false, requestMatches(urlOrPredicate), body, init);
      fetch.dontMockIf = (urlOrPredicate, body, init) => configureMocking(false, requestNotMatches(urlOrPredicate), body, init);
      fetch.mockOnceIf = fetch.doMockOnceIf = (urlOrPredicate, body, init) => configureMocking(true, requestMatches(urlOrPredicate), body, init);
      fetch.dontMockOnceIf = (urlOrPredicate, body, init) => configureMocking(true, requestNotMatches(urlOrPredicate), body, init);
      fetch.doMock = (body, init) => configureMocking(false, staticMatches(true), body, init);
      fetch.mockOnce = fetch.doMockOnce = (body, init) => configureMocking(true, staticMatches(true), body, init);
      fetch.dontMock = () => configureMocking(false, staticMatches(false));
      fetch.dontMockOnce = () => configureMocking(true, staticMatches(false));
      fetch.resetMocks = () => {
        fetch.mockReset();
        isMocking.mockReset();
        routes.length = 0;
        fetch.mockImplementation(defaultImplementation);
        fetch.doMock();
      };
      let reArmInstalled = false;
      const inRunningTest = () => {
        try {
          return typeof globalThis.expect === "function" && typeof globalThis.expect.getState === "function" && Boolean(globalThis.expect.getState().currentTestName);
        } catch (error) {
          return false;
        }
      };
      const installReArmHook = () => {
        if (reArmInstalled || typeof globalThis.beforeEach !== "function" || inRunningTest()) {
          return;
        }
        try {
          globalThis.beforeEach(() => {
            if (typeof fetch.getMockImplementation() === "undefined") {
              fetch.mockImplementation(defaultImplementation);
            }
            if (typeof isMocking.getMockImplementation() === "undefined") {
              isMocking.mockImplementation(staticMatches(true));
            }
          });
          reArmInstalled = true;
        } catch (error) {
        }
      };
      fetch.enableMocks = fetch.enableFetchMocks = () => {
        globalThis.fetchMock = globalThis.fetch = fetch;
        if (primitives.usingFallback) {
          if (typeof globalThis.Response === "undefined") {
            globalThis.Response = primitives.Response;
          }
          if (typeof globalThis.Request === "undefined") {
            globalThis.Request = primitives.Request;
          }
          if (typeof globalThis.Headers === "undefined") {
            globalThis.Headers = primitives.Headers;
          }
        }
        if (typeof jestLike.setMock === "function") {
          try {
            jestLike.setMock("node-fetch", fetch);
          } catch (error) {
          }
        }
        installReArmHook();
        return fetch;
      };
      fetch.disableMocks = fetch.disableFetchMocks = () => {
        globalThis.fetch = fetch.realFetch;
        if (typeof jestLike.dontMock === "function") {
          try {
            jestLike.dontMock("node-fetch");
          } catch (error) {
          }
        }
        return fetch;
      };
      return fetch;
    }
    module2.exports = createFetchMock2;
  }
});

// fixtures/plugin-mocks/node_modules/jest-fetch-mock/src/index.js
var createFetchMock = require_createFetchMock();
var fetchMock = createFetchMock(jest);
Object.defineProperty(exports, "__esModule", { value: true });
module.exports = fetchMock.default = fetchMock;
module.exports.createFetchMock = createFetchMock;
