(() => {
const installed = globalThis.__ttPinnedMatcherInstalled ||= Object.create(null);
if (installed.extended) return;
(() => {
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

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/fail.js
  var require_fail = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/fail.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.fail = fail;
      function fail(_, message) {
        return {
          pass: false,
          message: () => message ? message : "fails by .fail() assertion"
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/pass.js
  var require_pass = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/pass.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.pass = pass;
      function pass(_, message) {
        return {
          pass: true,
          message: () => message ? message : "passes by .pass() assertion"
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeAfter.js
  var require_toBeAfter = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeAfter.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeAfter = toBeAfter;
      function toBeAfter(actual, after) {
        const { printReceived, matcherHint } = this.utils;
        const pass = actual instanceof Date && actual > after;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeAfter", "received", "") + `

Expected date to be after ${printReceived(after)} but received:
  ${printReceived(actual)}` : matcherHint(".toBeAfter", "received", "") + `

Expected date to be after ${printReceived(after)} but received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeAfterOrEqualTo.js
  var require_toBeAfterOrEqualTo = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeAfterOrEqualTo.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeAfterOrEqualTo = toBeAfterOrEqualTo;
      function toBeAfterOrEqualTo(actual, expected) {
        const { printReceived, matcherHint } = this.utils;
        const pass = actual instanceof Date && actual >= expected;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeAfterOrEqualTo", "received", "") + `

Expected date to be after or equal to ${printReceived(expected)} but received:
  ${printReceived(actual)}` : matcherHint(".toBeAfterOrEqualTo", "received", "") + `

Expected date to be after or equal to ${printReceived(expected)} but received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeArray.js
  var require_toBeArray = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeArray.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeArray = toBeArray;
      function toBeArray(expected) {
        const { matcherHint, printReceived } = this.utils;
        const pass = Array.isArray(expected);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeArray", "received", "") + `

Expected value to not be an array received:
  ${printReceived(expected)}` : matcherHint(".toBeArray", "received", "") + `

Expected value to be an array received:
  ${printReceived(expected)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/utils/index.js
  var require_utils = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/utils/index.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.containsEntry = exports.isJestMockOrSpy = exports.determinePropertyMessage = exports.contains = void 0;
      var contains = (equals, list, value) => {
        return list.findIndex((item) => equals(item, value)) > -1;
      };
      exports.contains = contains;
      var determinePropertyMessage = (actual, property, message = "Not Accessible") => {
        return actual && Object.hasOwnProperty.call(actual, property) ? actual[property] : message;
      };
      exports.determinePropertyMessage = determinePropertyMessage;
      var isJestMockOrSpy = (value) => {
        return !!(value && value._isMockFunction === true && typeof value.mock === "object");
      };
      exports.isJestMockOrSpy = isJestMockOrSpy;
      var containsEntry = (equals, obj, [key, value]) => obj.hasOwnProperty && Object.prototype.hasOwnProperty.call(obj, key) && equals(obj[key], value);
      exports.containsEntry = containsEntry;
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeArrayOfSize.js
  var require_toBeArrayOfSize = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeArrayOfSize.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeArrayOfSize = toBeArrayOfSize;
      var utils_1 = require_utils();
      function toBeArrayOfSize(actual, expected) {
        const { printExpected, printReceived, matcherHint } = this.utils;
        const pass = Array.isArray(actual) && actual.length === expected;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeArrayOfSize") + `

Expected value to not be an array of size:
  ${printExpected(expected)}
Received:
  value: ${printReceived(actual)}
  length: ${printReceived((0, utils_1.determinePropertyMessage)(actual, "length"))}` : matcherHint(".toBeArrayOfSize") + `

Expected value to be an array of size:
  ${printExpected(expected)}
Received:
  value: ${printReceived(actual)}
  length: ${printReceived((0, utils_1.determinePropertyMessage)(actual, "length"))}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBefore.js
  var require_toBeBefore = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBefore.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeBefore = toBeBefore;
      function toBeBefore(actual, expected) {
        const { matcherHint, printReceived } = this.utils;
        const pass = actual instanceof Date && actual < expected;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeBefore", "received", "") + `

Expected date to be before ${printReceived(expected)} but received:
  ${printReceived(actual)}` : matcherHint(".toBeBefore", "received", "") + `

Expected date to be before ${printReceived(expected)} but received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBeforeOrEqualTo.js
  var require_toBeBeforeOrEqualTo = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBeforeOrEqualTo.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeBeforeOrEqualTo = toBeBeforeOrEqualTo;
      function toBeBeforeOrEqualTo(actual, expected) {
        const { matcherHint, printReceived } = this.utils;
        const pass = actual instanceof Date && actual <= expected;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeBeforeOrEqualTo", "received", "") + `

Expected date to be before or equal to ${printReceived(expected)} but received:
  ${printReceived(actual)}` : matcherHint(".toBeBeforeOrEqualTo", "received", "") + `

Expected date to be before or equal to ${printReceived(expected)} but received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBetween.js
  var require_toBeBetween = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBetween.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeBetween = toBeBetween;
      function toBeBetween(actual, startDate, endDate) {
        const { matcherHint, printReceived } = this.utils;
        const pass = actual instanceof Date && actual >= startDate && actual <= endDate;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeBetween", "received", "") + `

Expected date to be between ${printReceived(startDate)} and ${printReceived(endDate)} but received:
  ${printReceived(actual)}` : matcherHint(".toBeBetween", "received", "") + `

Expected date to be between ${printReceived(startDate)} and ${printReceived(endDate)} but received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBigInt.js
  var require_toBeBigInt = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBigInt.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeBigInt = toBeBigInt;
      function toBeBigInt(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = typeof actual === "bigint";
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeBigInt", "received", "") + `

Expected value to not be an BigInt received:
  ${printReceived(actual)}` : matcherHint(".toBeBigInt", "received", "") + `

Expected value to be a BigInt received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBoolean.js
  var require_toBeBoolean = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeBoolean.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeBoolean = toBeBoolean;
      function toBeBoolean(actual) {
        const { matcherHint, printReceived } = this.utils;
        const pass = typeof actual === "boolean" || actual instanceof Boolean;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeBoolean", "received", "") + `

Expected value to not be of type boolean, received:
  ${printReceived(actual)}` : matcherHint(".toBeBoolean", "received", "") + `

Expected value to be of type boolean, received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeDate.js
  var require_toBeDate = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeDate.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeDate = toBeDate;
      function toBeDate(actual) {
        const { matcherHint, printReceived } = this.utils;
        const pass = actual instanceof Date && !isNaN(actual.getTime());
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeDate", "received", "") + `

Expected value to not be a date received:
  ${printReceived(actual)}` : matcherHint(".toBeDate", "received", "") + `

Expected value to be a date received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeDateString.js
  var require_toBeDateString = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeDateString.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeDateString = toBeDateString;
      function toBeDateString(actual) {
        const { matcherHint, printReceived } = this.utils;
        const pass = typeof actual === "string" && !isNaN(Date.parse(actual));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeDateString", "received", "") + `

Expected value to not be a date string received:
  ${printReceived(actual)}` : matcherHint(".toBeDateString", "received", "") + `

Expected value to be a date string received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeEmpty.js
  var require_toBeEmpty = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeEmpty.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeEmpty = toBeEmpty;
      function toBeEmpty(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = this.equals({}, actual, this.customTesters) || isEmptyIterable(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeEmpty", "received", "") + `

Expected value to not be empty received:
  ${printReceived(actual)}` : matcherHint(".toBeEmpty", "received", "") + `

Expected value to be empty received:
  ${printReceived(actual)}`
        };
      }
      var isEmptyIterable = (value) => {
        if (typeof value[Symbol.iterator] !== "function") {
          return false;
        }
        const firstIteration = value[Symbol.iterator]().next();
        return firstIteration.done;
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeEmptyObject.js
  var require_toBeEmptyObject = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeEmptyObject.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeEmptyObject = toBeEmptyObject;
      function toBeEmptyObject(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = typeof actual === "object" && actual !== null && !Array.isArray(actual) && Object.keys(actual).length === 0;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeEmptyObject", "received", "") + `

Expected value to not be an empty object, received:
  ${printReceived(actual)}` : matcherHint(".toBeEmptyObject", "received", "") + `

Expected value to be an empty object, received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeEven.js
  var require_toBeEven = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeEven.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeEven = toBeEven;
      function toBeEven(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = typeof actual === "number" && !isNaN(actual) && actual % 2 === 0 || typeof actual === "bigint" && actual % BigInt(2) === BigInt(0);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeEven", "received", "") + `

Expected value to not be an even number received:
 ${printReceived(actual)}` : matcherHint(".toBeEven", "received", "") + `

Expected value to be an even number received:
 ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeExtensible.js
  var require_toBeExtensible = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeExtensible.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeExtensible = toBeExtensible;
      function toBeExtensible(actual) {
        const { matcherHint, printExpected, printReceived } = this.utils;
        const pass = Object.isExtensible(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeExtensible", "received", "") + `

Expected value to not be extensible received:
  ${printExpected(actual)}
` : matcherHint(".toBeExtensible", "received", "") + `

Expected value to be extensible received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeFalse.js
  var require_toBeFalse = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeFalse.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeFalse = toBeFalse;
      function toBeFalse(actual) {
        const { printReceived, matcherHint, printExpected } = this.utils;
        const pass = actual === false;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeFalse", "received", "") + `

Expected value to not be false received:
  ${printReceived(actual)}` : matcherHint(".toBeFalse", "received", "") + `

Expected value to be false:
  ${printExpected(false)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeFinite.js
  var require_toBeFinite = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeFinite.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeFinite = toBeFinite;
      function toBeFinite(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = Number.isFinite(actual) || typeof actual === "bigint";
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeFinite", "received", "") + `

Expected value to not be finite received:
  ${printReceived(actual)}` : matcherHint(".toBeFinite", "received", "") + `

Expected value to be finite received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeFrozen.js
  var require_toBeFrozen = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeFrozen.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeFrozen = toBeFrozen;
      function toBeFrozen(actual) {
        const { matcherHint } = this.utils;
        const pass = Object.isFrozen(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeFrozen", "received", "") + "\n\nExpected object to not be frozen" : matcherHint(".toBeFrozen", "received", "") + "\n\nExpected object to be frozen"
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeFunction.js
  var require_toBeFunction = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeFunction.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeFunction = toBeFunction;
      function toBeFunction(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = typeof actual === "function";
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeFunction", "received", "") + `

Expected value to not be a function, received:
  ${printReceived(actual)}` : matcherHint(".toBeFunction", "received", "") + `

Expected to receive a function, received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeHexadecimal.js
  var require_toBeHexadecimal = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeHexadecimal.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeHexadecimal = toBeHexadecimal;
      function toBeHexadecimal(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = typeof actual === "string" && longRegex.test(actual) || typeof actual === "string" && shortRegex.test(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeHexadecimal", "received", "") + `

Expected value to not be a hexadecimal, received:
  ${printReceived(actual)}` : matcherHint(".toBeHexadecimal", "received", "") + `

Expected value to be a hexadecimal, received:
  ${printReceived(actual)}`
        };
      }
      var longRegex = RegExp(/^#\b[a-f0-9]{6}\b/gi);
      var shortRegex = RegExp(/^#\b[a-f0-9]{3}\b/gi);
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeInteger.js
  var require_toBeInteger = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeInteger.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeInteger = toBeInteger;
      function toBeInteger(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = isNumber(actual) && isInteger(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeInteger", "received", "") + `

Expected value to not be an integer received:
  ${printReceived(actual)}` : matcherHint(".toBeInteger", "received", "") + `

Expected value to be an integer received:
  ${printReceived(actual)}`
        };
      }
      var isNumber = (value) => !isNaN(parseInt(value));
      var isInteger = (value) => Number.isInteger(+value);
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeNaN.js
  var require_toBeNaN = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeNaN.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeNaN = toBeNaN;
      function toBeNaN(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = isNaN(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeNaN", "received", "") + `

Expected value to be a number received:
  ${printReceived(actual)}` : matcherHint(".toBeNaN", "received", "") + `

Expected value to not be a number received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeNegative.js
  var require_toBeNegative = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeNegative.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeNegative = toBeNegative;
      function toBeNegative(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = typeof actual === "number" && !isNaN(actual) && actual < 0 || typeof actual === "bigint" && actual < BigInt(0);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeNegative", "received", "") + `

Expected value to not be a negative number received:
  ${printReceived(actual)}` : matcherHint(".toBeNegative", "received", "") + `

Expected value to be a negative number received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeNil.js
  var require_toBeNil = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeNil.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeNil = toBeNil;
      function toBeNil(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = actual === void 0 || actual === null;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeNil", "received", "") + `

Expected value not to be null or undefined, received:
  ${printReceived(actual)}` : matcherHint(".toBeNil", "received", "") + `

Expected value to be null or undefined, received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeNumber.js
  var require_toBeNumber = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeNumber.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeNumber = toBeNumber;
      function toBeNumber(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = typeof actual === "number";
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeNumber", "received", "") + `

Expected value to not be a number received:
  ${printReceived(actual)}` : matcherHint(".toBeNumber", "received", "") + `

Expected value to be a number received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeObject.js
  var require_toBeObject = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeObject.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeObject = toBeObject;
      function toBeObject(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = typeof actual === "object" && actual !== null && !Array.isArray(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeObject", "received", "") + `

Expected value to not be an object, received:
  ${printReceived(actual)}` : matcherHint(".toBeObject", "received", "") + `

Expected value to be an object, received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeOdd.js
  var require_toBeOdd = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeOdd.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeOdd = toBeOdd;
      function toBeOdd(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = (isNumber(actual) || isBigInt(actual)) && isOdd(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeOdd", "received", "") + `

Expected value to not be odd received:
  ${printReceived(actual)}` : matcherHint(".toBeOdd", "received", "") + `

Expected value to be odd received:
  ${printReceived(actual)}`
        };
      }
      var isNumber = (expected) => typeof expected === "number" && Number.isFinite(expected);
      var isBigInt = (expected) => typeof expected === "bigint";
      var isOdd = (expected) => {
        if (isBigInt(expected))
          return expected % 2n === 1n || expected % 2n === -1n;
        return Math.abs(expected % 2) === 1;
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeOneOf.js
  var require_toBeOneOf = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeOneOf.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeOneOf = toBeOneOf;
      var utils_1 = require_utils();
      function toBeOneOf(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = (0, utils_1.contains)((a, b) => this.equals(a, b, this.customTesters), expected, actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeOneOf") + `

Expected value to not be in list:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toBeOneOf") + `

Expected value to be in list:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBePositive.js
  var require_toBePositive = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBePositive.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBePositive = toBePositive;
      function toBePositive(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = (isNumber(actual) || isBigInt(actual)) && isPositive(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBePositive", "received", "") + `

Expected value to not be positive received:
  ${printReceived(actual)}` : matcherHint(".toBePositive", "received", "") + `

Expected value to be positive received:
  ${printReceived(actual)}`
        };
      }
      var isNumber = (value) => typeof value === "number" && !isNaN(value) && isFinite(value);
      var isBigInt = (value) => typeof value === "bigint";
      var isPositive = (value) => {
        if (typeof value === "bigint")
          return value > 0n;
        return value > 0;
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeSealed.js
  var require_toBeSealed = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeSealed.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeSealed = toBeSealed;
      function toBeSealed(actual) {
        const { matcherHint } = this.utils;
        const pass = Object.isSealed(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeSealed", "received", "") + "\n\nExpected object to be not sealed" : matcherHint(".toBeSealed", "received", "") + "\n\nExpected object to not sealed"
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeString.js
  var require_toBeString = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeString.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeString = toBeString;
      function toBeString(expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = typeof expected === "string" || expected instanceof String;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeString", "received", "") + `

Expected value to not be of type string received:
  ${printReceived(expected)}` : matcherHint(".toBeString", "received", "") + `

Expected value to be of type string:
  ${printExpected("type of string")}
Received:
  ${printReceived(typeof expected)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeSymbol.js
  var require_toBeSymbol = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeSymbol.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeSymbol = toBeSymbol;
      function toBeSymbol(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = typeof actual === "symbol";
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeSymbol", "received", "") + `

Expected value to not be a symbol, received:
  ${printReceived(actual)}` : matcherHint(".toBeSymbol", "received", "") + `

Expected to receive a symbol, received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeTrue.js
  var require_toBeTrue = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeTrue.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeTrue = toBeTrue;
      function toBeTrue(actual) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = actual === true;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeTrue", "received", "") + `

Expected value to not be true received:
  ${printReceived(actual)}` : matcherHint(".toBeTrue", "received", "") + `

Expected value to be true:
  ${printExpected(true)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeValidDate.js
  var require_toBeValidDate = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeValidDate.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeValidDate = toBeValidDate;
      function toBeValidDate(actual) {
        const { printReceived, matcherHint } = this.utils;
        const pass = actual instanceof Date && !isNaN(actual.getTime());
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeValidDate", "received", "") + `

Expected value to not be a valid date received:
  ${printReceived(actual)}` : matcherHint(".toBeValidDate", "received", "") + `

Expected value to be a valid date received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeWithin.js
  var require_toBeWithin = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeWithin.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeWithin = toBeWithin;
      function toBeWithin(actual, start, end) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = (typeof actual === "number" || typeof actual === "bigint") && actual >= start && actual < end;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeWithin") + `

Expected number to not be within start (inclusive) and end (exclusive):
  start: ${printExpected(start)}  end: ${printExpected(end)}
Received:
  ${printReceived(actual)}` : matcherHint(".toBeWithin") + `

Expected number to be within start (inclusive) and end (exclusive):
  start: ${printExpected(start)}  end: ${printExpected(end)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toChange.js
  var require_toChange = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toChange.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toChange = toChange;
      function toChange(mutator, checker) {
        const { printReceived: print, matcherHint: hint } = this.utils;
        const before = checker();
        mutator();
        const received = checker();
        const passMessage = `
  ${hint(".not.toChange", "received", "")}

Expected value to not change, received:
  ${print(received)}
  `.trim();
        const failMessage = `
  ${hint(".toChange", "received", "")}

Expected value to change, received:
  ${print(received)}
  `.trim();
        const pass = received !== before;
        return { pass, message: () => pass ? passMessage : failMessage };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toChangeBy.js
  var require_toChangeBy = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toChangeBy.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toChangeBy = toChangeBy;
      function toChangeBy(mutator, checker, by = 1) {
        const { printReceived: print, matcherHint: hint } = this.utils;
        const before = checker();
        mutator();
        const after = checker();
        let received;
        if (typeof before === "bigint" && typeof after === "bigint") {
          received = after - before;
        } else {
          received = Number(after) - Number(before);
        }
        const passMessage = `
${hint(".not.toChangeBy", "received", "")}

Expected value to not change by ${by}, received:
  ${print(received)}
`.trim();
        const failMessage = `
${hint(".toChangeBy", "received", "")}

Expected value to change by ${by}, received:
  ${print(received)}
`.trim();
        const pass = received === by;
        return { pass, message: () => pass ? passMessage : failMessage };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toChangeTo.js
  var require_toChangeTo = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toChangeTo.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toChangeTo = toChangeTo;
      function toChangeTo(mutator, checker, to) {
        const { printReceived: print, matcherHint: hint } = this.utils;
        const before = checker();
        if (before === to) {
          const noChangeMessage = `${hint(".toChangeTo", "received", "")}

Cannot expect a value to change to its original state, received:  ${print(before)}`;
          return { pass: false, message: () => noChangeMessage };
        }
        mutator();
        const received = checker();
        const passMessage = `
${hint(".not.toChangeTo", "received", "")}

Expected value to not change to ${to}, received:
  ${print(received)}
`.trim();
        const failMessage = `
${hint(".toChangeto", "received", "")}

Expected value to change to ${to}, received:
  ${print(received)}
`.trim();
        const pass = received !== before && received === to;
        return { pass, message: () => pass ? passMessage : failMessage };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAllEntries.js
  var require_toContainAllEntries = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAllEntries.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainAllEntries = toContainAllEntries;
      var utils_1 = require_utils();
      function toContainAllEntries(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = typeof actual === "object" && actual !== null && !Array.isArray(actual) && expected.length == Object.keys(actual).length && expected.every((entry) => (
          // @ts-expect-error containsEntry takes an any type
          (0, utils_1.containsEntry)((a, b) => this.equals(a, b, this.customTesters), actual, entry)
        ));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainAllEntries") + `

Expected object to not only contain all of the given entries:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainAllEntries") + `

Expected object to only contain all of the given entries:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAllKeys.js
  var require_toContainAllKeys = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAllKeys.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainAllKeys = toContainAllKeys;
      var utils_1 = require_utils();
      function toContainAllKeys(actual, expected) {
        const { printExpected, printReceived, matcherHint } = this.utils;
        let pass = false;
        if (typeof actual === "object" && actual !== null && !Array.isArray(actual)) {
          const objectKeys = Object.keys(actual);
          pass = objectKeys.length === expected.length && // @ts-expect-error OK to have implicit any for this.equals
          expected.every((key) => (0, utils_1.contains)((a, b) => this.equals(a, b, this.customTesters), objectKeys, key));
        }
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainAllKeys") + `

Expected object to not contain all keys:
  ${printExpected(expected)}
Received:
  ${printReceived(Object.keys(actual))}` : matcherHint(".toContainAllKeys") + `

Expected object to contain all keys:
  ${printExpected(expected)}
Received:
  ${printReceived(Object.keys(actual))}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAllValues.js
  var require_toContainAllValues = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAllValues.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainAllValues = toContainAllValues;
      var utils_1 = require_utils();
      function toContainAllValues(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        let pass = false;
        if (typeof actual === "object" && actual !== null && !Array.isArray(actual)) {
          const values = Object.keys(actual).map((k) => actual[k]);
          pass = values.length === expected.length && // @ts-expect-error OK to have implicit any for this.equals
          values.every((objectValue) => (0, utils_1.contains)((a, b) => this.equals(a, b, this.customTesters), expected, objectValue));
        }
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainAllValues") + `

Expected object to not contain all values:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainAllValues") + `

Expected object to contain all values:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAnyEntries.js
  var require_toContainAnyEntries = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAnyEntries.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainAnyEntries = toContainAnyEntries;
      var utils_1 = require_utils();
      function toContainAnyEntries(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        let pass = false;
        if (typeof actual === "object" && actual !== null && !Array.isArray(actual)) {
          const entries = Object.keys(actual).map((k) => [
            k,
            actual[k]
          ]);
          pass = expected.some((entry) => (0, utils_1.contains)((a, b) => this.equals(a, b, this.customTesters), entries, entry));
        }
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainAnyEntries") + `

Expected object to not contain any of the provided entries:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainAnyEntries") + `

Expected object to contain any of the provided entries:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAnyKeys.js
  var require_toContainAnyKeys = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAnyKeys.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainAnyKeys = toContainAnyKeys;
      function toContainAnyKeys(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = expected.some((key) => Object.prototype.hasOwnProperty.call(actual, key));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainAnyKeys") + `

Expected object not to contain any of the following keys:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainAnyKeys") + `

Expected object to contain any of the following keys:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAnyValues.js
  var require_toContainAnyValues = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainAnyValues.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainAnyValues = toContainAnyValues;
      var utils_1 = require_utils();
      function toContainAnyValues(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        let pass = false;
        if (typeof actual === "object" && actual !== null && !Array.isArray(actual)) {
          const objectValues = Object.keys(actual).map((k) => actual[k]);
          pass = expected.some((value) => (0, utils_1.contains)((a, b) => this.equals(a, b, this.customTesters), objectValues, value));
        }
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainAnyValues") + `

Expected object to not contain any of the following values:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainAnyValues") + `

Expected object to contain any of the following values:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainEntries.js
  var require_toContainEntries = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainEntries.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainEntries = toContainEntries;
      var utils_1 = require_utils();
      function toContainEntries(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = expected.every((entry) => (0, utils_1.containsEntry)((a, b) => this.equals(a, b, this.customTesters), actual, entry));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainEntries") + `

Expected object to not contain all of the given entries:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainEntries") + `

Expected object to contain all of the given entries:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainEntry.js
  var require_toContainEntry = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainEntry.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainEntry = toContainEntry;
      var utils_1 = require_utils();
      function toContainEntry(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = (0, utils_1.containsEntry)((a, b) => this.equals(a, b, this.customTesters), actual, expected);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainEntry") + `

Expected object to not contain entry:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainEntry") + `

Expected object to contain entry:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainKey.js
  var require_toContainKey = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainKey.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainKey = toContainKey;
      function toContainKey(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = typeof actual === "object" && actual !== null && !Array.isArray(actual) && actual.hasOwnProperty && Object.prototype.hasOwnProperty.call(actual, expected);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainKey") + `

Expected object to not contain key:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainKey") + `

Expected object to contain key:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainKeys.js
  var require_toContainKeys = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainKeys.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainKeys = toContainKeys;
      function toContainKeys(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = expected.every((key) => actual && actual.hasOwnProperty && Object.prototype.hasOwnProperty.call(actual, key));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainKeys") + `

Expected object to not contain all keys:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainKeys") + `

Expected object to contain all keys:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainValue.js
  var require_toContainValue = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainValue.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainValue = toContainValue;
      var utils_1 = require_utils();
      function toContainValue(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        let pass = false;
        if (typeof actual === "object" && actual !== null && !Array.isArray(actual)) {
          const values = Object.keys(actual).map((k) => actual[k]);
          pass = (0, utils_1.contains)((a, b) => this.equals(a, b, this.customTesters), values, expected);
        }
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainValue") + `

Expected object to not contain value:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainValue") + `

Expected object to contain value:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainValues.js
  var require_toContainValues = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toContainValues.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainValues = toContainValues;
      var utils_1 = require_utils();
      function toContainValues(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        let pass = false;
        if (typeof actual === "object" && actual !== null && !Array.isArray(actual)) {
          const values = Object.keys(actual).map((k) => actual[k]);
          pass = expected.every((value) => (0, utils_1.contains)((a, b) => this.equals(a, b, this.customTesters), values, value));
        }
        return {
          pass,
          message: () => pass ? matcherHint(".not.toContainValues") + `

Expected object to not contain all values:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toContainValues") + `

Expected object to contain all values:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toEndWith.js
  var require_toEndWith = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toEndWith.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toEndWith = toEndWith;
      function toEndWith(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = typeof actual === "string" && actual.endsWith(expected);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toEndWith") + `

Expected string to not end with:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toEndWith") + `

Expected string to end with:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toEqualCaseInsensitive.js
  var require_toEqualCaseInsensitive = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toEqualCaseInsensitive.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toEqualCaseInsensitive = toEqualCaseInsensitive;
      function toEqualCaseInsensitive(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = String(actual).toLowerCase() === String(expected).toLowerCase();
        return {
          pass,
          message: () => pass ? matcherHint(".not.toEqualCaseInsensitive") + `

Expected values to not be equal while ignoring case (using ===):
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toEqualCaseInsensitive") + `

Expected values to be equal while ignoring case (using ===):
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toHaveBeenCalledAfter.js
  var require_toHaveBeenCalledAfter = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toHaveBeenCalledAfter.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toHaveBeenCalledAfter = toHaveBeenCalledAfter;
      var utils_1 = require_utils();
      function toHaveBeenCalledAfter(actual, expected, failIfNoFirstInvocation = true) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        if (!(0, utils_1.isJestMockOrSpy)(actual)) {
          return { pass: false, message: mockCheckFailMessage(this.utils, actual, true) };
        }
        if (!(0, utils_1.isJestMockOrSpy)(expected)) {
          return { pass: false, message: mockCheckFailMessage(this.utils, expected, false) };
        }
        let pass = false;
        let firstInvocationCallOrder = null;
        let secondInvocationCallOrder = null;
        firstInvocationCallOrder = actual.mock.invocationCallOrder;
        secondInvocationCallOrder = expected.mock.invocationCallOrder;
        pass = predicate(firstInvocationCallOrder, secondInvocationCallOrder, failIfNoFirstInvocation);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toHaveBeenCalledAfter") + `

Expected first mock to not have been called after, invocationCallOrder:
  ${printExpected(firstInvocationCallOrder)}
Received second mock with invocationCallOrder:
  ${printReceived(secondInvocationCallOrder)}` : matcherHint(".toHaveBeenCalledAfter") + `

Expected first mock to have been called after, invocationCallOrder:
  ${printExpected(firstInvocationCallOrder)}
Received second mock with invocationCallOrder:
  ${printReceived(secondInvocationCallOrder)}`
        };
      }
      var smallest = (ns) => ns.reduce((acc, n) => acc < n ? acc : n);
      var predicate = (firstInvocationCallOrder, secondInvocationCallOrder, failIfNoFirstInvocation) => {
        if (firstInvocationCallOrder.length === 0)
          return !failIfNoFirstInvocation;
        if (secondInvocationCallOrder.length === 0)
          return false;
        const firstSmallest = smallest(firstInvocationCallOrder);
        const secondSmallest = smallest(secondInvocationCallOrder);
        return firstSmallest > secondSmallest;
      };
      var mockCheckFailMessage = (utils, value, isReceivedValue) => () => {
        const valueKind = isReceivedValue ? "Received" : "Expected";
        const valueKindPrintFunc = isReceivedValue ? utils.printReceived : utils.printExpected;
        return utils.matcherHint(".toHaveBeenCalledAfter") + `

Matcher error: ${valueKindPrintFunc(valueKind.toLowerCase())} must be a mock or spy function

` + utils.printWithType(valueKind, value, valueKindPrintFunc);
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toHaveBeenCalledBefore.js
  var require_toHaveBeenCalledBefore = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toHaveBeenCalledBefore.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toHaveBeenCalledBefore = toHaveBeenCalledBefore;
      var utils_1 = require_utils();
      function toHaveBeenCalledBefore(actual, expected, failIfNoSecondInvocation = true) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        if (!(0, utils_1.isJestMockOrSpy)(actual)) {
          return { pass: false, message: mockCheckFailMessage(this.utils, actual, true) };
        }
        if (!(0, utils_1.isJestMockOrSpy)(expected)) {
          return { pass: false, message: mockCheckFailMessage(this.utils, expected, false) };
        }
        let pass = false;
        let firstInvocationCallOrder = null;
        let secondInvocationCallOrder = null;
        firstInvocationCallOrder = actual.mock.invocationCallOrder;
        secondInvocationCallOrder = expected.mock.invocationCallOrder;
        pass = predicate(firstInvocationCallOrder, secondInvocationCallOrder, failIfNoSecondInvocation);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toHaveBeenCalledBefore") + `

Expected first mock to not have been called before, invocationCallOrder:
  ${printExpected(firstInvocationCallOrder)}
Received second mock with invocationCallOrder:
  ${printReceived(secondInvocationCallOrder)}` : matcherHint(".toHaveBeenCalledBefore") + `

Expected first mock to have been called before, invocationCallOrder:
  ${printExpected(firstInvocationCallOrder)}
Received second mock with invocationCallOrder:
  ${printReceived(secondInvocationCallOrder)}`
        };
      }
      var mockCheckFailMessage = (utils, value, isReceivedValue) => () => {
        const valueKind = isReceivedValue ? "Received" : "Expected";
        const valueKindPrintFunc = isReceivedValue ? utils.printReceived : utils.printExpected;
        return utils.matcherHint(".toHaveBeenCalledBefore") + `

Matcher error: ${valueKindPrintFunc(valueKind.toLowerCase())} must be a mock or spy function

` + utils.printWithType(valueKind, value, valueKindPrintFunc);
      };
      var smallest = (ns) => ns.reduce((acc, n) => acc < n ? acc : n);
      var predicate = (firstInvocationCallOrder, secondInvocationCallOrder, failIfNoSecondInvocation) => {
        if (firstInvocationCallOrder.length === 0)
          return false;
        if (secondInvocationCallOrder.length === 0)
          return !failIfNoSecondInvocation;
        const firstSmallest = smallest(firstInvocationCallOrder);
        const secondSmallest = smallest(secondInvocationCallOrder);
        return firstSmallest < secondSmallest;
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toHaveBeenCalledOnce.js
  var require_toHaveBeenCalledOnce = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toHaveBeenCalledOnce.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toHaveBeenCalledOnce = toHaveBeenCalledOnce;
      var utils_1 = require_utils();
      function toHaveBeenCalledOnce(actual) {
        const { printReceived, printWithType, matcherHint } = this.utils;
        if (!(0, utils_1.isJestMockOrSpy)(actual)) {
          return {
            pass: false,
            message: () => matcherHint(".toHaveBeenCalledOnce") + `

Matcher error: ${printReceived("received")} must be a mock or spy function

` + printWithType("Received", actual, printReceived)
          };
        }
        const pass = actual.mock.calls.length === 1;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toHaveBeenCalledOnce") + "\n\nExpected mock function to have been called any amount of times but one, but it was called exactly once." : matcherHint(".toHaveBeenCalledOnce") + `

Expected mock function to have been called exactly once, but it was called:
  ${printReceived(actual.mock.calls.length)} times`,
          actual
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toHaveBeenCalledExactlyOnceWith.js
  var require_toHaveBeenCalledExactlyOnceWith = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toHaveBeenCalledExactlyOnceWith.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toHaveBeenCalledExactlyOnceWith = toHaveBeenCalledExactlyOnceWith;
      var utils_1 = require_utils();
      function toHaveBeenCalledExactlyOnceWith(received, ...expected) {
        const { printReceived, printExpected, printWithType, matcherHint } = this.utils;
        if (!(0, utils_1.isJestMockOrSpy)(received)) {
          return {
            pass: false,
            message: () => matcherHint(".toHaveBeenCalledExactlyOnceWith", "received", "") + `

Matcher error: ${printReceived("received")} must be a mock or spy function

` + printWithType("Received", received, printReceived)
          };
        }
        const actual = received.mock.calls[0];
        const invokedOnce = received.mock.calls.length === 1;
        const pass = invokedOnce && this.equals(expected, actual, this.customTesters);
        return {
          pass,
          message: () => {
            return pass ? matcherHint(".not.toHaveBeenCalledExactlyOnceWith", "received", "") + `

Expected mock to be invoked some number of times other than once or once with arguments other than ${printExpected(expected)}, but was invoked ${printReceived(received.mock.calls.length)} times with ${printReceived(...actual)}` : matcherHint(".toHaveBeenCalledExactlyOnceWith") + "\n\n" + (invokedOnce ? `Expected mock function to have been called exactly once with ${printExpected(expected)}, but it was called with ${printReceived(...actual)}` : `Expected mock function to have been called exactly once, but it was called ${printReceived(received.mock.calls.length)} times`);
          },
          actual: received
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toInclude.js
  var require_toInclude = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toInclude.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toInclude = toInclude;
      function toInclude(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = typeof actual === "string" && actual.includes(expected);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toInclude") + `

Expected string to not include:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toInclude") + `

Expected string to include:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeAllMembers.js
  var require_toIncludeAllMembers = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeAllMembers.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toIncludeAllMembers = toIncludeAllMembers;
      var utils_1 = require_utils();
      function toIncludeAllMembers(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = Array.isArray(actual) && Array.isArray(expected) && // @ts-expect-error OK to have implicit any for this.equals
        expected.every((val) => (0, utils_1.contains)((a, b) => this.equals(a, b, this.customTesters), actual, val));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toIncludeAllMembers") + `

Expected list to not have all of the following members:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toIncludeAllMembers") + `

Expected list to have all of the following members:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeAllPartialMembers.js
  var require_toIncludeAllPartialMembers = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeAllPartialMembers.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toIncludeAllPartialMembers = toIncludeAllPartialMembers;
      var utils_1 = require_utils();
      function toIncludeAllPartialMembers(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = Array.isArray(actual) && Array.isArray(expected) && expected.every((partial) => actual.some((value) => Object.entries(partial).every((entry) => (
          // @ts-expect-error OK to have implicit any for this.equals
          (0, utils_1.containsEntry)((a, b) => this.equals(a, b, this.customTesters), value, entry)
        ))));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toIncludeAllPartialMembers") + `

Expected list to not have all of the following partial members:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toIncludeAllPartialMembers") + `

Expected list to have all of the following partial members:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeSamePartialMembers.js
  var require_toIncludeSamePartialMembers = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeSamePartialMembers.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toIncludeSamePartialMembers = toIncludeSamePartialMembers;
      var utils_1 = require_utils();
      function toIncludeSamePartialMembers(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = predicate((a, b) => this.equals(a, b, this.customTesters), actual, expected);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toIncludeSamePartialMembers") + `

Expected list to not exactly match the partial members of:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toIncludeSamePartialMembers") + `

Expected list to have the following partial members and no more:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
      var predicate = (equals, actual, expected) => {
        if (!Array.isArray(actual) || !Array.isArray(expected) || actual.length !== expected.length) {
          return false;
        }
        const remaining = expected.reduce((remaining2, expectedPartial) => {
          if (remaining2 === null) {
            return remaining2;
          }
          const index = remaining2.findIndex((actualValue) => Object.entries(expectedPartial).every((entry) => (0, utils_1.containsEntry)(equals, actualValue, entry)));
          if (index === -1) {
            return null;
          }
          return remaining2.slice(0, index).concat(remaining2.slice(index + 1));
        }, actual);
        return !!remaining && remaining.length === 0;
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeAnyMembers.js
  var require_toIncludeAnyMembers = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeAnyMembers.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toIncludeAnyMembers = toIncludeAnyMembers;
      var utils_1 = require_utils();
      function toIncludeAnyMembers(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = Array.isArray(actual) && Array.isArray(expected) && // @ts-expect-error OK to have implicit any for this.equals
        expected.some((member) => (0, utils_1.contains)((a, b) => this.equals(a, b, this.customTesters), actual, member));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toIncludeAnyMembers") + `

Expected list to not include any of the following members:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toIncludeAnyMembers") + `

Expected list to include any of the following members:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeMultiple.js
  var require_toIncludeMultiple = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeMultiple.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toIncludeMultiple = toIncludeMultiple;
      function toIncludeMultiple(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = typeof actual === "string" && expected.every((value) => actual.includes(value));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toIncludeMultiple") + `

Expected string to not contain all substrings: 
  ${printExpected(expected)}
Received: 
  ${printReceived(actual)}` : matcherHint(".toIncludeMultiple") + `

Expected string to contain all substrings: 
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeRepeated.js
  var require_toIncludeRepeated = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeRepeated.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toIncludeRepeated = toIncludeRepeated;
      function toIncludeRepeated(actual, expected, occurrences) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = typeof actual === "string" && (actual.match(new RegExp(expected, "g")) || []).length === occurrences;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toIncludeRepeated") + `

Expected string to not include repeated ${occurrences} times:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toIncludeRepeated") + `

Expected string to include repeated ${occurrences} times:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeSameMembers.js
  var require_toIncludeSameMembers = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toIncludeSameMembers.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toIncludeSameMembers = toIncludeSameMembers;
      function toIncludeSameMembers(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = Array.isArray(actual) && Array.isArray(expected) && // @ts-expect-error OK to have implicit any for this.equals
        predicate((a, b) => this.equals(a, b, this.customTesters), actual, expected);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toIncludeSameMembers") + `

Expected list to not exactly match the members of:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toIncludeSameMembers") + `

Expected list to have the following members and no more:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
      var predicate = (equals, actual, expected) => {
        if (!Array.isArray(actual) || !Array.isArray(expected) || actual.length !== expected.length) {
          return false;
        }
        const remaining = expected.reduce((remaining2, secondValue) => {
          if (remaining2 === null)
            return remaining2;
          const index = remaining2.findIndex((firstValue) => equals(secondValue, firstValue));
          if (index === -1) {
            return null;
          }
          return remaining2.slice(0, index).concat(remaining2.slice(index + 1));
        }, actual);
        return !!remaining && remaining.length === 0;
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toReject.js
  var require_toReject = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toReject.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toReject = toReject;
      async function toReject(actual) {
        const { matcherHint } = this.utils;
        const pass = await actual.then(() => false, () => true);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toReject", "received", "") + "\n\nExpected promise to resolve, however it rejected.\n" : matcherHint(".toReject", "received", "") + "\n\nExpected promise to reject, however it resolved.\n"
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toResolve.js
  var require_toResolve = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toResolve.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toResolve = toResolve;
      async function toResolve(actual) {
        const { matcherHint } = this.utils;
        const pass = await actual.then(() => true, () => false);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toResolve", "received", "") + "\n\nExpected promise to reject, however it resolved.\n" : matcherHint(".toResolve", "received", "") + "\n\nExpected promise to resolve, however it rejected.\n"
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toSatisfy.js
  var require_toSatisfy = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toSatisfy.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toSatisfy = toSatisfy;
      function toSatisfy(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = expected(actual);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toSatisfy", "received", "") + `

Expected value to not satisfy:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toSatisfy", "received", "") + `

Expected value to satisfy:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toSatisfyAll.js
  var require_toSatisfyAll = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toSatisfyAll.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toSatisfyAll = toSatisfyAll;
      function toSatisfyAll(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = actual.every(expected);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toSatisfyAll") + `

Expected array to not satisfy predicate for all values:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toSatisfyAll") + `

Expected array to satisfy predicate for all values:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toSatisfyAny.js
  var require_toSatisfyAny = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toSatisfyAny.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toSatisfyAny = toSatisfyAny;
      function toSatisfyAny(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        let pass = false;
        if (Array.isArray(actual)) {
          pass = actual.some(expected);
        }
        return {
          pass,
          message: () => pass ? matcherHint(".not.toSatisfyAny") + `

Expected array to not satisfy predicate for any value:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toSatisfyAny") + `

Expected array to satisfy predicate for any values:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toStartWith.js
  var require_toStartWith = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toStartWith.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toStartWith = toStartWith;
      function toStartWith(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = typeof actual === "string" && actual.startsWith(expected);
        return {
          pass,
          message: () => pass ? matcherHint(".not.toStartWith") + `

Expected string to not start with:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toStartWith") + `

Expected string to start with:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toThrowWithMessage.js
  var require_toThrowWithMessage = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toThrowWithMessage.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toThrowWithMessage = toThrowWithMessage;
      var predicate = (error, type, message) => {
        if (message instanceof RegExp) {
          return error && error instanceof type && message.test(error.message);
        }
        return error && error instanceof type && error.message === message;
      };
      var positiveHint = (utils) => utils.matcherHint(".toThrowWithMessage", "function", "type", { secondArgument: "message" });
      var negativeHint = (utils) => utils.matcherHint(".not.toThrowWithMessage", "function", "type", { secondArgument: "message" });
      var passMessage = (utils, received, expected) => negativeHint(utils) + `

Expected not to throw:
  ${utils.printExpected(expected)}
Thrown:
  ${utils.printReceived(received)}
`;
      var failMessage = (utils, received, expected) => positiveHint(utils) + `

Expected to throw:
  ${utils.printExpected(expected)}
Thrown:
  ${utils.printReceived(received)}
`;
      var getExpectedError = (type, message) => {
        const messageStr = message.toString();
        let expectedError;
        try {
          expectedError = new type(messageStr);
        } catch {
          const name = type.name;
          expectedError = new Error();
          expectedError.name = name;
          expectedError.message = messageStr;
        }
        return expectedError;
      };
      function toThrowWithMessage(callbackOrPromiseReturn, type, message) {
        const utils = this.utils;
        const isFromReject = this && this.promise === "rejects";
        if ((!callbackOrPromiseReturn || typeof callbackOrPromiseReturn !== "function") && !isFromReject) {
          return {
            pass: false,
            message: () => positiveHint(utils) + `

Received value must be a function but instead "${callbackOrPromiseReturn}" was found`
          };
        }
        if (!type || typeof type !== "function") {
          return {
            pass: false,
            message: () => positiveHint(utils) + `

Expected type to be a function but instead "${type}" was found`
          };
        }
        if (!message) {
          return {
            pass: false,
            message: () => positiveHint(utils) + "\n\n Message argument is required. "
          };
        }
        if (typeof message !== "string" && !(message instanceof RegExp)) {
          return {
            pass: false,
            message: () => positiveHint(utils) + `

Unexpected argument for message
Expected: "string" or "regexp
Got: "${message}"`
          };
        }
        let error;
        if (isFromReject) {
          error = callbackOrPromiseReturn;
        } else {
          try {
            callbackOrPromiseReturn();
          } catch (e) {
            error = e;
          }
        }
        if (!error) {
          return {
            pass: false,
            message: () => "Expected the function to throw an error.\nBut it didn't throw anything."
          };
        }
        const pass = predicate(error, type, message);
        if (pass) {
          return { pass: true, message: () => passMessage(utils, error, getExpectedError(type, message)) };
        }
        return { pass: false, message: () => failMessage(utils, error, getExpectedError(type, message)) };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/@jest/diff-sequences/build/index.js
  var require_build = __commonJS({
    "tests/data/plugin_matchers/node_modules/@jest/diff-sequences/build/index.js"(exports, module) {
      /*!
       * /**
       *  * Copyright (c) Meta Platforms, Inc. and affiliates.
       *  *
       *  * This source code is licensed under the MIT license found in the
       *  * LICENSE file in the root directory of this source tree.
       *  * /
       */
      (() => {
        "use strict";
        let __webpack_exports__ = {};
        (() => {
          let exports2 = __webpack_exports__;
          Object.defineProperty(exports2, "__esModule", {
            value: true
          });
          exports2["default"] = diffSequence;
          const pkg = "@jest/diff-sequences";
          const NOT_YET_SET = 0;
          const countCommonItemsF = (aIndex, aEnd, bIndex, bEnd, isCommon) => {
            let nCommon = 0;
            while (aIndex < aEnd && bIndex < bEnd && isCommon(aIndex, bIndex)) {
              aIndex += 1;
              bIndex += 1;
              nCommon += 1;
            }
            return nCommon;
          };
          const countCommonItemsR = (aStart, aIndex, bStart, bIndex, isCommon) => {
            let nCommon = 0;
            while (aStart <= aIndex && bStart <= bIndex && isCommon(aIndex, bIndex)) {
              aIndex -= 1;
              bIndex -= 1;
              nCommon += 1;
            }
            return nCommon;
          };
          const extendPathsF = (d, aEnd, bEnd, bF, isCommon, aIndexesF, iMaxF) => {
            let iF = 0;
            let kF = -d;
            let aFirst = aIndexesF[iF];
            let aIndexPrev1 = aFirst;
            aIndexesF[iF] += countCommonItemsF(aFirst + 1, aEnd, bF + aFirst - kF + 1, bEnd, isCommon);
            const nF = Math.min(d, iMaxF);
            for (iF += 1, kF += 2; iF <= nF; iF += 1, kF += 2) {
              if (iF !== d && aIndexPrev1 < aIndexesF[iF]) {
                aFirst = aIndexesF[iF];
              } else {
                aFirst = aIndexPrev1 + 1;
                if (aEnd <= aFirst) {
                  return iF - 1;
                }
              }
              aIndexPrev1 = aIndexesF[iF];
              aIndexesF[iF] = aFirst + countCommonItemsF(aFirst + 1, aEnd, bF + aFirst - kF + 1, bEnd, isCommon);
            }
            return iMaxF;
          };
          const extendPathsR = (d, aStart, bStart, bR, isCommon, aIndexesR, iMaxR) => {
            let iR = 0;
            let kR = d;
            let aFirst = aIndexesR[iR];
            let aIndexPrev1 = aFirst;
            aIndexesR[iR] -= countCommonItemsR(aStart, aFirst - 1, bStart, bR + aFirst - kR - 1, isCommon);
            const nR = Math.min(d, iMaxR);
            for (iR += 1, kR -= 2; iR <= nR; iR += 1, kR -= 2) {
              if (iR !== d && aIndexesR[iR] < aIndexPrev1) {
                aFirst = aIndexesR[iR];
              } else {
                aFirst = aIndexPrev1 - 1;
                if (aFirst < aStart) {
                  return iR - 1;
                }
              }
              aIndexPrev1 = aIndexesR[iR];
              aIndexesR[iR] = aFirst - countCommonItemsR(aStart, aFirst - 1, bStart, bR + aFirst - kR - 1, isCommon);
            }
            return iMaxR;
          };
          const extendOverlappablePathsF = (d, aStart, aEnd, bStart, bEnd, isCommon, aIndexesF, iMaxF, aIndexesR, iMaxR, division) => {
            const bF = bStart - aStart;
            const aLength = aEnd - aStart;
            const bLength = bEnd - bStart;
            const baDeltaLength = bLength - aLength;
            const kMinOverlapF = -baDeltaLength - (d - 1);
            const kMaxOverlapF = -baDeltaLength + (d - 1);
            let aIndexPrev1 = NOT_YET_SET;
            const nF = Math.min(d, iMaxF);
            for (let iF = 0, kF = -d; iF <= nF; iF += 1, kF += 2) {
              const insert = iF === 0 || iF !== d && aIndexPrev1 < aIndexesF[iF];
              const aLastPrev = insert ? aIndexesF[iF] : aIndexPrev1;
              const aFirst = insert ? aLastPrev : aLastPrev + 1;
              const bFirst = bF + aFirst - kF;
              const nCommonF = countCommonItemsF(aFirst + 1, aEnd, bFirst + 1, bEnd, isCommon);
              const aLast = aFirst + nCommonF;
              aIndexPrev1 = aIndexesF[iF];
              aIndexesF[iF] = aLast;
              if (kMinOverlapF <= kF && kF <= kMaxOverlapF) {
                const iR = (d - 1 - (kF + baDeltaLength)) / 2;
                if (iR <= iMaxR && aIndexesR[iR] - 1 <= aLast) {
                  const bLastPrev = bF + aLastPrev - (insert ? kF + 1 : kF - 1);
                  const nCommonR = countCommonItemsR(aStart, aLastPrev, bStart, bLastPrev, isCommon);
                  const aIndexPrevFirst = aLastPrev - nCommonR;
                  const bIndexPrevFirst = bLastPrev - nCommonR;
                  const aEndPreceding = aIndexPrevFirst + 1;
                  const bEndPreceding = bIndexPrevFirst + 1;
                  division.nChangePreceding = d - 1;
                  if (d - 1 === aEndPreceding + bEndPreceding - aStart - bStart) {
                    division.aEndPreceding = aStart;
                    division.bEndPreceding = bStart;
                  } else {
                    division.aEndPreceding = aEndPreceding;
                    division.bEndPreceding = bEndPreceding;
                  }
                  division.nCommonPreceding = nCommonR;
                  if (nCommonR !== 0) {
                    division.aCommonPreceding = aEndPreceding;
                    division.bCommonPreceding = bEndPreceding;
                  }
                  division.nCommonFollowing = nCommonF;
                  if (nCommonF !== 0) {
                    division.aCommonFollowing = aFirst + 1;
                    division.bCommonFollowing = bFirst + 1;
                  }
                  const aStartFollowing = aLast + 1;
                  const bStartFollowing = bFirst + nCommonF + 1;
                  division.nChangeFollowing = d - 1;
                  if (d - 1 === aEnd + bEnd - aStartFollowing - bStartFollowing) {
                    division.aStartFollowing = aEnd;
                    division.bStartFollowing = bEnd;
                  } else {
                    division.aStartFollowing = aStartFollowing;
                    division.bStartFollowing = bStartFollowing;
                  }
                  return true;
                }
              }
            }
            return false;
          };
          const extendOverlappablePathsR = (d, aStart, aEnd, bStart, bEnd, isCommon, aIndexesF, iMaxF, aIndexesR, iMaxR, division) => {
            const bR = bEnd - aEnd;
            const aLength = aEnd - aStart;
            const bLength = bEnd - bStart;
            const baDeltaLength = bLength - aLength;
            const kMinOverlapR = baDeltaLength - d;
            const kMaxOverlapR = baDeltaLength + d;
            let aIndexPrev1 = NOT_YET_SET;
            const nR = Math.min(d, iMaxR);
            for (let iR = 0, kR = d; iR <= nR; iR += 1, kR -= 2) {
              const insert = iR === 0 || iR !== d && aIndexesR[iR] < aIndexPrev1;
              const aLastPrev = insert ? aIndexesR[iR] : aIndexPrev1;
              const aFirst = insert ? aLastPrev : aLastPrev - 1;
              const bFirst = bR + aFirst - kR;
              const nCommonR = countCommonItemsR(aStart, aFirst - 1, bStart, bFirst - 1, isCommon);
              const aLast = aFirst - nCommonR;
              aIndexPrev1 = aIndexesR[iR];
              aIndexesR[iR] = aLast;
              if (kMinOverlapR <= kR && kR <= kMaxOverlapR) {
                const iF = (d + (kR - baDeltaLength)) / 2;
                if (iF <= iMaxF && aLast - 1 <= aIndexesF[iF]) {
                  const bLast = bFirst - nCommonR;
                  division.nChangePreceding = d;
                  if (d === aLast + bLast - aStart - bStart) {
                    division.aEndPreceding = aStart;
                    division.bEndPreceding = bStart;
                  } else {
                    division.aEndPreceding = aLast;
                    division.bEndPreceding = bLast;
                  }
                  division.nCommonPreceding = nCommonR;
                  if (nCommonR !== 0) {
                    division.aCommonPreceding = aLast;
                    division.bCommonPreceding = bLast;
                  }
                  division.nChangeFollowing = d - 1;
                  if (d === 1) {
                    division.nCommonFollowing = 0;
                    division.aStartFollowing = aEnd;
                    division.bStartFollowing = bEnd;
                  } else {
                    const bLastPrev = bR + aLastPrev - (insert ? kR - 1 : kR + 1);
                    const nCommonF = countCommonItemsF(aLastPrev, aEnd, bLastPrev, bEnd, isCommon);
                    division.nCommonFollowing = nCommonF;
                    if (nCommonF !== 0) {
                      division.aCommonFollowing = aLastPrev;
                      division.bCommonFollowing = bLastPrev;
                    }
                    const aStartFollowing = aLastPrev + nCommonF;
                    const bStartFollowing = bLastPrev + nCommonF;
                    if (d - 1 === aEnd + bEnd - aStartFollowing - bStartFollowing) {
                      division.aStartFollowing = aEnd;
                      division.bStartFollowing = bEnd;
                    } else {
                      division.aStartFollowing = aStartFollowing;
                      division.bStartFollowing = bStartFollowing;
                    }
                  }
                  return true;
                }
              }
            }
            return false;
          };
          const divide = (nChange, aStart, aEnd, bStart, bEnd, isCommon, aIndexesF, aIndexesR, division) => {
            const bF = bStart - aStart;
            const bR = bEnd - aEnd;
            const aLength = aEnd - aStart;
            const bLength = bEnd - bStart;
            const baDeltaLength = bLength - aLength;
            let iMaxF = aLength;
            let iMaxR = aLength;
            aIndexesF[0] = aStart - 1;
            aIndexesR[0] = aEnd;
            if (baDeltaLength % 2 === 0) {
              const dMin = (nChange || baDeltaLength) / 2;
              const dMax = (aLength + bLength) / 2;
              for (let d = 1; d <= dMax; d += 1) {
                iMaxF = extendPathsF(d, aEnd, bEnd, bF, isCommon, aIndexesF, iMaxF);
                if (d < dMin) {
                  iMaxR = extendPathsR(d, aStart, bStart, bR, isCommon, aIndexesR, iMaxR);
                } else if (
                  // If a reverse path overlaps a forward path in the same diagonal,
                  // return a division of the index intervals at the middle change.
                  extendOverlappablePathsR(d, aStart, aEnd, bStart, bEnd, isCommon, aIndexesF, iMaxF, aIndexesR, iMaxR, division)
                ) {
                  return;
                }
              }
            } else {
              const dMin = ((nChange || baDeltaLength) + 1) / 2;
              const dMax = (aLength + bLength + 1) / 2;
              let d = 1;
              iMaxF = extendPathsF(d, aEnd, bEnd, bF, isCommon, aIndexesF, iMaxF);
              for (d += 1; d <= dMax; d += 1) {
                iMaxR = extendPathsR(d - 1, aStart, bStart, bR, isCommon, aIndexesR, iMaxR);
                if (d < dMin) {
                  iMaxF = extendPathsF(d, aEnd, bEnd, bF, isCommon, aIndexesF, iMaxF);
                } else if (
                  // If a forward path overlaps a reverse path in the same diagonal,
                  // return a division of the index intervals at the middle change.
                  extendOverlappablePathsF(d, aStart, aEnd, bStart, bEnd, isCommon, aIndexesF, iMaxF, aIndexesR, iMaxR, division)
                ) {
                  return;
                }
              }
            }
            throw new Error(`${pkg}: no overlap aStart=${aStart} aEnd=${aEnd} bStart=${bStart} bEnd=${bEnd}`);
          };
          const findSubsequences = (nChange, aStart, aEnd, bStart, bEnd, transposed, callbacks, aIndexesF, aIndexesR, division) => {
            if (bEnd - bStart < aEnd - aStart) {
              transposed = !transposed;
              if (transposed && callbacks.length === 1) {
                const {
                  foundSubsequence: foundSubsequence2,
                  isCommon: isCommon2
                } = callbacks[0];
                callbacks[1] = {
                  foundSubsequence: (nCommon, bCommon, aCommon) => {
                    foundSubsequence2(nCommon, aCommon, bCommon);
                  },
                  isCommon: (bIndex, aIndex) => isCommon2(aIndex, bIndex)
                };
              }
              const tStart = aStart;
              const tEnd = aEnd;
              aStart = bStart;
              aEnd = bEnd;
              bStart = tStart;
              bEnd = tEnd;
            }
            const {
              foundSubsequence,
              isCommon
            } = callbacks[transposed ? 1 : 0];
            divide(nChange, aStart, aEnd, bStart, bEnd, isCommon, aIndexesF, aIndexesR, division);
            const {
              nChangePreceding,
              aEndPreceding,
              bEndPreceding,
              nCommonPreceding,
              aCommonPreceding,
              bCommonPreceding,
              nCommonFollowing,
              aCommonFollowing,
              bCommonFollowing,
              nChangeFollowing,
              aStartFollowing,
              bStartFollowing
            } = division;
            if (aStart < aEndPreceding && bStart < bEndPreceding) {
              findSubsequences(nChangePreceding, aStart, aEndPreceding, bStart, bEndPreceding, transposed, callbacks, aIndexesF, aIndexesR, division);
            }
            if (nCommonPreceding !== 0) {
              foundSubsequence(nCommonPreceding, aCommonPreceding, bCommonPreceding);
            }
            if (nCommonFollowing !== 0) {
              foundSubsequence(nCommonFollowing, aCommonFollowing, bCommonFollowing);
            }
            if (aStartFollowing < aEnd && bStartFollowing < bEnd) {
              findSubsequences(nChangeFollowing, aStartFollowing, aEnd, bStartFollowing, bEnd, transposed, callbacks, aIndexesF, aIndexesR, division);
            }
          };
          const validateLength = (name, arg) => {
            if (typeof arg !== "number") {
              throw new TypeError(`${pkg}: ${name} typeof ${typeof arg} is not a number`);
            }
            if (!Number.isSafeInteger(arg)) {
              throw new RangeError(`${pkg}: ${name} value ${arg} is not a safe integer`);
            }
            if (arg < 0) {
              throw new RangeError(`${pkg}: ${name} value ${arg} is a negative integer`);
            }
          };
          const validateCallback = (name, arg) => {
            const type = typeof arg;
            if (type !== "function") {
              throw new TypeError(`${pkg}: ${name} typeof ${type} is not a function`);
            }
          };
          function diffSequence(aLength, bLength, isCommon, foundSubsequence) {
            validateLength("aLength", aLength);
            validateLength("bLength", bLength);
            validateCallback("isCommon", isCommon);
            validateCallback("foundSubsequence", foundSubsequence);
            const nCommonF = countCommonItemsF(0, aLength, 0, bLength, isCommon);
            if (nCommonF !== 0) {
              foundSubsequence(nCommonF, 0, 0);
            }
            if (aLength !== nCommonF || bLength !== nCommonF) {
              const aStart = nCommonF;
              const bStart = nCommonF;
              const nCommonR = countCommonItemsR(aStart, aLength - 1, bStart, bLength - 1, isCommon);
              const aEnd = aLength - nCommonR;
              const bEnd = bLength - nCommonR;
              const nCommonFR = nCommonF + nCommonR;
              if (aLength !== nCommonFR && bLength !== nCommonFR) {
                const nChange = 0;
                const transposed = false;
                const callbacks = [{
                  foundSubsequence,
                  isCommon
                }];
                const aIndexesF = [NOT_YET_SET];
                const aIndexesR = [NOT_YET_SET];
                const division = {
                  aCommonFollowing: NOT_YET_SET,
                  aCommonPreceding: NOT_YET_SET,
                  aEndPreceding: NOT_YET_SET,
                  aStartFollowing: NOT_YET_SET,
                  bCommonFollowing: NOT_YET_SET,
                  bCommonPreceding: NOT_YET_SET,
                  bEndPreceding: NOT_YET_SET,
                  bStartFollowing: NOT_YET_SET,
                  nChangeFollowing: NOT_YET_SET,
                  nChangePreceding: NOT_YET_SET,
                  nCommonFollowing: NOT_YET_SET,
                  nCommonPreceding: NOT_YET_SET
                };
                findSubsequences(nChange, aStart, aEnd, bStart, bEnd, transposed, callbacks, aIndexesF, aIndexesR, division);
              }
              if (nCommonR !== 0) {
                foundSubsequence(nCommonR, aEnd, bEnd);
              }
            }
          }
        })();
        module.exports = __webpack_exports__;
      })();
    }
  });

  // tests/data/plugin_matchers/node_modules/color-name/index.js
  var require_color_name = __commonJS({
    "tests/data/plugin_matchers/node_modules/color-name/index.js"(exports, module) {
      "use strict";
      module.exports = {
        "aliceblue": [240, 248, 255],
        "antiquewhite": [250, 235, 215],
        "aqua": [0, 255, 255],
        "aquamarine": [127, 255, 212],
        "azure": [240, 255, 255],
        "beige": [245, 245, 220],
        "bisque": [255, 228, 196],
        "black": [0, 0, 0],
        "blanchedalmond": [255, 235, 205],
        "blue": [0, 0, 255],
        "blueviolet": [138, 43, 226],
        "brown": [165, 42, 42],
        "burlywood": [222, 184, 135],
        "cadetblue": [95, 158, 160],
        "chartreuse": [127, 255, 0],
        "chocolate": [210, 105, 30],
        "coral": [255, 127, 80],
        "cornflowerblue": [100, 149, 237],
        "cornsilk": [255, 248, 220],
        "crimson": [220, 20, 60],
        "cyan": [0, 255, 255],
        "darkblue": [0, 0, 139],
        "darkcyan": [0, 139, 139],
        "darkgoldenrod": [184, 134, 11],
        "darkgray": [169, 169, 169],
        "darkgreen": [0, 100, 0],
        "darkgrey": [169, 169, 169],
        "darkkhaki": [189, 183, 107],
        "darkmagenta": [139, 0, 139],
        "darkolivegreen": [85, 107, 47],
        "darkorange": [255, 140, 0],
        "darkorchid": [153, 50, 204],
        "darkred": [139, 0, 0],
        "darksalmon": [233, 150, 122],
        "darkseagreen": [143, 188, 143],
        "darkslateblue": [72, 61, 139],
        "darkslategray": [47, 79, 79],
        "darkslategrey": [47, 79, 79],
        "darkturquoise": [0, 206, 209],
        "darkviolet": [148, 0, 211],
        "deeppink": [255, 20, 147],
        "deepskyblue": [0, 191, 255],
        "dimgray": [105, 105, 105],
        "dimgrey": [105, 105, 105],
        "dodgerblue": [30, 144, 255],
        "firebrick": [178, 34, 34],
        "floralwhite": [255, 250, 240],
        "forestgreen": [34, 139, 34],
        "fuchsia": [255, 0, 255],
        "gainsboro": [220, 220, 220],
        "ghostwhite": [248, 248, 255],
        "gold": [255, 215, 0],
        "goldenrod": [218, 165, 32],
        "gray": [128, 128, 128],
        "green": [0, 128, 0],
        "greenyellow": [173, 255, 47],
        "grey": [128, 128, 128],
        "honeydew": [240, 255, 240],
        "hotpink": [255, 105, 180],
        "indianred": [205, 92, 92],
        "indigo": [75, 0, 130],
        "ivory": [255, 255, 240],
        "khaki": [240, 230, 140],
        "lavender": [230, 230, 250],
        "lavenderblush": [255, 240, 245],
        "lawngreen": [124, 252, 0],
        "lemonchiffon": [255, 250, 205],
        "lightblue": [173, 216, 230],
        "lightcoral": [240, 128, 128],
        "lightcyan": [224, 255, 255],
        "lightgoldenrodyellow": [250, 250, 210],
        "lightgray": [211, 211, 211],
        "lightgreen": [144, 238, 144],
        "lightgrey": [211, 211, 211],
        "lightpink": [255, 182, 193],
        "lightsalmon": [255, 160, 122],
        "lightseagreen": [32, 178, 170],
        "lightskyblue": [135, 206, 250],
        "lightslategray": [119, 136, 153],
        "lightslategrey": [119, 136, 153],
        "lightsteelblue": [176, 196, 222],
        "lightyellow": [255, 255, 224],
        "lime": [0, 255, 0],
        "limegreen": [50, 205, 50],
        "linen": [250, 240, 230],
        "magenta": [255, 0, 255],
        "maroon": [128, 0, 0],
        "mediumaquamarine": [102, 205, 170],
        "mediumblue": [0, 0, 205],
        "mediumorchid": [186, 85, 211],
        "mediumpurple": [147, 112, 219],
        "mediumseagreen": [60, 179, 113],
        "mediumslateblue": [123, 104, 238],
        "mediumspringgreen": [0, 250, 154],
        "mediumturquoise": [72, 209, 204],
        "mediumvioletred": [199, 21, 133],
        "midnightblue": [25, 25, 112],
        "mintcream": [245, 255, 250],
        "mistyrose": [255, 228, 225],
        "moccasin": [255, 228, 181],
        "navajowhite": [255, 222, 173],
        "navy": [0, 0, 128],
        "oldlace": [253, 245, 230],
        "olive": [128, 128, 0],
        "olivedrab": [107, 142, 35],
        "orange": [255, 165, 0],
        "orangered": [255, 69, 0],
        "orchid": [218, 112, 214],
        "palegoldenrod": [238, 232, 170],
        "palegreen": [152, 251, 152],
        "paleturquoise": [175, 238, 238],
        "palevioletred": [219, 112, 147],
        "papayawhip": [255, 239, 213],
        "peachpuff": [255, 218, 185],
        "peru": [205, 133, 63],
        "pink": [255, 192, 203],
        "plum": [221, 160, 221],
        "powderblue": [176, 224, 230],
        "purple": [128, 0, 128],
        "rebeccapurple": [102, 51, 153],
        "red": [255, 0, 0],
        "rosybrown": [188, 143, 143],
        "royalblue": [65, 105, 225],
        "saddlebrown": [139, 69, 19],
        "salmon": [250, 128, 114],
        "sandybrown": [244, 164, 96],
        "seagreen": [46, 139, 87],
        "seashell": [255, 245, 238],
        "sienna": [160, 82, 45],
        "silver": [192, 192, 192],
        "skyblue": [135, 206, 235],
        "slateblue": [106, 90, 205],
        "slategray": [112, 128, 144],
        "slategrey": [112, 128, 144],
        "snow": [255, 250, 250],
        "springgreen": [0, 255, 127],
        "steelblue": [70, 130, 180],
        "tan": [210, 180, 140],
        "teal": [0, 128, 128],
        "thistle": [216, 191, 216],
        "tomato": [255, 99, 71],
        "turquoise": [64, 224, 208],
        "violet": [238, 130, 238],
        "wheat": [245, 222, 179],
        "white": [255, 255, 255],
        "whitesmoke": [245, 245, 245],
        "yellow": [255, 255, 0],
        "yellowgreen": [154, 205, 50]
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/color-convert/conversions.js
  var require_conversions = __commonJS({
    "tests/data/plugin_matchers/node_modules/color-convert/conversions.js"(exports, module) {
      var cssKeywords = require_color_name();
      var reverseKeywords = {};
      for (const key of Object.keys(cssKeywords)) {
        reverseKeywords[cssKeywords[key]] = key;
      }
      var convert = {
        rgb: { channels: 3, labels: "rgb" },
        hsl: { channels: 3, labels: "hsl" },
        hsv: { channels: 3, labels: "hsv" },
        hwb: { channels: 3, labels: "hwb" },
        cmyk: { channels: 4, labels: "cmyk" },
        xyz: { channels: 3, labels: "xyz" },
        lab: { channels: 3, labels: "lab" },
        lch: { channels: 3, labels: "lch" },
        hex: { channels: 1, labels: ["hex"] },
        keyword: { channels: 1, labels: ["keyword"] },
        ansi16: { channels: 1, labels: ["ansi16"] },
        ansi256: { channels: 1, labels: ["ansi256"] },
        hcg: { channels: 3, labels: ["h", "c", "g"] },
        apple: { channels: 3, labels: ["r16", "g16", "b16"] },
        gray: { channels: 1, labels: ["gray"] }
      };
      module.exports = convert;
      for (const model of Object.keys(convert)) {
        if (!("channels" in convert[model])) {
          throw new Error("missing channels property: " + model);
        }
        if (!("labels" in convert[model])) {
          throw new Error("missing channel labels property: " + model);
        }
        if (convert[model].labels.length !== convert[model].channels) {
          throw new Error("channel and label counts mismatch: " + model);
        }
        const { channels, labels } = convert[model];
        delete convert[model].channels;
        delete convert[model].labels;
        Object.defineProperty(convert[model], "channels", { value: channels });
        Object.defineProperty(convert[model], "labels", { value: labels });
      }
      convert.rgb.hsl = function(rgb) {
        const r = rgb[0] / 255;
        const g = rgb[1] / 255;
        const b = rgb[2] / 255;
        const min = Math.min(r, g, b);
        const max = Math.max(r, g, b);
        const delta = max - min;
        let h;
        let s;
        if (max === min) {
          h = 0;
        } else if (r === max) {
          h = (g - b) / delta;
        } else if (g === max) {
          h = 2 + (b - r) / delta;
        } else if (b === max) {
          h = 4 + (r - g) / delta;
        }
        h = Math.min(h * 60, 360);
        if (h < 0) {
          h += 360;
        }
        const l = (min + max) / 2;
        if (max === min) {
          s = 0;
        } else if (l <= 0.5) {
          s = delta / (max + min);
        } else {
          s = delta / (2 - max - min);
        }
        return [h, s * 100, l * 100];
      };
      convert.rgb.hsv = function(rgb) {
        let rdif;
        let gdif;
        let bdif;
        let h;
        let s;
        const r = rgb[0] / 255;
        const g = rgb[1] / 255;
        const b = rgb[2] / 255;
        const v = Math.max(r, g, b);
        const diff = v - Math.min(r, g, b);
        const diffc = function(c) {
          return (v - c) / 6 / diff + 1 / 2;
        };
        if (diff === 0) {
          h = 0;
          s = 0;
        } else {
          s = diff / v;
          rdif = diffc(r);
          gdif = diffc(g);
          bdif = diffc(b);
          if (r === v) {
            h = bdif - gdif;
          } else if (g === v) {
            h = 1 / 3 + rdif - bdif;
          } else if (b === v) {
            h = 2 / 3 + gdif - rdif;
          }
          if (h < 0) {
            h += 1;
          } else if (h > 1) {
            h -= 1;
          }
        }
        return [
          h * 360,
          s * 100,
          v * 100
        ];
      };
      convert.rgb.hwb = function(rgb) {
        const r = rgb[0];
        const g = rgb[1];
        let b = rgb[2];
        const h = convert.rgb.hsl(rgb)[0];
        const w = 1 / 255 * Math.min(r, Math.min(g, b));
        b = 1 - 1 / 255 * Math.max(r, Math.max(g, b));
        return [h, w * 100, b * 100];
      };
      convert.rgb.cmyk = function(rgb) {
        const r = rgb[0] / 255;
        const g = rgb[1] / 255;
        const b = rgb[2] / 255;
        const k = Math.min(1 - r, 1 - g, 1 - b);
        const c = (1 - r - k) / (1 - k) || 0;
        const m = (1 - g - k) / (1 - k) || 0;
        const y = (1 - b - k) / (1 - k) || 0;
        return [c * 100, m * 100, y * 100, k * 100];
      };
      function comparativeDistance(x, y) {
        return (x[0] - y[0]) ** 2 + (x[1] - y[1]) ** 2 + (x[2] - y[2]) ** 2;
      }
      convert.rgb.keyword = function(rgb) {
        const reversed = reverseKeywords[rgb];
        if (reversed) {
          return reversed;
        }
        let currentClosestDistance = Infinity;
        let currentClosestKeyword;
        for (const keyword of Object.keys(cssKeywords)) {
          const value = cssKeywords[keyword];
          const distance = comparativeDistance(rgb, value);
          if (distance < currentClosestDistance) {
            currentClosestDistance = distance;
            currentClosestKeyword = keyword;
          }
        }
        return currentClosestKeyword;
      };
      convert.keyword.rgb = function(keyword) {
        return cssKeywords[keyword];
      };
      convert.rgb.xyz = function(rgb) {
        let r = rgb[0] / 255;
        let g = rgb[1] / 255;
        let b = rgb[2] / 255;
        r = r > 0.04045 ? ((r + 0.055) / 1.055) ** 2.4 : r / 12.92;
        g = g > 0.04045 ? ((g + 0.055) / 1.055) ** 2.4 : g / 12.92;
        b = b > 0.04045 ? ((b + 0.055) / 1.055) ** 2.4 : b / 12.92;
        const x = r * 0.4124 + g * 0.3576 + b * 0.1805;
        const y = r * 0.2126 + g * 0.7152 + b * 0.0722;
        const z = r * 0.0193 + g * 0.1192 + b * 0.9505;
        return [x * 100, y * 100, z * 100];
      };
      convert.rgb.lab = function(rgb) {
        const xyz = convert.rgb.xyz(rgb);
        let x = xyz[0];
        let y = xyz[1];
        let z = xyz[2];
        x /= 95.047;
        y /= 100;
        z /= 108.883;
        x = x > 8856e-6 ? x ** (1 / 3) : 7.787 * x + 16 / 116;
        y = y > 8856e-6 ? y ** (1 / 3) : 7.787 * y + 16 / 116;
        z = z > 8856e-6 ? z ** (1 / 3) : 7.787 * z + 16 / 116;
        const l = 116 * y - 16;
        const a = 500 * (x - y);
        const b = 200 * (y - z);
        return [l, a, b];
      };
      convert.hsl.rgb = function(hsl) {
        const h = hsl[0] / 360;
        const s = hsl[1] / 100;
        const l = hsl[2] / 100;
        let t2;
        let t3;
        let val;
        if (s === 0) {
          val = l * 255;
          return [val, val, val];
        }
        if (l < 0.5) {
          t2 = l * (1 + s);
        } else {
          t2 = l + s - l * s;
        }
        const t1 = 2 * l - t2;
        const rgb = [0, 0, 0];
        for (let i = 0; i < 3; i++) {
          t3 = h + 1 / 3 * -(i - 1);
          if (t3 < 0) {
            t3++;
          }
          if (t3 > 1) {
            t3--;
          }
          if (6 * t3 < 1) {
            val = t1 + (t2 - t1) * 6 * t3;
          } else if (2 * t3 < 1) {
            val = t2;
          } else if (3 * t3 < 2) {
            val = t1 + (t2 - t1) * (2 / 3 - t3) * 6;
          } else {
            val = t1;
          }
          rgb[i] = val * 255;
        }
        return rgb;
      };
      convert.hsl.hsv = function(hsl) {
        const h = hsl[0];
        let s = hsl[1] / 100;
        let l = hsl[2] / 100;
        let smin = s;
        const lmin = Math.max(l, 0.01);
        l *= 2;
        s *= l <= 1 ? l : 2 - l;
        smin *= lmin <= 1 ? lmin : 2 - lmin;
        const v = (l + s) / 2;
        const sv = l === 0 ? 2 * smin / (lmin + smin) : 2 * s / (l + s);
        return [h, sv * 100, v * 100];
      };
      convert.hsv.rgb = function(hsv) {
        const h = hsv[0] / 60;
        const s = hsv[1] / 100;
        let v = hsv[2] / 100;
        const hi = Math.floor(h) % 6;
        const f = h - Math.floor(h);
        const p2 = 255 * v * (1 - s);
        const q = 255 * v * (1 - s * f);
        const t = 255 * v * (1 - s * (1 - f));
        v *= 255;
        switch (hi) {
          case 0:
            return [v, t, p2];
          case 1:
            return [q, v, p2];
          case 2:
            return [p2, v, t];
          case 3:
            return [p2, q, v];
          case 4:
            return [t, p2, v];
          case 5:
            return [v, p2, q];
        }
      };
      convert.hsv.hsl = function(hsv) {
        const h = hsv[0];
        const s = hsv[1] / 100;
        const v = hsv[2] / 100;
        const vmin = Math.max(v, 0.01);
        let sl;
        let l;
        l = (2 - s) * v;
        const lmin = (2 - s) * vmin;
        sl = s * vmin;
        sl /= lmin <= 1 ? lmin : 2 - lmin;
        sl = sl || 0;
        l /= 2;
        return [h, sl * 100, l * 100];
      };
      convert.hwb.rgb = function(hwb) {
        const h = hwb[0] / 360;
        let wh = hwb[1] / 100;
        let bl = hwb[2] / 100;
        const ratio = wh + bl;
        let f;
        if (ratio > 1) {
          wh /= ratio;
          bl /= ratio;
        }
        const i = Math.floor(6 * h);
        const v = 1 - bl;
        f = 6 * h - i;
        if ((i & 1) !== 0) {
          f = 1 - f;
        }
        const n = wh + f * (v - wh);
        let r;
        let g;
        let b;
        switch (i) {
          default:
          case 6:
          case 0:
            r = v;
            g = n;
            b = wh;
            break;
          case 1:
            r = n;
            g = v;
            b = wh;
            break;
          case 2:
            r = wh;
            g = v;
            b = n;
            break;
          case 3:
            r = wh;
            g = n;
            b = v;
            break;
          case 4:
            r = n;
            g = wh;
            b = v;
            break;
          case 5:
            r = v;
            g = wh;
            b = n;
            break;
        }
        return [r * 255, g * 255, b * 255];
      };
      convert.cmyk.rgb = function(cmyk) {
        const c = cmyk[0] / 100;
        const m = cmyk[1] / 100;
        const y = cmyk[2] / 100;
        const k = cmyk[3] / 100;
        const r = 1 - Math.min(1, c * (1 - k) + k);
        const g = 1 - Math.min(1, m * (1 - k) + k);
        const b = 1 - Math.min(1, y * (1 - k) + k);
        return [r * 255, g * 255, b * 255];
      };
      convert.xyz.rgb = function(xyz) {
        const x = xyz[0] / 100;
        const y = xyz[1] / 100;
        const z = xyz[2] / 100;
        let r;
        let g;
        let b;
        r = x * 3.2406 + y * -1.5372 + z * -0.4986;
        g = x * -0.9689 + y * 1.8758 + z * 0.0415;
        b = x * 0.0557 + y * -0.204 + z * 1.057;
        r = r > 31308e-7 ? 1.055 * r ** (1 / 2.4) - 0.055 : r * 12.92;
        g = g > 31308e-7 ? 1.055 * g ** (1 / 2.4) - 0.055 : g * 12.92;
        b = b > 31308e-7 ? 1.055 * b ** (1 / 2.4) - 0.055 : b * 12.92;
        r = Math.min(Math.max(0, r), 1);
        g = Math.min(Math.max(0, g), 1);
        b = Math.min(Math.max(0, b), 1);
        return [r * 255, g * 255, b * 255];
      };
      convert.xyz.lab = function(xyz) {
        let x = xyz[0];
        let y = xyz[1];
        let z = xyz[2];
        x /= 95.047;
        y /= 100;
        z /= 108.883;
        x = x > 8856e-6 ? x ** (1 / 3) : 7.787 * x + 16 / 116;
        y = y > 8856e-6 ? y ** (1 / 3) : 7.787 * y + 16 / 116;
        z = z > 8856e-6 ? z ** (1 / 3) : 7.787 * z + 16 / 116;
        const l = 116 * y - 16;
        const a = 500 * (x - y);
        const b = 200 * (y - z);
        return [l, a, b];
      };
      convert.lab.xyz = function(lab) {
        const l = lab[0];
        const a = lab[1];
        const b = lab[2];
        let x;
        let y;
        let z;
        y = (l + 16) / 116;
        x = a / 500 + y;
        z = y - b / 200;
        const y2 = y ** 3;
        const x2 = x ** 3;
        const z2 = z ** 3;
        y = y2 > 8856e-6 ? y2 : (y - 16 / 116) / 7.787;
        x = x2 > 8856e-6 ? x2 : (x - 16 / 116) / 7.787;
        z = z2 > 8856e-6 ? z2 : (z - 16 / 116) / 7.787;
        x *= 95.047;
        y *= 100;
        z *= 108.883;
        return [x, y, z];
      };
      convert.lab.lch = function(lab) {
        const l = lab[0];
        const a = lab[1];
        const b = lab[2];
        let h;
        const hr = Math.atan2(b, a);
        h = hr * 360 / 2 / Math.PI;
        if (h < 0) {
          h += 360;
        }
        const c = Math.sqrt(a * a + b * b);
        return [l, c, h];
      };
      convert.lch.lab = function(lch) {
        const l = lch[0];
        const c = lch[1];
        const h = lch[2];
        const hr = h / 360 * 2 * Math.PI;
        const a = c * Math.cos(hr);
        const b = c * Math.sin(hr);
        return [l, a, b];
      };
      convert.rgb.ansi16 = function(args, saturation = null) {
        const [r, g, b] = args;
        let value = saturation === null ? convert.rgb.hsv(args)[2] : saturation;
        value = Math.round(value / 50);
        if (value === 0) {
          return 30;
        }
        let ansi = 30 + (Math.round(b / 255) << 2 | Math.round(g / 255) << 1 | Math.round(r / 255));
        if (value === 2) {
          ansi += 60;
        }
        return ansi;
      };
      convert.hsv.ansi16 = function(args) {
        return convert.rgb.ansi16(convert.hsv.rgb(args), args[2]);
      };
      convert.rgb.ansi256 = function(args) {
        const r = args[0];
        const g = args[1];
        const b = args[2];
        if (r === g && g === b) {
          if (r < 8) {
            return 16;
          }
          if (r > 248) {
            return 231;
          }
          return Math.round((r - 8) / 247 * 24) + 232;
        }
        const ansi = 16 + 36 * Math.round(r / 255 * 5) + 6 * Math.round(g / 255 * 5) + Math.round(b / 255 * 5);
        return ansi;
      };
      convert.ansi16.rgb = function(args) {
        let color = args % 10;
        if (color === 0 || color === 7) {
          if (args > 50) {
            color += 3.5;
          }
          color = color / 10.5 * 255;
          return [color, color, color];
        }
        const mult = (~~(args > 50) + 1) * 0.5;
        const r = (color & 1) * mult * 255;
        const g = (color >> 1 & 1) * mult * 255;
        const b = (color >> 2 & 1) * mult * 255;
        return [r, g, b];
      };
      convert.ansi256.rgb = function(args) {
        if (args >= 232) {
          const c = (args - 232) * 10 + 8;
          return [c, c, c];
        }
        args -= 16;
        let rem;
        const r = Math.floor(args / 36) / 5 * 255;
        const g = Math.floor((rem = args % 36) / 6) / 5 * 255;
        const b = rem % 6 / 5 * 255;
        return [r, g, b];
      };
      convert.rgb.hex = function(args) {
        const integer = ((Math.round(args[0]) & 255) << 16) + ((Math.round(args[1]) & 255) << 8) + (Math.round(args[2]) & 255);
        const string = integer.toString(16).toUpperCase();
        return "000000".substring(string.length) + string;
      };
      convert.hex.rgb = function(args) {
        const match = args.toString(16).match(/[a-f0-9]{6}|[a-f0-9]{3}/i);
        if (!match) {
          return [0, 0, 0];
        }
        let colorString = match[0];
        if (match[0].length === 3) {
          colorString = colorString.split("").map((char) => {
            return char + char;
          }).join("");
        }
        const integer = parseInt(colorString, 16);
        const r = integer >> 16 & 255;
        const g = integer >> 8 & 255;
        const b = integer & 255;
        return [r, g, b];
      };
      convert.rgb.hcg = function(rgb) {
        const r = rgb[0] / 255;
        const g = rgb[1] / 255;
        const b = rgb[2] / 255;
        const max = Math.max(Math.max(r, g), b);
        const min = Math.min(Math.min(r, g), b);
        const chroma = max - min;
        let grayscale;
        let hue;
        if (chroma < 1) {
          grayscale = min / (1 - chroma);
        } else {
          grayscale = 0;
        }
        if (chroma <= 0) {
          hue = 0;
        } else if (max === r) {
          hue = (g - b) / chroma % 6;
        } else if (max === g) {
          hue = 2 + (b - r) / chroma;
        } else {
          hue = 4 + (r - g) / chroma;
        }
        hue /= 6;
        hue %= 1;
        return [hue * 360, chroma * 100, grayscale * 100];
      };
      convert.hsl.hcg = function(hsl) {
        const s = hsl[1] / 100;
        const l = hsl[2] / 100;
        const c = l < 0.5 ? 2 * s * l : 2 * s * (1 - l);
        let f = 0;
        if (c < 1) {
          f = (l - 0.5 * c) / (1 - c);
        }
        return [hsl[0], c * 100, f * 100];
      };
      convert.hsv.hcg = function(hsv) {
        const s = hsv[1] / 100;
        const v = hsv[2] / 100;
        const c = s * v;
        let f = 0;
        if (c < 1) {
          f = (v - c) / (1 - c);
        }
        return [hsv[0], c * 100, f * 100];
      };
      convert.hcg.rgb = function(hcg) {
        const h = hcg[0] / 360;
        const c = hcg[1] / 100;
        const g = hcg[2] / 100;
        if (c === 0) {
          return [g * 255, g * 255, g * 255];
        }
        const pure = [0, 0, 0];
        const hi = h % 1 * 6;
        const v = hi % 1;
        const w = 1 - v;
        let mg = 0;
        switch (Math.floor(hi)) {
          case 0:
            pure[0] = 1;
            pure[1] = v;
            pure[2] = 0;
            break;
          case 1:
            pure[0] = w;
            pure[1] = 1;
            pure[2] = 0;
            break;
          case 2:
            pure[0] = 0;
            pure[1] = 1;
            pure[2] = v;
            break;
          case 3:
            pure[0] = 0;
            pure[1] = w;
            pure[2] = 1;
            break;
          case 4:
            pure[0] = v;
            pure[1] = 0;
            pure[2] = 1;
            break;
          default:
            pure[0] = 1;
            pure[1] = 0;
            pure[2] = w;
        }
        mg = (1 - c) * g;
        return [
          (c * pure[0] + mg) * 255,
          (c * pure[1] + mg) * 255,
          (c * pure[2] + mg) * 255
        ];
      };
      convert.hcg.hsv = function(hcg) {
        const c = hcg[1] / 100;
        const g = hcg[2] / 100;
        const v = c + g * (1 - c);
        let f = 0;
        if (v > 0) {
          f = c / v;
        }
        return [hcg[0], f * 100, v * 100];
      };
      convert.hcg.hsl = function(hcg) {
        const c = hcg[1] / 100;
        const g = hcg[2] / 100;
        const l = g * (1 - c) + 0.5 * c;
        let s = 0;
        if (l > 0 && l < 0.5) {
          s = c / (2 * l);
        } else if (l >= 0.5 && l < 1) {
          s = c / (2 * (1 - l));
        }
        return [hcg[0], s * 100, l * 100];
      };
      convert.hcg.hwb = function(hcg) {
        const c = hcg[1] / 100;
        const g = hcg[2] / 100;
        const v = c + g * (1 - c);
        return [hcg[0], (v - c) * 100, (1 - v) * 100];
      };
      convert.hwb.hcg = function(hwb) {
        const w = hwb[1] / 100;
        const b = hwb[2] / 100;
        const v = 1 - b;
        const c = v - w;
        let g = 0;
        if (c < 1) {
          g = (v - c) / (1 - c);
        }
        return [hwb[0], c * 100, g * 100];
      };
      convert.apple.rgb = function(apple) {
        return [apple[0] / 65535 * 255, apple[1] / 65535 * 255, apple[2] / 65535 * 255];
      };
      convert.rgb.apple = function(rgb) {
        return [rgb[0] / 255 * 65535, rgb[1] / 255 * 65535, rgb[2] / 255 * 65535];
      };
      convert.gray.rgb = function(args) {
        return [args[0] / 100 * 255, args[0] / 100 * 255, args[0] / 100 * 255];
      };
      convert.gray.hsl = function(args) {
        return [0, 0, args[0]];
      };
      convert.gray.hsv = convert.gray.hsl;
      convert.gray.hwb = function(gray) {
        return [0, 100, gray[0]];
      };
      convert.gray.cmyk = function(gray) {
        return [0, 0, 0, gray[0]];
      };
      convert.gray.lab = function(gray) {
        return [gray[0], 0, 0];
      };
      convert.gray.hex = function(gray) {
        const val = Math.round(gray[0] / 100 * 255) & 255;
        const integer = (val << 16) + (val << 8) + val;
        const string = integer.toString(16).toUpperCase();
        return "000000".substring(string.length) + string;
      };
      convert.rgb.gray = function(rgb) {
        const val = (rgb[0] + rgb[1] + rgb[2]) / 3;
        return [val / 255 * 100];
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/color-convert/route.js
  var require_route = __commonJS({
    "tests/data/plugin_matchers/node_modules/color-convert/route.js"(exports, module) {
      var conversions = require_conversions();
      function buildGraph() {
        const graph = {};
        const models = Object.keys(conversions);
        for (let len = models.length, i = 0; i < len; i++) {
          graph[models[i]] = {
            // http://jsperf.com/1-vs-infinity
            // micro-opt, but this is simple.
            distance: -1,
            parent: null
          };
        }
        return graph;
      }
      function deriveBFS(fromModel) {
        const graph = buildGraph();
        const queue = [fromModel];
        graph[fromModel].distance = 0;
        while (queue.length) {
          const current = queue.pop();
          const adjacents = Object.keys(conversions[current]);
          for (let len = adjacents.length, i = 0; i < len; i++) {
            const adjacent = adjacents[i];
            const node = graph[adjacent];
            if (node.distance === -1) {
              node.distance = graph[current].distance + 1;
              node.parent = current;
              queue.unshift(adjacent);
            }
          }
        }
        return graph;
      }
      function link(from, to) {
        return function(args) {
          return to(from(args));
        };
      }
      function wrapConversion(toModel, graph) {
        const path = [graph[toModel].parent, toModel];
        let fn = conversions[graph[toModel].parent][toModel];
        let cur = graph[toModel].parent;
        while (graph[cur].parent) {
          path.unshift(graph[cur].parent);
          fn = link(conversions[graph[cur].parent][cur], fn);
          cur = graph[cur].parent;
        }
        fn.conversion = path;
        return fn;
      }
      module.exports = function(fromModel) {
        const graph = deriveBFS(fromModel);
        const conversion = {};
        const models = Object.keys(graph);
        for (let len = models.length, i = 0; i < len; i++) {
          const toModel = models[i];
          const node = graph[toModel];
          if (node.parent === null) {
            continue;
          }
          conversion[toModel] = wrapConversion(toModel, graph);
        }
        return conversion;
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/color-convert/index.js
  var require_color_convert = __commonJS({
    "tests/data/plugin_matchers/node_modules/color-convert/index.js"(exports, module) {
      var conversions = require_conversions();
      var route = require_route();
      var convert = {};
      var models = Object.keys(conversions);
      function wrapRaw(fn) {
        const wrappedFn = function(...args) {
          const arg0 = args[0];
          if (arg0 === void 0 || arg0 === null) {
            return arg0;
          }
          if (arg0.length > 1) {
            args = arg0;
          }
          return fn(args);
        };
        if ("conversion" in fn) {
          wrappedFn.conversion = fn.conversion;
        }
        return wrappedFn;
      }
      function wrapRounded(fn) {
        const wrappedFn = function(...args) {
          const arg0 = args[0];
          if (arg0 === void 0 || arg0 === null) {
            return arg0;
          }
          if (arg0.length > 1) {
            args = arg0;
          }
          const result = fn(args);
          if (typeof result === "object") {
            for (let len = result.length, i = 0; i < len; i++) {
              result[i] = Math.round(result[i]);
            }
          }
          return result;
        };
        if ("conversion" in fn) {
          wrappedFn.conversion = fn.conversion;
        }
        return wrappedFn;
      }
      models.forEach((fromModel) => {
        convert[fromModel] = {};
        Object.defineProperty(convert[fromModel], "channels", { value: conversions[fromModel].channels });
        Object.defineProperty(convert[fromModel], "labels", { value: conversions[fromModel].labels });
        const routes = route(fromModel);
        const routeModels = Object.keys(routes);
        routeModels.forEach((toModel) => {
          const fn = routes[toModel];
          convert[fromModel][toModel] = wrapRounded(fn);
          convert[fromModel][toModel].raw = wrapRaw(fn);
        });
      });
      module.exports = convert;
    }
  });

  // tests/data/plugin_matchers/node_modules/ansi-styles/index.js
  var require_ansi_styles = __commonJS({
    "tests/data/plugin_matchers/node_modules/ansi-styles/index.js"(exports, module) {
      "use strict";
      var wrapAnsi16 = (fn, offset) => (...args) => {
        const code = fn(...args);
        return `\x1B[${code + offset}m`;
      };
      var wrapAnsi256 = (fn, offset) => (...args) => {
        const code = fn(...args);
        return `\x1B[${38 + offset};5;${code}m`;
      };
      var wrapAnsi16m = (fn, offset) => (...args) => {
        const rgb = fn(...args);
        return `\x1B[${38 + offset};2;${rgb[0]};${rgb[1]};${rgb[2]}m`;
      };
      var ansi2ansi = (n) => n;
      var rgb2rgb = (r, g, b) => [r, g, b];
      var setLazyProperty = (object, property, get) => {
        Object.defineProperty(object, property, {
          get: () => {
            const value = get();
            Object.defineProperty(object, property, {
              value,
              enumerable: true,
              configurable: true
            });
            return value;
          },
          enumerable: true,
          configurable: true
        });
      };
      var colorConvert;
      var makeDynamicStyles = (wrap, targetSpace, identity, isBackground) => {
        if (colorConvert === void 0) {
          colorConvert = require_color_convert();
        }
        const offset = isBackground ? 10 : 0;
        const styles = {};
        for (const [sourceSpace, suite] of Object.entries(colorConvert)) {
          const name = sourceSpace === "ansi16" ? "ansi" : sourceSpace;
          if (sourceSpace === targetSpace) {
            styles[name] = wrap(identity, offset);
          } else if (typeof suite === "object") {
            styles[name] = wrap(suite[targetSpace], offset);
          }
        }
        return styles;
      };
      function assembleStyles() {
        const codes = /* @__PURE__ */ new Map();
        const styles = {
          modifier: {
            reset: [0, 0],
            // 21 isn't widely supported and 22 does the same thing
            bold: [1, 22],
            dim: [2, 22],
            italic: [3, 23],
            underline: [4, 24],
            inverse: [7, 27],
            hidden: [8, 28],
            strikethrough: [9, 29]
          },
          color: {
            black: [30, 39],
            red: [31, 39],
            green: [32, 39],
            yellow: [33, 39],
            blue: [34, 39],
            magenta: [35, 39],
            cyan: [36, 39],
            white: [37, 39],
            // Bright color
            blackBright: [90, 39],
            redBright: [91, 39],
            greenBright: [92, 39],
            yellowBright: [93, 39],
            blueBright: [94, 39],
            magentaBright: [95, 39],
            cyanBright: [96, 39],
            whiteBright: [97, 39]
          },
          bgColor: {
            bgBlack: [40, 49],
            bgRed: [41, 49],
            bgGreen: [42, 49],
            bgYellow: [43, 49],
            bgBlue: [44, 49],
            bgMagenta: [45, 49],
            bgCyan: [46, 49],
            bgWhite: [47, 49],
            // Bright color
            bgBlackBright: [100, 49],
            bgRedBright: [101, 49],
            bgGreenBright: [102, 49],
            bgYellowBright: [103, 49],
            bgBlueBright: [104, 49],
            bgMagentaBright: [105, 49],
            bgCyanBright: [106, 49],
            bgWhiteBright: [107, 49]
          }
        };
        styles.color.gray = styles.color.blackBright;
        styles.bgColor.bgGray = styles.bgColor.bgBlackBright;
        styles.color.grey = styles.color.blackBright;
        styles.bgColor.bgGrey = styles.bgColor.bgBlackBright;
        for (const [groupName, group] of Object.entries(styles)) {
          for (const [styleName, style] of Object.entries(group)) {
            styles[styleName] = {
              open: `\x1B[${style[0]}m`,
              close: `\x1B[${style[1]}m`
            };
            group[styleName] = styles[styleName];
            codes.set(style[0], style[1]);
          }
          Object.defineProperty(styles, groupName, {
            value: group,
            enumerable: false
          });
        }
        Object.defineProperty(styles, "codes", {
          value: codes,
          enumerable: false
        });
        styles.color.close = "\x1B[39m";
        styles.bgColor.close = "\x1B[49m";
        setLazyProperty(styles.color, "ansi", () => makeDynamicStyles(wrapAnsi16, "ansi16", ansi2ansi, false));
        setLazyProperty(styles.color, "ansi256", () => makeDynamicStyles(wrapAnsi256, "ansi256", ansi2ansi, false));
        setLazyProperty(styles.color, "ansi16m", () => makeDynamicStyles(wrapAnsi16m, "rgb", rgb2rgb, false));
        setLazyProperty(styles.bgColor, "ansi", () => makeDynamicStyles(wrapAnsi16, "ansi16", ansi2ansi, true));
        setLazyProperty(styles.bgColor, "ansi256", () => makeDynamicStyles(wrapAnsi256, "ansi256", ansi2ansi, true));
        setLazyProperty(styles.bgColor, "ansi16m", () => makeDynamicStyles(wrapAnsi16m, "rgb", rgb2rgb, true));
        return styles;
      }
      Object.defineProperty(module, "exports", {
        enumerable: true,
        get: assembleStyles
      });
    }
  });

  // tests/data/plugin_matchers/node_modules/supports-color/browser.js
  var require_browser = __commonJS({
    "tests/data/plugin_matchers/node_modules/supports-color/browser.js"(exports, module) {
      "use strict";
      module.exports = {
        stdout: false,
        stderr: false
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/chalk/source/util.js
  var require_util = __commonJS({
    "tests/data/plugin_matchers/node_modules/chalk/source/util.js"(exports, module) {
      "use strict";
      var stringReplaceAll = (string, substring, replacer) => {
        let index = string.indexOf(substring);
        if (index === -1) {
          return string;
        }
        const substringLength = substring.length;
        let endIndex = 0;
        let returnValue = "";
        do {
          returnValue += string.substr(endIndex, index - endIndex) + substring + replacer;
          endIndex = index + substringLength;
          index = string.indexOf(substring, endIndex);
        } while (index !== -1);
        returnValue += string.substr(endIndex);
        return returnValue;
      };
      var stringEncaseCRLFWithFirstIndex = (string, prefix, postfix, index) => {
        let endIndex = 0;
        let returnValue = "";
        do {
          const gotCR = string[index - 1] === "\r";
          returnValue += string.substr(endIndex, (gotCR ? index - 1 : index) - endIndex) + prefix + (gotCR ? "\r\n" : "\n") + postfix;
          endIndex = index + 1;
          index = string.indexOf("\n", endIndex);
        } while (index !== -1);
        returnValue += string.substr(endIndex);
        return returnValue;
      };
      module.exports = {
        stringReplaceAll,
        stringEncaseCRLFWithFirstIndex
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/chalk/source/templates.js
  var require_templates = __commonJS({
    "tests/data/plugin_matchers/node_modules/chalk/source/templates.js"(exports, module) {
      "use strict";
      var TEMPLATE_REGEX = /(?:\\(u(?:[a-f\d]{4}|\{[a-f\d]{1,6}\})|x[a-f\d]{2}|.))|(?:\{(~)?(\w+(?:\([^)]*\))?(?:\.\w+(?:\([^)]*\))?)*)(?:[ \t]|(?=\r?\n)))|(\})|((?:.|[\r\n\f])+?)/gi;
      var STYLE_REGEX = /(?:^|\.)(\w+)(?:\(([^)]*)\))?/g;
      var STRING_REGEX = /^(['"])((?:\\.|(?!\1)[^\\])*)\1$/;
      var ESCAPE_REGEX = /\\(u(?:[a-f\d]{4}|{[a-f\d]{1,6}})|x[a-f\d]{2}|.)|([^\\])/gi;
      var ESCAPES = /* @__PURE__ */ new Map([
        ["n", "\n"],
        ["r", "\r"],
        ["t", "	"],
        ["b", "\b"],
        ["f", "\f"],
        ["v", "\v"],
        ["0", "\0"],
        ["\\", "\\"],
        ["e", "\x1B"],
        ["a", "\x07"]
      ]);
      function unescape(c) {
        const u = c[0] === "u";
        const bracket = c[1] === "{";
        if (u && !bracket && c.length === 5 || c[0] === "x" && c.length === 3) {
          return String.fromCharCode(parseInt(c.slice(1), 16));
        }
        if (u && bracket) {
          return String.fromCodePoint(parseInt(c.slice(2, -1), 16));
        }
        return ESCAPES.get(c) || c;
      }
      function parseArguments(name, arguments_) {
        const results = [];
        const chunks = arguments_.trim().split(/\s*,\s*/g);
        let matches;
        for (const chunk of chunks) {
          const number = Number(chunk);
          if (!Number.isNaN(number)) {
            results.push(number);
          } else if (matches = chunk.match(STRING_REGEX)) {
            results.push(matches[2].replace(ESCAPE_REGEX, (m, escape, character) => escape ? unescape(escape) : character));
          } else {
            throw new Error(`Invalid Chalk template style argument: ${chunk} (in style '${name}')`);
          }
        }
        return results;
      }
      function parseStyle(style) {
        STYLE_REGEX.lastIndex = 0;
        const results = [];
        let matches;
        while ((matches = STYLE_REGEX.exec(style)) !== null) {
          const name = matches[1];
          if (matches[2]) {
            const args = parseArguments(name, matches[2]);
            results.push([name].concat(args));
          } else {
            results.push([name]);
          }
        }
        return results;
      }
      function buildStyle(chalk, styles) {
        const enabled = {};
        for (const layer of styles) {
          for (const style of layer.styles) {
            enabled[style[0]] = layer.inverse ? null : style.slice(1);
          }
        }
        let current = chalk;
        for (const [styleName, styles2] of Object.entries(enabled)) {
          if (!Array.isArray(styles2)) {
            continue;
          }
          if (!(styleName in current)) {
            throw new Error(`Unknown Chalk style: ${styleName}`);
          }
          current = styles2.length > 0 ? current[styleName](...styles2) : current[styleName];
        }
        return current;
      }
      module.exports = (chalk, temporary) => {
        const styles = [];
        const chunks = [];
        let chunk = [];
        temporary.replace(TEMPLATE_REGEX, (m, escapeCharacter, inverse, style, close, character) => {
          if (escapeCharacter) {
            chunk.push(unescape(escapeCharacter));
          } else if (style) {
            const string = chunk.join("");
            chunk = [];
            chunks.push(styles.length === 0 ? string : buildStyle(chalk, styles)(string));
            styles.push({ inverse, styles: parseStyle(style) });
          } else if (close) {
            if (styles.length === 0) {
              throw new Error("Found extraneous } in Chalk template literal");
            }
            chunks.push(buildStyle(chalk, styles)(chunk.join("")));
            chunk = [];
            styles.pop();
          } else {
            chunk.push(character);
          }
        });
        chunks.push(chunk.join(""));
        if (styles.length > 0) {
          const errMessage = `Chalk template literal is missing ${styles.length} closing bracket${styles.length === 1 ? "" : "s"} (\`}\`)`;
          throw new Error(errMessage);
        }
        return chunks.join("");
      };
    }
  });

  // tests/data/plugin_matchers/node_modules/chalk/source/index.js
  var require_source = __commonJS({
    "tests/data/plugin_matchers/node_modules/chalk/source/index.js"(exports, module) {
      "use strict";
      var ansiStyles = require_ansi_styles();
      var { stdout: stdoutColor, stderr: stderrColor } = require_browser();
      var {
        stringReplaceAll,
        stringEncaseCRLFWithFirstIndex
      } = require_util();
      var { isArray } = Array;
      var levelMapping = [
        "ansi",
        "ansi",
        "ansi256",
        "ansi16m"
      ];
      var styles = /* @__PURE__ */ Object.create(null);
      var applyOptions = (object, options = {}) => {
        if (options.level && !(Number.isInteger(options.level) && options.level >= 0 && options.level <= 3)) {
          throw new Error("The `level` option should be an integer from 0 to 3");
        }
        const colorLevel = stdoutColor ? stdoutColor.level : 0;
        object.level = options.level === void 0 ? colorLevel : options.level;
      };
      var ChalkClass = class {
        constructor(options) {
          return chalkFactory(options);
        }
      };
      var chalkFactory = (options) => {
        const chalk2 = {};
        applyOptions(chalk2, options);
        chalk2.template = (...arguments_) => chalkTag(chalk2.template, ...arguments_);
        Object.setPrototypeOf(chalk2, Chalk.prototype);
        Object.setPrototypeOf(chalk2.template, chalk2);
        chalk2.template.constructor = () => {
          throw new Error("`chalk.constructor()` is deprecated. Use `new chalk.Instance()` instead.");
        };
        chalk2.template.Instance = ChalkClass;
        return chalk2.template;
      };
      function Chalk(options) {
        return chalkFactory(options);
      }
      for (const [styleName, style] of Object.entries(ansiStyles)) {
        styles[styleName] = {
          get() {
            const builder = createBuilder(this, createStyler(style.open, style.close, this._styler), this._isEmpty);
            Object.defineProperty(this, styleName, { value: builder });
            return builder;
          }
        };
      }
      styles.visible = {
        get() {
          const builder = createBuilder(this, this._styler, true);
          Object.defineProperty(this, "visible", { value: builder });
          return builder;
        }
      };
      var usedModels = ["rgb", "hex", "keyword", "hsl", "hsv", "hwb", "ansi", "ansi256"];
      for (const model of usedModels) {
        styles[model] = {
          get() {
            const { level } = this;
            return function(...arguments_) {
              const styler = createStyler(ansiStyles.color[levelMapping[level]][model](...arguments_), ansiStyles.color.close, this._styler);
              return createBuilder(this, styler, this._isEmpty);
            };
          }
        };
      }
      for (const model of usedModels) {
        const bgModel = "bg" + model[0].toUpperCase() + model.slice(1);
        styles[bgModel] = {
          get() {
            const { level } = this;
            return function(...arguments_) {
              const styler = createStyler(ansiStyles.bgColor[levelMapping[level]][model](...arguments_), ansiStyles.bgColor.close, this._styler);
              return createBuilder(this, styler, this._isEmpty);
            };
          }
        };
      }
      var proto = Object.defineProperties(() => {
      }, {
        ...styles,
        level: {
          enumerable: true,
          get() {
            return this._generator.level;
          },
          set(level) {
            this._generator.level = level;
          }
        }
      });
      var createStyler = (open, close, parent) => {
        let openAll;
        let closeAll;
        if (parent === void 0) {
          openAll = open;
          closeAll = close;
        } else {
          openAll = parent.openAll + open;
          closeAll = close + parent.closeAll;
        }
        return {
          open,
          close,
          openAll,
          closeAll,
          parent
        };
      };
      var createBuilder = (self, _styler, _isEmpty) => {
        const builder = (...arguments_) => {
          if (isArray(arguments_[0]) && isArray(arguments_[0].raw)) {
            return applyStyle(builder, chalkTag(builder, ...arguments_));
          }
          return applyStyle(builder, arguments_.length === 1 ? "" + arguments_[0] : arguments_.join(" "));
        };
        Object.setPrototypeOf(builder, proto);
        builder._generator = self;
        builder._styler = _styler;
        builder._isEmpty = _isEmpty;
        return builder;
      };
      var applyStyle = (self, string) => {
        if (self.level <= 0 || !string) {
          return self._isEmpty ? "" : string;
        }
        let styler = self._styler;
        if (styler === void 0) {
          return string;
        }
        const { openAll, closeAll } = styler;
        if (string.indexOf("\x1B") !== -1) {
          while (styler !== void 0) {
            string = stringReplaceAll(string, styler.close, styler.open);
            styler = styler.parent;
          }
        }
        const lfIndex = string.indexOf("\n");
        if (lfIndex !== -1) {
          string = stringEncaseCRLFWithFirstIndex(string, closeAll, openAll, lfIndex);
        }
        return openAll + string + closeAll;
      };
      var template;
      var chalkTag = (chalk2, ...strings) => {
        const [firstString] = strings;
        if (!isArray(firstString) || !isArray(firstString.raw)) {
          return strings.join(" ");
        }
        const arguments_ = strings.slice(1);
        const parts = [firstString.raw[0]];
        for (let i = 1; i < firstString.length; i++) {
          parts.push(
            String(arguments_[i - 1]).replace(/[{}\\]/g, "\\$&"),
            String(firstString.raw[i])
          );
        }
        if (template === void 0) {
          template = require_templates();
        }
        return template(chalk2, parts.join(""));
      };
      Object.defineProperties(Chalk.prototype, styles);
      var chalk = Chalk();
      chalk.supportsColor = stdoutColor;
      chalk.stderr = Chalk({ level: stderrColor ? stderrColor.level : 0 });
      chalk.stderr.supportsColor = stderrColor;
      module.exports = chalk;
    }
  });

  // tests/data/plugin_matchers/node_modules/@jest/get-type/build/index.js
  var require_build2 = __commonJS({
    "tests/data/plugin_matchers/node_modules/@jest/get-type/build/index.js"(exports, module) {
      /*!
       * /**
       *  * Copyright (c) Meta Platforms, Inc. and affiliates.
       *  *
       *  * This source code is licensed under the MIT license found in the
       *  * LICENSE file in the root directory of this source tree.
       *  * /
       */
      (() => {
        "use strict";
        let __webpack_exports__ = {};
        (() => {
          let exports2 = __webpack_exports__;
          Object.defineProperty(exports2, "__esModule", {
            value: true
          });
          exports2.getType = getType;
          exports2.isPrimitive = void 0;
          function getType(value) {
            if (value === void 0) {
              return "undefined";
            } else if (value === null) {
              return "null";
            } else if (Array.isArray(value)) {
              return "array";
            } else if (typeof value === "boolean") {
              return "boolean";
            } else if (typeof value === "function") {
              return "function";
            } else if (typeof value === "number") {
              return "number";
            } else if (typeof value === "string") {
              return "string";
            } else if (typeof value === "bigint") {
              return "bigint";
            } else if (typeof value === "object") {
              if (value.constructor === RegExp) {
                return "regexp";
              } else if (value.constructor === Map) {
                return "map";
              } else if (value.constructor === Set) {
                return "set";
              } else if (value.constructor === Date) {
                return "date";
              }
              return "object";
            } else if (typeof value === "symbol") {
              return "symbol";
            }
            throw new Error(`value of unknown type: ${value}`);
          }
          const isPrimitive = (value) => Object(value) !== value;
          exports2.isPrimitive = isPrimitive;
        })();
        module.exports = __webpack_exports__;
      })();
    }
  });

  // tests/data/plugin_matchers/node_modules/@jest/react-is-18/cjs/react-is.development.js
  var require_react_is_development = __commonJS({
    "tests/data/plugin_matchers/node_modules/@jest/react-is-18/cjs/react-is.development.js"(exports) {
      "use strict";
      /**
       * @license React
       * react-is.development.js
       *
       * Copyright (c) Facebook, Inc. and its affiliates.
       *
       * This source code is licensed under the MIT license found in the
       * LICENSE file in the root directory of this source tree.
       */
      if (true) {
        (function() {
          "use strict";
          var REACT_ELEMENT_TYPE = /* @__PURE__ */ Symbol.for("react.element");
          var REACT_PORTAL_TYPE = /* @__PURE__ */ Symbol.for("react.portal");
          var REACT_FRAGMENT_TYPE = /* @__PURE__ */ Symbol.for("react.fragment");
          var REACT_STRICT_MODE_TYPE = /* @__PURE__ */ Symbol.for("react.strict_mode");
          var REACT_PROFILER_TYPE = /* @__PURE__ */ Symbol.for("react.profiler");
          var REACT_PROVIDER_TYPE = /* @__PURE__ */ Symbol.for("react.provider");
          var REACT_CONTEXT_TYPE = /* @__PURE__ */ Symbol.for("react.context");
          var REACT_SERVER_CONTEXT_TYPE = /* @__PURE__ */ Symbol.for("react.server_context");
          var REACT_FORWARD_REF_TYPE = /* @__PURE__ */ Symbol.for("react.forward_ref");
          var REACT_SUSPENSE_TYPE = /* @__PURE__ */ Symbol.for("react.suspense");
          var REACT_SUSPENSE_LIST_TYPE = /* @__PURE__ */ Symbol.for("react.suspense_list");
          var REACT_MEMO_TYPE = /* @__PURE__ */ Symbol.for("react.memo");
          var REACT_LAZY_TYPE = /* @__PURE__ */ Symbol.for("react.lazy");
          var REACT_OFFSCREEN_TYPE = /* @__PURE__ */ Symbol.for("react.offscreen");
          var enableScopeAPI = false;
          var enableCacheElement = false;
          var enableTransitionTracing = false;
          var enableLegacyHidden = false;
          var enableDebugTracing = false;
          var REACT_MODULE_REFERENCE;
          {
            REACT_MODULE_REFERENCE = /* @__PURE__ */ Symbol.for("react.module.reference");
          }
          function isValidElementType(type) {
            if (typeof type === "string" || typeof type === "function") {
              return true;
            }
            if (type === REACT_FRAGMENT_TYPE || type === REACT_PROFILER_TYPE || enableDebugTracing || type === REACT_STRICT_MODE_TYPE || type === REACT_SUSPENSE_TYPE || type === REACT_SUSPENSE_LIST_TYPE || enableLegacyHidden || type === REACT_OFFSCREEN_TYPE || enableScopeAPI || enableCacheElement || enableTransitionTracing) {
              return true;
            }
            if (typeof type === "object" && type !== null) {
              if (type.$$typeof === REACT_LAZY_TYPE || type.$$typeof === REACT_MEMO_TYPE || type.$$typeof === REACT_PROVIDER_TYPE || type.$$typeof === REACT_CONTEXT_TYPE || type.$$typeof === REACT_FORWARD_REF_TYPE || // This needs to include all possible module reference object
              // types supported by any Flight configuration anywhere since
              // we don't know which Flight build this will end up being used
              // with.
              type.$$typeof === REACT_MODULE_REFERENCE || type.getModuleId !== void 0) {
                return true;
              }
            }
            return false;
          }
          function typeOf(object) {
            if (typeof object === "object" && object !== null) {
              var $$typeof = object.$$typeof;
              switch ($$typeof) {
                case REACT_ELEMENT_TYPE:
                  var type = object.type;
                  switch (type) {
                    case REACT_FRAGMENT_TYPE:
                    case REACT_PROFILER_TYPE:
                    case REACT_STRICT_MODE_TYPE:
                    case REACT_SUSPENSE_TYPE:
                    case REACT_SUSPENSE_LIST_TYPE:
                      return type;
                    default:
                      var $$typeofType = type && type.$$typeof;
                      switch ($$typeofType) {
                        case REACT_SERVER_CONTEXT_TYPE:
                        case REACT_CONTEXT_TYPE:
                        case REACT_FORWARD_REF_TYPE:
                        case REACT_LAZY_TYPE:
                        case REACT_MEMO_TYPE:
                        case REACT_PROVIDER_TYPE:
                          return $$typeofType;
                        default:
                          return $$typeof;
                      }
                  }
                case REACT_PORTAL_TYPE:
                  return $$typeof;
              }
            }
            return void 0;
          }
          var ContextConsumer = REACT_CONTEXT_TYPE;
          var ContextProvider = REACT_PROVIDER_TYPE;
          var Element = REACT_ELEMENT_TYPE;
          var ForwardRef = REACT_FORWARD_REF_TYPE;
          var Fragment = REACT_FRAGMENT_TYPE;
          var Lazy = REACT_LAZY_TYPE;
          var Memo = REACT_MEMO_TYPE;
          var Portal = REACT_PORTAL_TYPE;
          var Profiler = REACT_PROFILER_TYPE;
          var StrictMode = REACT_STRICT_MODE_TYPE;
          var Suspense = REACT_SUSPENSE_TYPE;
          var SuspenseList = REACT_SUSPENSE_LIST_TYPE;
          var hasWarnedAboutDeprecatedIsAsyncMode = false;
          var hasWarnedAboutDeprecatedIsConcurrentMode = false;
          function isAsyncMode(object) {
            {
              if (!hasWarnedAboutDeprecatedIsAsyncMode) {
                hasWarnedAboutDeprecatedIsAsyncMode = true;
                console["warn"]("The ReactIs.isAsyncMode() alias has been deprecated, and will be removed in React 18+.");
              }
            }
            return false;
          }
          function isConcurrentMode(object) {
            {
              if (!hasWarnedAboutDeprecatedIsConcurrentMode) {
                hasWarnedAboutDeprecatedIsConcurrentMode = true;
                console["warn"]("The ReactIs.isConcurrentMode() alias has been deprecated, and will be removed in React 18+.");
              }
            }
            return false;
          }
          function isContextConsumer(object) {
            return typeOf(object) === REACT_CONTEXT_TYPE;
          }
          function isContextProvider(object) {
            return typeOf(object) === REACT_PROVIDER_TYPE;
          }
          function isElement(object) {
            return typeof object === "object" && object !== null && object.$$typeof === REACT_ELEMENT_TYPE;
          }
          function isForwardRef(object) {
            return typeOf(object) === REACT_FORWARD_REF_TYPE;
          }
          function isFragment(object) {
            return typeOf(object) === REACT_FRAGMENT_TYPE;
          }
          function isLazy(object) {
            return typeOf(object) === REACT_LAZY_TYPE;
          }
          function isMemo(object) {
            return typeOf(object) === REACT_MEMO_TYPE;
          }
          function isPortal(object) {
            return typeOf(object) === REACT_PORTAL_TYPE;
          }
          function isProfiler(object) {
            return typeOf(object) === REACT_PROFILER_TYPE;
          }
          function isStrictMode(object) {
            return typeOf(object) === REACT_STRICT_MODE_TYPE;
          }
          function isSuspense(object) {
            return typeOf(object) === REACT_SUSPENSE_TYPE;
          }
          function isSuspenseList(object) {
            return typeOf(object) === REACT_SUSPENSE_LIST_TYPE;
          }
          exports.ContextConsumer = ContextConsumer;
          exports.ContextProvider = ContextProvider;
          exports.Element = Element;
          exports.ForwardRef = ForwardRef;
          exports.Fragment = Fragment;
          exports.Lazy = Lazy;
          exports.Memo = Memo;
          exports.Portal = Portal;
          exports.Profiler = Profiler;
          exports.StrictMode = StrictMode;
          exports.Suspense = Suspense;
          exports.SuspenseList = SuspenseList;
          exports.isAsyncMode = isAsyncMode;
          exports.isConcurrentMode = isConcurrentMode;
          exports.isContextConsumer = isContextConsumer;
          exports.isContextProvider = isContextProvider;
          exports.isElement = isElement;
          exports.isForwardRef = isForwardRef;
          exports.isFragment = isFragment;
          exports.isLazy = isLazy;
          exports.isMemo = isMemo;
          exports.isPortal = isPortal;
          exports.isProfiler = isProfiler;
          exports.isStrictMode = isStrictMode;
          exports.isSuspense = isSuspense;
          exports.isSuspenseList = isSuspenseList;
          exports.isValidElementType = isValidElementType;
          exports.typeOf = typeOf;
        })();
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/@jest/react-is-18/index.js
  var require_react_is_18 = __commonJS({
    "tests/data/plugin_matchers/node_modules/@jest/react-is-18/index.js"(exports, module) {
      "use strict";
      if (false) {
        module.exports = null;
      } else {
        module.exports = require_react_is_development();
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/@jest/react-is-19/cjs/react-is.development.js
  var require_react_is_development2 = __commonJS({
    "tests/data/plugin_matchers/node_modules/@jest/react-is-19/cjs/react-is.development.js"(exports) {
      "use strict";
      /**
       * @license React
       * react-is.development.js
       *
       * Copyright (c) Meta Platforms, Inc. and affiliates.
       *
       * This source code is licensed under the MIT license found in the
       * LICENSE file in the root directory of this source tree.
       */
      (function() {
        function typeOf(object) {
          if ("object" === typeof object && null !== object) {
            var $$typeof = object.$$typeof;
            switch ($$typeof) {
              case REACT_ELEMENT_TYPE:
                switch (object = object.type, object) {
                  case REACT_FRAGMENT_TYPE:
                  case REACT_PROFILER_TYPE:
                  case REACT_STRICT_MODE_TYPE:
                  case REACT_SUSPENSE_TYPE:
                  case REACT_SUSPENSE_LIST_TYPE:
                  case REACT_VIEW_TRANSITION_TYPE:
                    return object;
                  default:
                    switch (object = object && object.$$typeof, object) {
                      case REACT_CONTEXT_TYPE:
                      case REACT_FORWARD_REF_TYPE:
                      case REACT_LAZY_TYPE:
                      case REACT_MEMO_TYPE:
                        return object;
                      case REACT_CONSUMER_TYPE:
                        return object;
                      default:
                        return $$typeof;
                    }
                }
              case REACT_PORTAL_TYPE:
                return $$typeof;
            }
          }
        }
        var REACT_ELEMENT_TYPE = /* @__PURE__ */ Symbol.for("react.transitional.element"), REACT_PORTAL_TYPE = /* @__PURE__ */ Symbol.for("react.portal"), REACT_FRAGMENT_TYPE = /* @__PURE__ */ Symbol.for("react.fragment"), REACT_STRICT_MODE_TYPE = /* @__PURE__ */ Symbol.for("react.strict_mode"), REACT_PROFILER_TYPE = /* @__PURE__ */ Symbol.for("react.profiler"), REACT_CONSUMER_TYPE = /* @__PURE__ */ Symbol.for("react.consumer"), REACT_CONTEXT_TYPE = /* @__PURE__ */ Symbol.for("react.context"), REACT_FORWARD_REF_TYPE = /* @__PURE__ */ Symbol.for("react.forward_ref"), REACT_SUSPENSE_TYPE = /* @__PURE__ */ Symbol.for("react.suspense"), REACT_SUSPENSE_LIST_TYPE = /* @__PURE__ */ Symbol.for("react.suspense_list"), REACT_MEMO_TYPE = /* @__PURE__ */ Symbol.for("react.memo"), REACT_LAZY_TYPE = /* @__PURE__ */ Symbol.for("react.lazy"), REACT_VIEW_TRANSITION_TYPE = /* @__PURE__ */ Symbol.for("react.view_transition"), REACT_CLIENT_REFERENCE = /* @__PURE__ */ Symbol.for("react.client.reference");
        exports.ContextConsumer = REACT_CONSUMER_TYPE;
        exports.ContextProvider = REACT_CONTEXT_TYPE;
        exports.Element = REACT_ELEMENT_TYPE;
        exports.ForwardRef = REACT_FORWARD_REF_TYPE;
        exports.Fragment = REACT_FRAGMENT_TYPE;
        exports.Lazy = REACT_LAZY_TYPE;
        exports.Memo = REACT_MEMO_TYPE;
        exports.Portal = REACT_PORTAL_TYPE;
        exports.Profiler = REACT_PROFILER_TYPE;
        exports.StrictMode = REACT_STRICT_MODE_TYPE;
        exports.Suspense = REACT_SUSPENSE_TYPE;
        exports.SuspenseList = REACT_SUSPENSE_LIST_TYPE;
        exports.isContextConsumer = function(object) {
          return typeOf(object) === REACT_CONSUMER_TYPE;
        };
        exports.isContextProvider = function(object) {
          return typeOf(object) === REACT_CONTEXT_TYPE;
        };
        exports.isElement = function(object) {
          return "object" === typeof object && null !== object && object.$$typeof === REACT_ELEMENT_TYPE;
        };
        exports.isForwardRef = function(object) {
          return typeOf(object) === REACT_FORWARD_REF_TYPE;
        };
        exports.isFragment = function(object) {
          return typeOf(object) === REACT_FRAGMENT_TYPE;
        };
        exports.isLazy = function(object) {
          return typeOf(object) === REACT_LAZY_TYPE;
        };
        exports.isMemo = function(object) {
          return typeOf(object) === REACT_MEMO_TYPE;
        };
        exports.isPortal = function(object) {
          return typeOf(object) === REACT_PORTAL_TYPE;
        };
        exports.isProfiler = function(object) {
          return typeOf(object) === REACT_PROFILER_TYPE;
        };
        exports.isStrictMode = function(object) {
          return typeOf(object) === REACT_STRICT_MODE_TYPE;
        };
        exports.isSuspense = function(object) {
          return typeOf(object) === REACT_SUSPENSE_TYPE;
        };
        exports.isSuspenseList = function(object) {
          return typeOf(object) === REACT_SUSPENSE_LIST_TYPE;
        };
        exports.isValidElementType = function(type) {
          return "string" === typeof type || "function" === typeof type || type === REACT_FRAGMENT_TYPE || type === REACT_PROFILER_TYPE || type === REACT_STRICT_MODE_TYPE || type === REACT_SUSPENSE_TYPE || type === REACT_SUSPENSE_LIST_TYPE || type === REACT_VIEW_TRANSITION_TYPE || "object" === typeof type && null !== type && (type.$$typeof === REACT_LAZY_TYPE || type.$$typeof === REACT_MEMO_TYPE || type.$$typeof === REACT_CONTEXT_TYPE || type.$$typeof === REACT_CONSUMER_TYPE || type.$$typeof === REACT_FORWARD_REF_TYPE || type.$$typeof === REACT_CLIENT_REFERENCE || void 0 !== type.getModuleId) ? true : false;
        };
        exports.typeOf = typeOf;
      })();
    }
  });

  // tests/data/plugin_matchers/node_modules/@jest/react-is-19/index.js
  var require_react_is_19 = __commonJS({
    "tests/data/plugin_matchers/node_modules/@jest/react-is-19/index.js"(exports, module) {
      "use strict";
      if (false) {
        module.exports = null;
      } else {
        module.exports = require_react_is_development2();
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-diff/node_modules/ansi-styles/index.js
  var require_ansi_styles2 = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-diff/node_modules/ansi-styles/index.js"(exports, module) {
      "use strict";
      var ANSI_BACKGROUND_OFFSET = 10;
      var wrapAnsi256 = (offset = 0) => (code) => `\x1B[${38 + offset};5;${code}m`;
      var wrapAnsi16m = (offset = 0) => (red, green, blue) => `\x1B[${38 + offset};2;${red};${green};${blue}m`;
      function assembleStyles() {
        const codes = /* @__PURE__ */ new Map();
        const styles = {
          modifier: {
            reset: [0, 0],
            // 21 isn't widely supported and 22 does the same thing
            bold: [1, 22],
            dim: [2, 22],
            italic: [3, 23],
            underline: [4, 24],
            overline: [53, 55],
            inverse: [7, 27],
            hidden: [8, 28],
            strikethrough: [9, 29]
          },
          color: {
            black: [30, 39],
            red: [31, 39],
            green: [32, 39],
            yellow: [33, 39],
            blue: [34, 39],
            magenta: [35, 39],
            cyan: [36, 39],
            white: [37, 39],
            // Bright color
            blackBright: [90, 39],
            redBright: [91, 39],
            greenBright: [92, 39],
            yellowBright: [93, 39],
            blueBright: [94, 39],
            magentaBright: [95, 39],
            cyanBright: [96, 39],
            whiteBright: [97, 39]
          },
          bgColor: {
            bgBlack: [40, 49],
            bgRed: [41, 49],
            bgGreen: [42, 49],
            bgYellow: [43, 49],
            bgBlue: [44, 49],
            bgMagenta: [45, 49],
            bgCyan: [46, 49],
            bgWhite: [47, 49],
            // Bright color
            bgBlackBright: [100, 49],
            bgRedBright: [101, 49],
            bgGreenBright: [102, 49],
            bgYellowBright: [103, 49],
            bgBlueBright: [104, 49],
            bgMagentaBright: [105, 49],
            bgCyanBright: [106, 49],
            bgWhiteBright: [107, 49]
          }
        };
        styles.color.gray = styles.color.blackBright;
        styles.bgColor.bgGray = styles.bgColor.bgBlackBright;
        styles.color.grey = styles.color.blackBright;
        styles.bgColor.bgGrey = styles.bgColor.bgBlackBright;
        for (const [groupName, group] of Object.entries(styles)) {
          for (const [styleName, style] of Object.entries(group)) {
            styles[styleName] = {
              open: `\x1B[${style[0]}m`,
              close: `\x1B[${style[1]}m`
            };
            group[styleName] = styles[styleName];
            codes.set(style[0], style[1]);
          }
          Object.defineProperty(styles, groupName, {
            value: group,
            enumerable: false
          });
        }
        Object.defineProperty(styles, "codes", {
          value: codes,
          enumerable: false
        });
        styles.color.close = "\x1B[39m";
        styles.bgColor.close = "\x1B[49m";
        styles.color.ansi256 = wrapAnsi256();
        styles.color.ansi16m = wrapAnsi16m();
        styles.bgColor.ansi256 = wrapAnsi256(ANSI_BACKGROUND_OFFSET);
        styles.bgColor.ansi16m = wrapAnsi16m(ANSI_BACKGROUND_OFFSET);
        Object.defineProperties(styles, {
          rgbToAnsi256: {
            value: (red, green, blue) => {
              if (red === green && green === blue) {
                if (red < 8) {
                  return 16;
                }
                if (red > 248) {
                  return 231;
                }
                return Math.round((red - 8) / 247 * 24) + 232;
              }
              return 16 + 36 * Math.round(red / 255 * 5) + 6 * Math.round(green / 255 * 5) + Math.round(blue / 255 * 5);
            },
            enumerable: false
          },
          hexToRgb: {
            value: (hex) => {
              const matches = /(?<colorString>[a-f\d]{6}|[a-f\d]{3})/i.exec(hex.toString(16));
              if (!matches) {
                return [0, 0, 0];
              }
              let { colorString } = matches.groups;
              if (colorString.length === 3) {
                colorString = colorString.split("").map((character) => character + character).join("");
              }
              const integer = Number.parseInt(colorString, 16);
              return [
                integer >> 16 & 255,
                integer >> 8 & 255,
                integer & 255
              ];
            },
            enumerable: false
          },
          hexToAnsi256: {
            value: (hex) => styles.rgbToAnsi256(...styles.hexToRgb(hex)),
            enumerable: false
          }
        });
        return styles;
      }
      Object.defineProperty(module, "exports", {
        enumerable: true,
        get: assembleStyles
      });
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-diff/node_modules/pretty-format/build/index.js
  var require_build3 = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-diff/node_modules/pretty-format/build/index.js"(exports, module) {
      /*!
       * /**
       *  * Copyright (c) Meta Platforms, Inc. and affiliates.
       *  *
       *  * This source code is licensed under the MIT license found in the
       *  * LICENSE file in the root directory of this source tree.
       *  * /
       */
      (() => {
        "use strict";
        var __webpack_modules__ = {
          /***/
          "./src/collections.ts"(__unused_webpack_module, exports2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.printIteratorEntries = printIteratorEntries;
            exports2.printIteratorValues = printIteratorValues;
            exports2.printListItems = printListItems;
            exports2.printObjectProperties = printObjectProperties;
            const getKeysOfEnumerableProperties = (object, compareKeys) => {
              const rawKeys = Object.keys(object);
              const keys = compareKeys === null ? rawKeys : rawKeys.sort(compareKeys);
              if (Object.getOwnPropertySymbols) {
                for (const symbol of Object.getOwnPropertySymbols(object)) {
                  if (Object.getOwnPropertyDescriptor(object, symbol).enumerable) {
                    keys.push(symbol);
                  }
                }
              }
              return keys;
            };
            function printIteratorEntries(iterator, config, indentation, depth, refs, printer, separator = ": ") {
              let result = "";
              let width = 0;
              let current = iterator.next();
              if (!current.done) {
                result += config.spacingOuter;
                const indentationNext = indentation + config.indent;
                while (!current.done) {
                  result += indentationNext;
                  if (width++ === config.maxWidth) {
                    result += "\u2026";
                    break;
                  }
                  const name = printer(current.value[0], config, indentationNext, depth, refs);
                  const value = printer(current.value[1], config, indentationNext, depth, refs);
                  result += name + separator + value;
                  current = iterator.next();
                  if (!current.done) {
                    result += `,${config.spacingInner}`;
                  } else if (!config.min) {
                    result += ",";
                  }
                }
                result += config.spacingOuter + indentation;
              }
              return result;
            }
            function printIteratorValues(iterator, config, indentation, depth, refs, printer) {
              let result = "";
              let width = 0;
              let current = iterator.next();
              if (!current.done) {
                result += config.spacingOuter;
                const indentationNext = indentation + config.indent;
                while (!current.done) {
                  result += indentationNext;
                  if (width++ === config.maxWidth) {
                    result += "\u2026";
                    break;
                  }
                  result += printer(current.value, config, indentationNext, depth, refs);
                  current = iterator.next();
                  if (!current.done) {
                    result += `,${config.spacingInner}`;
                  } else if (!config.min) {
                    result += ",";
                  }
                }
                result += config.spacingOuter + indentation;
              }
              return result;
            }
            function printListItems(list, config, indentation, depth, refs, printer) {
              let result = "";
              list = list instanceof ArrayBuffer ? new DataView(list) : list;
              const isDataView = (l) => l instanceof DataView;
              const length = isDataView(list) ? list.byteLength : list.length;
              if (length > 0) {
                result += config.spacingOuter;
                const indentationNext = indentation + config.indent;
                for (let i = 0; i < length; i++) {
                  result += indentationNext;
                  if (i === config.maxWidth) {
                    result += "\u2026";
                    break;
                  }
                  if (isDataView(list) || i in list) {
                    result += printer(isDataView(list) ? list.getInt8(i) : list[i], config, indentationNext, depth, refs);
                  }
                  if (i < length - 1) {
                    result += `,${config.spacingInner}`;
                  } else if (!config.min) {
                    result += ",";
                  }
                }
                result += config.spacingOuter + indentation;
              }
              return result;
            }
            function printObjectProperties(val, config, indentation, depth, refs, printer) {
              let result = "";
              const keys = getKeysOfEnumerableProperties(val, config.compareKeys);
              if (keys.length > 0) {
                result += config.spacingOuter;
                const indentationNext = indentation + config.indent;
                for (let i = 0; i < keys.length; i++) {
                  const key = keys[i];
                  const name = printer(key, config, indentationNext, depth, refs);
                  const value = printer(val[key], config, indentationNext, depth, refs);
                  result += `${indentationNext + name}: ${value}`;
                  if (i < keys.length - 1) {
                    result += `,${config.spacingInner}`;
                  } else if (!config.min) {
                    result += ",";
                  }
                }
                result += config.spacingOuter + indentation;
              }
              return result;
            }
          },
          /***/
          "./src/plugins/AsymmetricMatcher.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.test = exports2.serialize = exports2["default"] = void 0;
            var _collections = __webpack_require__2("./src/collections.ts");
            var Symbol2 = globalThis["jest-symbol-do-not-touch"] || globalThis.Symbol;
            const asymmetricMatcher = typeof Symbol2 === "function" && Symbol2.for ? Symbol2.for("jest.asymmetricMatcher") : 1267621;
            const SPACE = " ";
            const serialize = (val, config, indentation, depth, refs, printer) => {
              const stringedValue = val.toString();
              if (stringedValue === "ArrayContaining" || stringedValue === "ArrayNotContaining") {
                if (++depth > config.maxDepth) {
                  return `[${stringedValue}]`;
                }
                return `${stringedValue + SPACE}[${(0, _collections.printListItems)(val.sample, config, indentation, depth, refs, printer)}]`;
              }
              if (stringedValue === "ObjectContaining" || stringedValue === "ObjectNotContaining") {
                if (++depth > config.maxDepth) {
                  return `[${stringedValue}]`;
                }
                return `${stringedValue + SPACE}{${(0, _collections.printObjectProperties)(val.sample, config, indentation, depth, refs, printer)}}`;
              }
              if (stringedValue === "StringMatching" || stringedValue === "StringNotMatching") {
                return stringedValue + SPACE + printer(val.sample, config, indentation, depth, refs);
              }
              if (stringedValue === "StringContaining" || stringedValue === "StringNotContaining") {
                return stringedValue + SPACE + printer(val.sample, config, indentation, depth, refs);
              }
              if (stringedValue === "ArrayOf" || stringedValue === "NotArrayOf") {
                if (++depth > config.maxDepth) {
                  return `[${stringedValue}]`;
                }
                return `${stringedValue + SPACE}${printer(val.sample, config, indentation, depth, refs)}`;
              }
              if (typeof val.toAsymmetricMatcher !== "function") {
                throw new TypeError(`Asymmetric matcher ${val.constructor.name} does not implement toAsymmetricMatcher()`);
              }
              return val.toAsymmetricMatcher();
            };
            exports2.serialize = serialize;
            const test = (val) => val && val.$$typeof === asymmetricMatcher;
            exports2.test = test;
            const plugin = {
              serialize,
              test
            };
            var _default = exports2["default"] = plugin;
          },
          /***/
          "./src/plugins/DOMCollection.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.test = exports2.serialize = exports2["default"] = void 0;
            var _collections = __webpack_require__2("./src/collections.ts");
            const SPACE = " ";
            const OBJECT_NAMES = /* @__PURE__ */ new Set(["DOMStringMap", "NamedNodeMap"]);
            const ARRAY_REGEXP = /^(HTML\w*Collection|NodeList)$/;
            const testName = (name) => OBJECT_NAMES.has(name) || ARRAY_REGEXP.test(name);
            const test = (val) => val && val.constructor && !!val.constructor.name && testName(val.constructor.name);
            exports2.test = test;
            const isNamedNodeMap = (collection) => collection.constructor.name === "NamedNodeMap";
            const serialize = (collection, config, indentation, depth, refs, printer) => {
              const name = collection.constructor.name;
              if (++depth > config.maxDepth) {
                return `[${name}]`;
              }
              return (config.min ? "" : name + SPACE) + (OBJECT_NAMES.has(name) ? `{${(0, _collections.printObjectProperties)(isNamedNodeMap(collection) ? [...collection].reduce((props, attribute) => {
                props[attribute.name] = attribute.value;
                return props;
              }, {}) : {
                ...collection
              }, config, indentation, depth, refs, printer)}}` : `[${(0, _collections.printListItems)([...collection], config, indentation, depth, refs, printer)}]`);
            };
            exports2.serialize = serialize;
            const plugin = {
              serialize,
              test
            };
            var _default = exports2["default"] = plugin;
          },
          /***/
          "./src/plugins/DOMElement.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.test = exports2.serialize = exports2["default"] = void 0;
            var _markup = __webpack_require__2("./src/plugins/lib/markup.ts");
            const ELEMENT_NODE = 1;
            const TEXT_NODE = 3;
            const COMMENT_NODE = 8;
            const FRAGMENT_NODE = 11;
            const ELEMENT_REGEXP = /^((HTML|SVG)\w*)?Element$/;
            const testHasAttribute = (val) => {
              try {
                return typeof val.hasAttribute === "function" && val.hasAttribute("is");
              } catch {
                return false;
              }
            };
            const isCustomElement = (val) => {
              const tagName = val?.tagName;
              return typeof tagName === "string" && tagName.includes("-") || testHasAttribute(val);
            };
            const testNode = (val) => {
              const constructorName = val.constructor.name;
              const {
                nodeType
              } = val;
              return nodeType === ELEMENT_NODE && (ELEMENT_REGEXP.test(constructorName) || isCustomElement(val)) || nodeType === TEXT_NODE && constructorName === "Text" || nodeType === COMMENT_NODE && constructorName === "Comment" || nodeType === FRAGMENT_NODE && constructorName === "DocumentFragment";
            };
            const test = (val) => (val?.constructor?.name || isCustomElement(val)) && testNode(val);
            exports2.test = test;
            function nodeIsText(node) {
              return node.nodeType === TEXT_NODE;
            }
            function nodeIsComment(node) {
              return node.nodeType === COMMENT_NODE;
            }
            function nodeIsFragment(node) {
              return node.nodeType === FRAGMENT_NODE;
            }
            const serialize = (node, config, indentation, depth, refs, printer) => {
              if (nodeIsText(node)) {
                return (0, _markup.printText)(node.data, config);
              }
              if (nodeIsComment(node)) {
                return (0, _markup.printComment)(node.data, config);
              }
              const type = nodeIsFragment(node) ? "DocumentFragment" : node.tagName.toLowerCase();
              if (++depth > config.maxDepth) {
                return (0, _markup.printElementAsLeaf)(type, config);
              }
              return (0, _markup.printElement)(type, (0, _markup.printProps)(nodeIsFragment(node) ? [] : Array.from(node.attributes, (attr) => attr.name).sort(), nodeIsFragment(node) ? {} : [...node.attributes].reduce((props, attribute) => {
                props[attribute.name] = attribute.value;
                return props;
              }, {}), config, indentation + config.indent, depth, refs, printer), (0, _markup.printChildren)(Array.prototype.slice.call(node.childNodes || node.children), config, indentation + config.indent, depth, refs, printer), config, indentation);
            };
            exports2.serialize = serialize;
            const plugin = {
              serialize,
              test
            };
            var _default = exports2["default"] = plugin;
          },
          /***/
          "./src/plugins/Immutable.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.test = exports2.serialize = exports2["default"] = void 0;
            var _collections = __webpack_require__2("./src/collections.ts");
            const IS_ITERABLE_SENTINEL = "@@__IMMUTABLE_ITERABLE__@@";
            const IS_LIST_SENTINEL = "@@__IMMUTABLE_LIST__@@";
            const IS_KEYED_SENTINEL = "@@__IMMUTABLE_KEYED__@@";
            const IS_MAP_SENTINEL = "@@__IMMUTABLE_MAP__@@";
            const IS_ORDERED_SENTINEL = "@@__IMMUTABLE_ORDERED__@@";
            const IS_RECORD_SENTINEL = "@@__IMMUTABLE_RECORD__@@";
            const IS_SEQ_SENTINEL = "@@__IMMUTABLE_SEQ__@@";
            const IS_SET_SENTINEL = "@@__IMMUTABLE_SET__@@";
            const IS_STACK_SENTINEL = "@@__IMMUTABLE_STACK__@@";
            const getImmutableName = (name) => `Immutable.${name}`;
            const printAsLeaf = (name) => `[${name}]`;
            const SPACE = " ";
            const LAZY = "\u2026";
            const printImmutableEntries = (val, config, indentation, depth, refs, printer, type) => ++depth > config.maxDepth ? printAsLeaf(getImmutableName(type)) : `${getImmutableName(type) + SPACE}{${(0, _collections.printIteratorEntries)(val.entries(), config, indentation, depth, refs, printer)}}`;
            function getRecordEntries(val) {
              let i = 0;
              return {
                next() {
                  if (i < val._keys.length) {
                    const key = val._keys[i++];
                    return {
                      done: false,
                      value: [key, val.get(key)]
                    };
                  }
                  return {
                    done: true,
                    value: void 0
                  };
                }
              };
            }
            const printImmutableRecord = (val, config, indentation, depth, refs, printer) => {
              const name = getImmutableName(val._name || "Record");
              return ++depth > config.maxDepth ? printAsLeaf(name) : `${name + SPACE}{${(0, _collections.printIteratorEntries)(getRecordEntries(val), config, indentation, depth, refs, printer)}}`;
            };
            const printImmutableSeq = (val, config, indentation, depth, refs, printer) => {
              const name = getImmutableName("Seq");
              if (++depth > config.maxDepth) {
                return printAsLeaf(name);
              }
              if (val[IS_KEYED_SENTINEL]) {
                return `${name + SPACE}{${// from Immutable collection of entries or from ECMAScript object
                val._iter || val._object ? (0, _collections.printIteratorEntries)(val.entries(), config, indentation, depth, refs, printer) : LAZY}}`;
              }
              return `${name + SPACE}[${val._iter || // from Immutable collection of values
              val._array || // from ECMAScript array
              val._collection || // from ECMAScript collection in immutable v4
              val._iterable ? (0, _collections.printIteratorValues)(val.values(), config, indentation, depth, refs, printer) : LAZY}]`;
            };
            const printImmutableValues = (val, config, indentation, depth, refs, printer, type) => ++depth > config.maxDepth ? printAsLeaf(getImmutableName(type)) : `${getImmutableName(type) + SPACE}[${(0, _collections.printIteratorValues)(val.values(), config, indentation, depth, refs, printer)}]`;
            const serialize = (val, config, indentation, depth, refs, printer) => {
              if (val[IS_MAP_SENTINEL]) {
                return printImmutableEntries(val, config, indentation, depth, refs, printer, val[IS_ORDERED_SENTINEL] ? "OrderedMap" : "Map");
              }
              if (val[IS_LIST_SENTINEL]) {
                return printImmutableValues(val, config, indentation, depth, refs, printer, "List");
              }
              if (val[IS_SET_SENTINEL]) {
                return printImmutableValues(val, config, indentation, depth, refs, printer, val[IS_ORDERED_SENTINEL] ? "OrderedSet" : "Set");
              }
              if (val[IS_STACK_SENTINEL]) {
                return printImmutableValues(val, config, indentation, depth, refs, printer, "Stack");
              }
              if (val[IS_SEQ_SENTINEL]) {
                return printImmutableSeq(val, config, indentation, depth, refs, printer);
              }
              return printImmutableRecord(val, config, indentation, depth, refs, printer);
            };
            exports2.serialize = serialize;
            const test = (val) => val && (val[IS_ITERABLE_SENTINEL] === true || val[IS_RECORD_SENTINEL] === true);
            exports2.test = test;
            const plugin = {
              serialize,
              test
            };
            var _default = exports2["default"] = plugin;
          },
          /***/
          "./src/plugins/ReactElement.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.test = exports2.serialize = exports2["default"] = void 0;
            var ReactIs18 = _interopRequireWildcard(require_react_is_18());
            var ReactIs19 = _interopRequireWildcard(require_react_is_19());
            var _markup = __webpack_require__2("./src/plugins/lib/markup.ts");
            function _interopRequireWildcard(e, t) {
              if ("function" == typeof WeakMap) var r = /* @__PURE__ */ new WeakMap(), n = /* @__PURE__ */ new WeakMap();
              return (_interopRequireWildcard = function(e2, t2) {
                if (!t2 && e2 && e2.__esModule) return e2;
                var o, i, f = { __proto__: null, default: e2 };
                if (null === e2 || "object" != typeof e2 && "function" != typeof e2) return f;
                if (o = t2 ? n : r) {
                  if (o.has(e2)) return o.get(e2);
                  o.set(e2, f);
                }
                for (const t3 in e2) "default" !== t3 && {}.hasOwnProperty.call(e2, t3) && ((i = (o = Object.defineProperty) && Object.getOwnPropertyDescriptor(e2, t3)) && (i.get || i.set) ? o(f, t3, i) : f[t3] = e2[t3]);
                return f;
              })(e, t);
            }
            const isElement = (val) => ReactIs18.isElement(val) || ReactIs19.isElement(val);
            const isFragment = (val) => ReactIs18.isFragment(val) || ReactIs19.isFragment(val);
            const isSuspense = (val) => ReactIs18.isSuspense(val) || ReactIs19.isSuspense(val);
            const isContextProvider = (val) => ReactIs18.isContextProvider(val) || ReactIs19.isContextProvider(val);
            const isContextConsumer = (val) => ReactIs18.isContextConsumer(val) || ReactIs19.isContextConsumer(val);
            const isForwardRef = (val) => ReactIs18.isForwardRef(val) || ReactIs19.isForwardRef(val);
            const isMemo = (val) => ReactIs18.isMemo(val) || ReactIs19.isMemo(val);
            const getChildren = (arg, children = []) => {
              if (Array.isArray(arg)) {
                for (const item of arg) {
                  getChildren(item, children);
                }
              } else if (arg != null && arg !== false && arg !== "") {
                children.push(arg);
              }
              return children;
            };
            const getType = (element) => {
              const type = element.type;
              if (typeof type === "string") {
                return type;
              }
              if (typeof type === "function") {
                return type.displayName || type.name || "Unknown";
              }
              if (isFragment(element)) {
                return "React.Fragment";
              }
              if (isSuspense(element)) {
                return "React.Suspense";
              }
              if (typeof type === "object" && type !== null) {
                if (isContextProvider(element)) {
                  return "Context.Provider";
                }
                if (isContextConsumer(element)) {
                  return "Context.Consumer";
                }
                if (isForwardRef(element)) {
                  if (type.displayName) {
                    return type.displayName;
                  }
                  const functionName = type.render.displayName || type.render.name || "";
                  return functionName === "" ? "ForwardRef" : `ForwardRef(${functionName})`;
                }
                if (isMemo(element)) {
                  const functionName = type.displayName || type.type.displayName || type.type.name || "";
                  return functionName === "" ? "Memo" : `Memo(${functionName})`;
                }
              }
              return "UNDEFINED";
            };
            const getPropKeys = (element) => {
              const {
                props
              } = element;
              return Object.keys(props).filter((key) => key !== "children" && props[key] !== void 0).sort();
            };
            const serialize = (element, config, indentation, depth, refs, printer) => ++depth > config.maxDepth ? (0, _markup.printElementAsLeaf)(getType(element), config) : (0, _markup.printElement)(getType(element), (0, _markup.printProps)(getPropKeys(element), element.props, config, indentation + config.indent, depth, refs, printer), (0, _markup.printChildren)(getChildren(element.props.children), config, indentation + config.indent, depth, refs, printer), config, indentation);
            exports2.serialize = serialize;
            const test = (val) => val != null && isElement(val);
            exports2.test = test;
            const plugin = {
              serialize,
              test
            };
            var _default = exports2["default"] = plugin;
          },
          /***/
          "./src/plugins/ReactTestComponent.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.test = exports2.serialize = exports2["default"] = void 0;
            var _markup = __webpack_require__2("./src/plugins/lib/markup.ts");
            var Symbol2 = globalThis["jest-symbol-do-not-touch"] || globalThis.Symbol;
            const testSymbol = typeof Symbol2 === "function" && Symbol2.for ? Symbol2.for("react.test.json") : 245830487;
            const getPropKeys = (object) => {
              const {
                props
              } = object;
              return props ? Object.keys(props).filter((key) => props[key] !== void 0).sort() : [];
            };
            const serialize = (object, config, indentation, depth, refs, printer) => ++depth > config.maxDepth ? (0, _markup.printElementAsLeaf)(object.type, config) : (0, _markup.printElement)(object.type, object.props ? (0, _markup.printProps)(getPropKeys(object), object.props, config, indentation + config.indent, depth, refs, printer) : "", object.children ? (0, _markup.printChildren)(object.children, config, indentation + config.indent, depth, refs, printer) : "", config, indentation);
            exports2.serialize = serialize;
            const test = (val) => val && val.$$typeof === testSymbol;
            exports2.test = test;
            const plugin = {
              serialize,
              test
            };
            var _default = exports2["default"] = plugin;
          },
          /***/
          "./src/plugins/lib/escapeHTML.ts"(__unused_webpack_module, exports2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2["default"] = escapeHTML;
            function escapeHTML(str) {
              return str.replaceAll("<", "&lt;").replaceAll(">", "&gt;");
            }
          },
          /***/
          "./src/plugins/lib/markup.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.printText = exports2.printProps = exports2.printElementAsLeaf = exports2.printElement = exports2.printComment = exports2.printChildren = void 0;
            var _escapeHTML = _interopRequireDefault(__webpack_require__2("./src/plugins/lib/escapeHTML.ts"));
            function _interopRequireDefault(e) {
              return e && e.__esModule ? e : { default: e };
            }
            const printProps = (keys, props, config, indentation, depth, refs, printer) => {
              const indentationNext = indentation + config.indent;
              const colors = config.colors;
              return keys.map((key) => {
                const value = props[key];
                let printed = printer(value, config, indentationNext, depth, refs);
                if (typeof value !== "string") {
                  if (printed.includes("\n")) {
                    printed = config.spacingOuter + indentationNext + printed + config.spacingOuter + indentation;
                  }
                  printed = `{${printed}}`;
                }
                return `${config.spacingInner + indentation + colors.prop.open + key + colors.prop.close}=${colors.value.open}${printed}${colors.value.close}`;
              }).join("");
            };
            exports2.printProps = printProps;
            const printChildren = (children, config, indentation, depth, refs, printer) => children.map((child) => config.spacingOuter + indentation + (typeof child === "string" ? printText(child, config) : printer(child, config, indentation, depth, refs))).join("");
            exports2.printChildren = printChildren;
            const printText = (text, config) => {
              const contentColor = config.colors.content;
              return contentColor.open + (0, _escapeHTML.default)(text) + contentColor.close;
            };
            exports2.printText = printText;
            const printComment = (comment, config) => {
              const commentColor = config.colors.comment;
              return `${commentColor.open}<!--${(0, _escapeHTML.default)(comment)}-->${commentColor.close}`;
            };
            exports2.printComment = printComment;
            const printElement = (type, printedProps, printedChildren, config, indentation) => {
              const tagColor = config.colors.tag;
              return `${tagColor.open}<${type}${printedProps && tagColor.close + printedProps + config.spacingOuter + indentation + tagColor.open}${printedChildren ? `>${tagColor.close}${printedChildren}${config.spacingOuter}${indentation}${tagColor.open}</${type}` : `${printedProps && !config.min ? "" : " "}/`}>${tagColor.close}`;
            };
            exports2.printElement = printElement;
            const printElementAsLeaf = (type, config) => {
              const tagColor = config.colors.tag;
              return `${tagColor.open}<${type}${tagColor.close} \u2026${tagColor.open} />${tagColor.close}`;
            };
            exports2.printElementAsLeaf = printElementAsLeaf;
          }
          /******/
        };
        const __webpack_module_cache__ = {};
        function __webpack_require__(moduleId) {
          const cachedModule = __webpack_module_cache__[moduleId];
          if (cachedModule !== void 0) {
            return cachedModule.exports;
          }
          const module2 = __webpack_module_cache__[moduleId] = {
            /******/
            // no module.id needed
            /******/
            // no module.loaded needed
            /******/
            exports: {}
            /******/
          };
          __webpack_modules__[moduleId](module2, module2.exports, __webpack_require__);
          return module2.exports;
        }
        let __webpack_exports__ = {};
        (() => {
          let exports2 = __webpack_exports__;
          Object.defineProperty(exports2, "__esModule", {
            value: true
          });
          exports2["default"] = exports2.DEFAULT_OPTIONS = void 0;
          exports2.format = format;
          exports2.plugins = void 0;
          var _ansiStyles = _interopRequireDefault(require_ansi_styles2());
          var _collections = __webpack_require__("./src/collections.ts");
          var _AsymmetricMatcher = _interopRequireDefault(__webpack_require__("./src/plugins/AsymmetricMatcher.ts"));
          var _DOMCollection = _interopRequireDefault(__webpack_require__("./src/plugins/DOMCollection.ts"));
          var _DOMElement = _interopRequireDefault(__webpack_require__("./src/plugins/DOMElement.ts"));
          var _Immutable = _interopRequireDefault(__webpack_require__("./src/plugins/Immutable.ts"));
          var _ReactElement = _interopRequireDefault(__webpack_require__("./src/plugins/ReactElement.ts"));
          var _ReactTestComponent = _interopRequireDefault(__webpack_require__("./src/plugins/ReactTestComponent.ts"));
          function _interopRequireDefault(e) {
            return e && e.__esModule ? e : { default: e };
          }
          const src_toString = Object.prototype.toString;
          const toISOString = Date.prototype.toISOString;
          const errorToString = Error.prototype.toString;
          const regExpToString = RegExp.prototype.toString;
          const getConstructorName = (val) => typeof val.constructor === "function" && val.constructor.name || "Object";
          const isWindow = (val) => (
            // eslint-disable-next-line unicorn/prefer-global-this
            typeof window !== "undefined" && val === window
          );
          const SYMBOL_REGEXP = /^Symbol\((.*)\)(.*)$/;
          const NEWLINE_REGEXP = /\n/gi;
          class PrettyFormatPluginError extends Error {
            constructor(message, stack) {
              super(message);
              this.stack = stack;
              this.name = this.constructor.name;
            }
          }
          function isToStringedArrayType(toStringed) {
            return toStringed === "[object Array]" || toStringed === "[object ArrayBuffer]" || toStringed === "[object DataView]" || toStringed === "[object Float32Array]" || toStringed === "[object Float64Array]" || toStringed === "[object Int8Array]" || toStringed === "[object Int16Array]" || toStringed === "[object Int32Array]" || toStringed === "[object Uint8Array]" || toStringed === "[object Uint8ClampedArray]" || toStringed === "[object Uint16Array]" || toStringed === "[object Uint32Array]";
          }
          function printNumber(val) {
            return Object.is(val, -0) ? "-0" : String(val);
          }
          function printBigInt(val) {
            return String(`${val}n`);
          }
          function printFunction(val, printFunctionName) {
            if (!printFunctionName) {
              return "[Function]";
            }
            return `[Function ${val.name || "anonymous"}]`;
          }
          function printSymbol(val) {
            return String(val).replace(SYMBOL_REGEXP, "Symbol($1)");
          }
          function printError(val) {
            return `[${errorToString.call(val)}]`;
          }
          function printBasicValue(val, printFunctionName, escapeRegex, escapeString) {
            if (val === true || val === false) {
              return `${val}`;
            }
            if (val === void 0) {
              return "undefined";
            }
            if (val === null) {
              return "null";
            }
            const typeOf = typeof val;
            if (typeOf === "number") {
              return printNumber(val);
            }
            if (typeOf === "bigint") {
              return printBigInt(val);
            }
            if (typeOf === "string") {
              if (escapeString) {
                return `"${val.replaceAll(/"|\\/g, "\\$&")}"`;
              }
              return `"${val}"`;
            }
            if (typeOf === "function") {
              return printFunction(val, printFunctionName);
            }
            if (typeOf === "symbol") {
              return printSymbol(val);
            }
            const toStringed = src_toString.call(val);
            if (toStringed === "[object Promise]") {
              return "Promise {}";
            }
            if (toStringed === "[object WeakMap]") {
              return "WeakMap {}";
            }
            if (toStringed === "[object WeakSet]") {
              return "WeakSet {}";
            }
            if (toStringed === "[object Function]" || toStringed === "[object GeneratorFunction]") {
              return printFunction(val, printFunctionName);
            }
            if (toStringed === "[object Symbol]") {
              return printSymbol(val);
            }
            if (toStringed === "[object Date]") {
              return Number.isNaN(+val) ? "Date { NaN }" : toISOString.call(val);
            }
            if (toStringed === "[object Error]") {
              return printError(val);
            }
            if (toStringed === "[object RegExp]") {
              if (escapeRegex) {
                return regExpToString.call(val).replaceAll(/[$()*+.?[\\\]^{|}]/g, "\\$&");
              }
              return regExpToString.call(val);
            }
            if (val instanceof Error) {
              return printError(val);
            }
            return null;
          }
          function printComplexValue(val, config, indentation, depth, refs, hasCalledToJSON) {
            if (refs.includes(val)) {
              return "[Circular]";
            }
            refs = [...refs, val];
            const hitMaxDepth = ++depth > config.maxDepth;
            const min = config.min;
            if (config.callToJSON && !hitMaxDepth && val.toJSON && typeof val.toJSON === "function" && !hasCalledToJSON) {
              return printer(val.toJSON(), config, indentation, depth, refs, true);
            }
            const toStringed = src_toString.call(val);
            if (toStringed === "[object Arguments]") {
              return hitMaxDepth ? "[Arguments]" : `${min ? "" : "Arguments "}[${(0, _collections.printListItems)(val, config, indentation, depth, refs, printer)}]`;
            }
            if (isToStringedArrayType(toStringed)) {
              return hitMaxDepth ? `[${val.constructor.name}]` : `${min ? "" : !config.printBasicPrototype && val.constructor.name === "Array" ? "" : `${val.constructor.name} `}[${(0, _collections.printListItems)(val, config, indentation, depth, refs, printer)}]`;
            }
            if (toStringed === "[object Map]") {
              return hitMaxDepth ? "[Map]" : `Map {${(0, _collections.printIteratorEntries)(val.entries(), config, indentation, depth, refs, printer, " => ")}}`;
            }
            if (toStringed === "[object Set]") {
              return hitMaxDepth ? "[Set]" : `Set {${(0, _collections.printIteratorValues)(val.values(), config, indentation, depth, refs, printer)}}`;
            }
            return hitMaxDepth || isWindow(val) ? `[${getConstructorName(val)}]` : `${min ? "" : !config.printBasicPrototype && getConstructorName(val) === "Object" ? "" : `${getConstructorName(val)} `}{${(0, _collections.printObjectProperties)(val, config, indentation, depth, refs, printer)}}`;
          }
          function isNewPlugin(plugin) {
            return plugin.serialize != null;
          }
          function printPlugin(plugin, val, config, indentation, depth, refs) {
            let printed;
            try {
              printed = isNewPlugin(plugin) ? plugin.serialize(val, config, indentation, depth, refs, printer) : plugin.print(val, (valChild) => printer(valChild, config, indentation, depth, refs), (str) => {
                const indentationNext = indentation + config.indent;
                return indentationNext + str.replaceAll(NEWLINE_REGEXP, `
${indentationNext}`);
              }, {
                edgeSpacing: config.spacingOuter,
                min: config.min,
                spacing: config.spacingInner
              }, config.colors);
            } catch (error) {
              throw new PrettyFormatPluginError(error.message, error.stack);
            }
            if (typeof printed !== "string") {
              throw new TypeError(`pretty-format: Plugin must return type "string" but instead returned "${typeof printed}".`);
            }
            return printed;
          }
          function findPlugin(plugins2, val) {
            for (const plugin of plugins2) {
              try {
                if (plugin.test(val)) {
                  return plugin;
                }
              } catch (error) {
                throw new PrettyFormatPluginError(error.message, error.stack);
              }
            }
            return null;
          }
          function printer(val, config, indentation, depth, refs, hasCalledToJSON) {
            const plugin = findPlugin(config.plugins, val);
            if (plugin !== null) {
              return printPlugin(plugin, val, config, indentation, depth, refs);
            }
            const basicResult = printBasicValue(val, config.printFunctionName, config.escapeRegex, config.escapeString);
            if (basicResult !== null) {
              return basicResult;
            }
            return printComplexValue(val, config, indentation, depth, refs, hasCalledToJSON);
          }
          const DEFAULT_THEME = {
            comment: "gray",
            content: "reset",
            prop: "yellow",
            tag: "cyan",
            value: "green"
          };
          const DEFAULT_THEME_KEYS = Object.keys(DEFAULT_THEME);
          const toOptionsSubtype = (options) => options;
          const DEFAULT_OPTIONS = exports2.DEFAULT_OPTIONS = toOptionsSubtype({
            callToJSON: true,
            compareKeys: void 0,
            escapeRegex: false,
            escapeString: true,
            highlight: false,
            indent: 2,
            maxDepth: Number.POSITIVE_INFINITY,
            maxWidth: Number.POSITIVE_INFINITY,
            min: false,
            plugins: [],
            printBasicPrototype: true,
            printFunctionName: true,
            theme: DEFAULT_THEME
          });
          function validateOptions(options) {
            for (const key of Object.keys(options)) {
              if (!Object.prototype.hasOwnProperty.call(DEFAULT_OPTIONS, key)) {
                throw new Error(`pretty-format: Unknown option "${key}".`);
              }
            }
            if (options.min && options.indent !== void 0 && options.indent !== 0) {
              throw new Error('pretty-format: Options "min" and "indent" cannot be used together.');
            }
            if (options.theme !== void 0) {
              if (options.theme === null) {
                throw new Error('pretty-format: Option "theme" must not be null.');
              }
              if (typeof options.theme !== "object") {
                throw new TypeError(`pretty-format: Option "theme" must be of type "object" but instead received "${typeof options.theme}".`);
              }
            }
          }
          const getColorsHighlight = (options) => DEFAULT_THEME_KEYS.reduce((colors, key) => {
            const value = options.theme && options.theme[key] !== void 0 ? options.theme[key] : DEFAULT_THEME[key];
            const color = value && _ansiStyles.default[value];
            if (color && typeof color.close === "string" && typeof color.open === "string") {
              colors[key] = color;
            } else {
              throw new Error(`pretty-format: Option "theme" has a key "${key}" whose value "${value}" is undefined in ansi-styles.`);
            }
            return colors;
          }, /* @__PURE__ */ Object.create(null));
          const getColorsEmpty = () => DEFAULT_THEME_KEYS.reduce((colors, key) => {
            colors[key] = {
              close: "",
              open: ""
            };
            return colors;
          }, /* @__PURE__ */ Object.create(null));
          const getPrintFunctionName = (options) => options?.printFunctionName ?? DEFAULT_OPTIONS.printFunctionName;
          const getEscapeRegex = (options) => options?.escapeRegex ?? DEFAULT_OPTIONS.escapeRegex;
          const getEscapeString = (options) => options?.escapeString ?? DEFAULT_OPTIONS.escapeString;
          const getConfig = (options) => ({
            callToJSON: options?.callToJSON ?? DEFAULT_OPTIONS.callToJSON,
            colors: options?.highlight ? getColorsHighlight(options) : getColorsEmpty(),
            compareKeys: typeof options?.compareKeys === "function" || options?.compareKeys === null ? options.compareKeys : DEFAULT_OPTIONS.compareKeys,
            escapeRegex: getEscapeRegex(options),
            escapeString: getEscapeString(options),
            indent: options?.min ? "" : createIndent(options?.indent ?? DEFAULT_OPTIONS.indent),
            maxDepth: options?.maxDepth ?? DEFAULT_OPTIONS.maxDepth,
            maxWidth: options?.maxWidth ?? DEFAULT_OPTIONS.maxWidth,
            min: options?.min ?? DEFAULT_OPTIONS.min,
            plugins: options?.plugins ?? DEFAULT_OPTIONS.plugins,
            printBasicPrototype: options?.printBasicPrototype ?? true,
            printFunctionName: getPrintFunctionName(options),
            spacingInner: options?.min ? " " : "\n",
            spacingOuter: options?.min ? "" : "\n"
          });
          function createIndent(indent) {
            return Array.from({
              length: indent + 1
            }).join(" ");
          }
          function format(val, options) {
            if (options) {
              validateOptions(options);
              if (options.plugins) {
                const plugin = findPlugin(options.plugins, val);
                if (plugin !== null) {
                  return printPlugin(plugin, val, getConfig(options), "", 0, []);
                }
              }
            }
            const basicResult = printBasicValue(val, getPrintFunctionName(options), getEscapeRegex(options), getEscapeString(options));
            if (basicResult !== null) {
              return basicResult;
            }
            return printComplexValue(val, getConfig(options), "", 0, []);
          }
          const plugins = exports2.plugins = {
            AsymmetricMatcher: _AsymmetricMatcher.default,
            DOMCollection: _DOMCollection.default,
            DOMElement: _DOMElement.default,
            Immutable: _Immutable.default,
            ReactElement: _ReactElement.default,
            ReactTestComponent: _ReactTestComponent.default
          };
          var _default = exports2["default"] = format;
        })();
        module.exports = __webpack_exports__;
      })();
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-diff/build/index.js
  var require_build4 = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-diff/build/index.js"(exports, module) {
      /*!
       * /**
       *  * Copyright (c) Meta Platforms, Inc. and affiliates.
       *  *
       *  * This source code is licensed under the MIT license found in the
       *  * LICENSE file in the root directory of this source tree.
       *  * /
       */
      (() => {
        "use strict";
        var __webpack_modules__ = {
          /***/
          "./src/cleanupSemantic.ts"(__unused_webpack_module, exports2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.cleanupSemantic = exports2.Diff = exports2.DIFF_INSERT = exports2.DIFF_EQUAL = exports2.DIFF_DELETE = void 0;
            var DIFF_DELETE = exports2.DIFF_DELETE = -1;
            var DIFF_INSERT = exports2.DIFF_INSERT = 1;
            var DIFF_EQUAL = exports2.DIFF_EQUAL = 0;
            class Diff {
              0;
              1;
              constructor(op, text) {
                this[0] = op;
                this[1] = text;
              }
            }
            exports2.Diff = Diff;
            var diff_commonPrefix = function(text1, text2) {
              if (!text1 || !text2 || text1.charAt(0) != text2.charAt(0)) {
                return 0;
              }
              var pointermin = 0;
              var pointermax = Math.min(text1.length, text2.length);
              var pointermid = pointermax;
              var pointerstart = 0;
              while (pointermin < pointermid) {
                if (text1.substring(pointerstart, pointermid) == text2.substring(pointerstart, pointermid)) {
                  pointermin = pointermid;
                  pointerstart = pointermin;
                } else {
                  pointermax = pointermid;
                }
                pointermid = Math.floor((pointermax - pointermin) / 2 + pointermin);
              }
              return pointermid;
            };
            var diff_commonSuffix = function(text1, text2) {
              if (!text1 || !text2 || text1.charAt(text1.length - 1) != text2.charAt(text2.length - 1)) {
                return 0;
              }
              var pointermin = 0;
              var pointermax = Math.min(text1.length, text2.length);
              var pointermid = pointermax;
              var pointerend = 0;
              while (pointermin < pointermid) {
                if (text1.substring(text1.length - pointermid, text1.length - pointerend) == text2.substring(text2.length - pointermid, text2.length - pointerend)) {
                  pointermin = pointermid;
                  pointerend = pointermin;
                } else {
                  pointermax = pointermid;
                }
                pointermid = Math.floor((pointermax - pointermin) / 2 + pointermin);
              }
              return pointermid;
            };
            var diff_commonOverlap_ = function(text1, text2) {
              var text1_length = text1.length;
              var text2_length = text2.length;
              if (text1_length == 0 || text2_length == 0) {
                return 0;
              }
              if (text1_length > text2_length) {
                text1 = text1.substring(text1_length - text2_length);
              } else if (text1_length < text2_length) {
                text2 = text2.substring(0, text1_length);
              }
              var text_length = Math.min(text1_length, text2_length);
              if (text1 == text2) {
                return text_length;
              }
              var best = 0;
              var length = 1;
              while (true) {
                var pattern = text1.substring(text_length - length);
                var found = text2.indexOf(pattern);
                if (found == -1) {
                  return best;
                }
                length += found;
                if (found == 0 || text1.substring(text_length - length) == text2.substring(0, length)) {
                  best = length;
                  length++;
                }
              }
            };
            var diff_cleanupSemantic = function(diffs) {
              var changes = false;
              var equalities = [];
              var equalitiesLength = 0;
              var lastEquality = null;
              var pointer = 0;
              var length_insertions1 = 0;
              var length_deletions1 = 0;
              var length_insertions2 = 0;
              var length_deletions2 = 0;
              while (pointer < diffs.length) {
                if (diffs[pointer][0] == DIFF_EQUAL) {
                  equalities[equalitiesLength++] = pointer;
                  length_insertions1 = length_insertions2;
                  length_deletions1 = length_deletions2;
                  length_insertions2 = 0;
                  length_deletions2 = 0;
                  lastEquality = diffs[pointer][1];
                } else {
                  if (diffs[pointer][0] == DIFF_INSERT) {
                    length_insertions2 += diffs[pointer][1].length;
                  } else {
                    length_deletions2 += diffs[pointer][1].length;
                  }
                  if (lastEquality && lastEquality.length <= Math.max(length_insertions1, length_deletions1) && lastEquality.length <= Math.max(length_insertions2, length_deletions2)) {
                    diffs.splice(equalities[equalitiesLength - 1], 0, new Diff(DIFF_DELETE, lastEquality));
                    diffs[equalities[equalitiesLength - 1] + 1][0] = DIFF_INSERT;
                    equalitiesLength--;
                    equalitiesLength--;
                    pointer = equalitiesLength > 0 ? equalities[equalitiesLength - 1] : -1;
                    length_insertions1 = 0;
                    length_deletions1 = 0;
                    length_insertions2 = 0;
                    length_deletions2 = 0;
                    lastEquality = null;
                    changes = true;
                  }
                }
                pointer++;
              }
              if (changes) {
                diff_cleanupMerge(diffs);
              }
              diff_cleanupSemanticLossless(diffs);
              pointer = 1;
              while (pointer < diffs.length) {
                if (diffs[pointer - 1][0] == DIFF_DELETE && diffs[pointer][0] == DIFF_INSERT) {
                  var deletion = diffs[pointer - 1][1];
                  var insertion = diffs[pointer][1];
                  var overlap_length1 = diff_commonOverlap_(deletion, insertion);
                  var overlap_length2 = diff_commonOverlap_(insertion, deletion);
                  if (overlap_length1 >= overlap_length2) {
                    if (overlap_length1 >= deletion.length / 2 || overlap_length1 >= insertion.length / 2) {
                      diffs.splice(pointer, 0, new Diff(DIFF_EQUAL, insertion.substring(0, overlap_length1)));
                      diffs[pointer - 1][1] = deletion.substring(0, deletion.length - overlap_length1);
                      diffs[pointer + 1][1] = insertion.substring(overlap_length1);
                      pointer++;
                    }
                  } else {
                    if (overlap_length2 >= deletion.length / 2 || overlap_length2 >= insertion.length / 2) {
                      diffs.splice(pointer, 0, new Diff(DIFF_EQUAL, deletion.substring(0, overlap_length2)));
                      diffs[pointer - 1][0] = DIFF_INSERT;
                      diffs[pointer - 1][1] = insertion.substring(0, insertion.length - overlap_length2);
                      diffs[pointer + 1][0] = DIFF_DELETE;
                      diffs[pointer + 1][1] = deletion.substring(overlap_length2);
                      pointer++;
                    }
                  }
                  pointer++;
                }
                pointer++;
              }
            };
            exports2.cleanupSemantic = diff_cleanupSemantic;
            var diff_cleanupSemanticLossless = function(diffs) {
              function diff_cleanupSemanticScore_(one, two) {
                if (!one || !two) {
                  return 6;
                }
                var char1 = one.charAt(one.length - 1);
                var char2 = two.charAt(0);
                var nonAlphaNumeric1 = char1.match(nonAlphaNumericRegex_);
                var nonAlphaNumeric2 = char2.match(nonAlphaNumericRegex_);
                var whitespace1 = nonAlphaNumeric1 && char1.match(whitespaceRegex_);
                var whitespace2 = nonAlphaNumeric2 && char2.match(whitespaceRegex_);
                var lineBreak1 = whitespace1 && char1.match(linebreakRegex_);
                var lineBreak2 = whitespace2 && char2.match(linebreakRegex_);
                var blankLine1 = lineBreak1 && one.match(blanklineEndRegex_);
                var blankLine2 = lineBreak2 && two.match(blanklineStartRegex_);
                if (blankLine1 || blankLine2) {
                  return 5;
                } else if (lineBreak1 || lineBreak2) {
                  return 4;
                } else if (nonAlphaNumeric1 && !whitespace1 && whitespace2) {
                  return 3;
                } else if (whitespace1 || whitespace2) {
                  return 2;
                } else if (nonAlphaNumeric1 || nonAlphaNumeric2) {
                  return 1;
                }
                return 0;
              }
              var pointer = 1;
              while (pointer < diffs.length - 1) {
                if (diffs[pointer - 1][0] == DIFF_EQUAL && diffs[pointer + 1][0] == DIFF_EQUAL) {
                  var equality1 = diffs[pointer - 1][1];
                  var edit = diffs[pointer][1];
                  var equality2 = diffs[pointer + 1][1];
                  var commonOffset = diff_commonSuffix(equality1, edit);
                  if (commonOffset) {
                    var commonString = edit.substring(edit.length - commonOffset);
                    equality1 = equality1.substring(0, equality1.length - commonOffset);
                    edit = commonString + edit.substring(0, edit.length - commonOffset);
                    equality2 = commonString + equality2;
                  }
                  var bestEquality1 = equality1;
                  var bestEdit = edit;
                  var bestEquality2 = equality2;
                  var bestScore = diff_cleanupSemanticScore_(equality1, edit) + diff_cleanupSemanticScore_(edit, equality2);
                  while (edit.charAt(0) === equality2.charAt(0)) {
                    equality1 += edit.charAt(0);
                    edit = edit.substring(1) + equality2.charAt(0);
                    equality2 = equality2.substring(1);
                    var score = diff_cleanupSemanticScore_(equality1, edit) + diff_cleanupSemanticScore_(edit, equality2);
                    if (score >= bestScore) {
                      bestScore = score;
                      bestEquality1 = equality1;
                      bestEdit = edit;
                      bestEquality2 = equality2;
                    }
                  }
                  if (diffs[pointer - 1][1] != bestEquality1) {
                    if (bestEquality1) {
                      diffs[pointer - 1][1] = bestEquality1;
                    } else {
                      diffs.splice(pointer - 1, 1);
                      pointer--;
                    }
                    diffs[pointer][1] = bestEdit;
                    if (bestEquality2) {
                      diffs[pointer + 1][1] = bestEquality2;
                    } else {
                      diffs.splice(pointer + 1, 1);
                      pointer--;
                    }
                  }
                }
                pointer++;
              }
            };
            var nonAlphaNumericRegex_ = /[^a-zA-Z0-9]/;
            var whitespaceRegex_ = /\s/;
            var linebreakRegex_ = /[\r\n]/;
            var blanklineEndRegex_ = /\n\r?\n$/;
            var blanklineStartRegex_ = /^\r?\n\r?\n/;
            var diff_cleanupMerge = function(diffs) {
              diffs.push(new Diff(DIFF_EQUAL, ""));
              var pointer = 0;
              var count_delete = 0;
              var count_insert = 0;
              var text_delete = "";
              var text_insert = "";
              var commonlength;
              while (pointer < diffs.length) {
                switch (diffs[pointer][0]) {
                  case DIFF_INSERT:
                    count_insert++;
                    text_insert += diffs[pointer][1];
                    pointer++;
                    break;
                  case DIFF_DELETE:
                    count_delete++;
                    text_delete += diffs[pointer][1];
                    pointer++;
                    break;
                  case DIFF_EQUAL:
                    if (count_delete + count_insert > 1) {
                      if (count_delete !== 0 && count_insert !== 0) {
                        commonlength = diff_commonPrefix(text_insert, text_delete);
                        if (commonlength !== 0) {
                          if (pointer - count_delete - count_insert > 0 && diffs[pointer - count_delete - count_insert - 1][0] == DIFF_EQUAL) {
                            diffs[pointer - count_delete - count_insert - 1][1] += text_insert.substring(0, commonlength);
                          } else {
                            diffs.splice(0, 0, new Diff(DIFF_EQUAL, text_insert.substring(0, commonlength)));
                            pointer++;
                          }
                          text_insert = text_insert.substring(commonlength);
                          text_delete = text_delete.substring(commonlength);
                        }
                        commonlength = diff_commonSuffix(text_insert, text_delete);
                        if (commonlength !== 0) {
                          diffs[pointer][1] = text_insert.substring(text_insert.length - commonlength) + diffs[pointer][1];
                          text_insert = text_insert.substring(0, text_insert.length - commonlength);
                          text_delete = text_delete.substring(0, text_delete.length - commonlength);
                        }
                      }
                      pointer -= count_delete + count_insert;
                      diffs.splice(pointer, count_delete + count_insert);
                      if (text_delete.length) {
                        diffs.splice(pointer, 0, new Diff(DIFF_DELETE, text_delete));
                        pointer++;
                      }
                      if (text_insert.length) {
                        diffs.splice(pointer, 0, new Diff(DIFF_INSERT, text_insert));
                        pointer++;
                      }
                      pointer++;
                    } else if (pointer !== 0 && diffs[pointer - 1][0] == DIFF_EQUAL) {
                      diffs[pointer - 1][1] += diffs[pointer][1];
                      diffs.splice(pointer, 1);
                    } else {
                      pointer++;
                    }
                    count_insert = 0;
                    count_delete = 0;
                    text_delete = "";
                    text_insert = "";
                    break;
                }
              }
              if (diffs[diffs.length - 1][1] === "") {
                diffs.pop();
              }
              var changes = false;
              pointer = 1;
              while (pointer < diffs.length - 1) {
                if (diffs[pointer - 1][0] == DIFF_EQUAL && diffs[pointer + 1][0] == DIFF_EQUAL) {
                  if (diffs[pointer][1].substring(diffs[pointer][1].length - diffs[pointer - 1][1].length) == diffs[pointer - 1][1]) {
                    diffs[pointer][1] = diffs[pointer - 1][1] + diffs[pointer][1].substring(0, diffs[pointer][1].length - diffs[pointer - 1][1].length);
                    diffs[pointer + 1][1] = diffs[pointer - 1][1] + diffs[pointer + 1][1];
                    diffs.splice(pointer - 1, 1);
                    changes = true;
                  } else if (diffs[pointer][1].substring(0, diffs[pointer + 1][1].length) == diffs[pointer + 1][1]) {
                    diffs[pointer - 1][1] += diffs[pointer + 1][1];
                    diffs[pointer][1] = diffs[pointer][1].substring(diffs[pointer + 1][1].length) + diffs[pointer + 1][1];
                    diffs.splice(pointer + 1, 1);
                    changes = true;
                  }
                }
                pointer++;
              }
              if (changes) {
                diff_cleanupMerge(diffs);
              }
            };
          },
          /***/
          "./src/constants.ts"(__unused_webpack_module, exports2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.SIMILAR_MESSAGE = exports2.NO_DIFF_MESSAGE = void 0;
            const NO_DIFF_MESSAGE = exports2.NO_DIFF_MESSAGE = "Compared values have no visual difference.";
            const SIMILAR_MESSAGE = exports2.SIMILAR_MESSAGE = "Compared values serialize to the same structure.\nPrinting internal object structure without calling `toJSON` instead.";
          },
          /***/
          "./src/diffLines.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.printDiffLines = exports2.diffLinesUnified2 = exports2.diffLinesUnified = exports2.diffLinesRaw = void 0;
            var _diffSequences = _interopRequireDefault(require_build());
            var _cleanupSemantic = __webpack_require__2("./src/cleanupSemantic.ts");
            var _escapeControlCharacters = __webpack_require__2("./src/escapeControlCharacters.ts");
            var _joinAlignedDiffs = __webpack_require__2("./src/joinAlignedDiffs.ts");
            var _normalizeDiffOptions = __webpack_require__2("./src/normalizeDiffOptions.ts");
            function _interopRequireDefault(e) {
              return e && e.__esModule ? e : { default: e };
            }
            const isEmptyString = (lines) => lines.length === 1 && lines[0].length === 0;
            const countChanges = (diffs) => {
              let a = 0;
              let b = 0;
              for (const diff of diffs) {
                switch (diff[0]) {
                  case _cleanupSemantic.DIFF_DELETE:
                    a += 1;
                    break;
                  case _cleanupSemantic.DIFF_INSERT:
                    b += 1;
                    break;
                }
              }
              return {
                a,
                b
              };
            };
            const printAnnotation = ({
              aAnnotation,
              aColor,
              aIndicator,
              bAnnotation,
              bColor,
              bIndicator,
              includeChangeCounts,
              omitAnnotationLines
            }, changeCounts) => {
              if (omitAnnotationLines) {
                return "";
              }
              let aRest = "";
              let bRest = "";
              if (includeChangeCounts) {
                const aCount = String(changeCounts.a);
                const bCount = String(changeCounts.b);
                const baAnnotationLengthDiff = bAnnotation.length - aAnnotation.length;
                const aAnnotationPadding = " ".repeat(Math.max(0, baAnnotationLengthDiff));
                const bAnnotationPadding = " ".repeat(Math.max(0, -baAnnotationLengthDiff));
                const baCountLengthDiff = bCount.length - aCount.length;
                const aCountPadding = " ".repeat(Math.max(0, baCountLengthDiff));
                const bCountPadding = " ".repeat(Math.max(0, -baCountLengthDiff));
                aRest = `${aAnnotationPadding}  ${aIndicator} ${aCountPadding}${aCount}`;
                bRest = `${bAnnotationPadding}  ${bIndicator} ${bCountPadding}${bCount}`;
              }
              const a = `${aIndicator} ${aAnnotation}${aRest}`;
              const b = `${bIndicator} ${bAnnotation}${bRest}`;
              return `${aColor(a)}
${bColor(b)}

`;
            };
            const printDiffLines = (diffs, options) => printAnnotation(options, countChanges(diffs)) + (options.expand ? (0, _joinAlignedDiffs.joinAlignedDiffsExpand)(diffs, options) : (0, _joinAlignedDiffs.joinAlignedDiffsNoExpand)(diffs, options));
            exports2.printDiffLines = printDiffLines;
            const diffLinesUnified = (aLines, bLines, options) => printDiffLines(diffLinesRaw(isEmptyString(aLines) ? [] : aLines.map(_escapeControlCharacters.escapeControlCharacters), isEmptyString(bLines) ? [] : bLines.map(_escapeControlCharacters.escapeControlCharacters)), (0, _normalizeDiffOptions.normalizeDiffOptions)(options));
            exports2.diffLinesUnified = diffLinesUnified;
            const diffLinesUnified2 = (aLinesDisplay, bLinesDisplay, aLinesCompare, bLinesCompare, options) => {
              if (isEmptyString(aLinesDisplay) && isEmptyString(aLinesCompare)) {
                aLinesDisplay = [];
                aLinesCompare = [];
              }
              if (isEmptyString(bLinesDisplay) && isEmptyString(bLinesCompare)) {
                bLinesDisplay = [];
                bLinesCompare = [];
              }
              if (aLinesDisplay.length !== aLinesCompare.length || bLinesDisplay.length !== bLinesCompare.length) {
                return diffLinesUnified(aLinesDisplay, bLinesDisplay, options);
              }
              const diffs = diffLinesRaw(aLinesCompare, bLinesCompare);
              let aIndex = 0;
              let bIndex = 0;
              for (const diff of diffs) {
                switch (diff[0]) {
                  case _cleanupSemantic.DIFF_DELETE:
                    diff[1] = aLinesDisplay[aIndex];
                    aIndex += 1;
                    break;
                  case _cleanupSemantic.DIFF_INSERT:
                    diff[1] = bLinesDisplay[bIndex];
                    bIndex += 1;
                    break;
                  default:
                    diff[1] = bLinesDisplay[bIndex];
                    aIndex += 1;
                    bIndex += 1;
                }
              }
              return printDiffLines(diffs, (0, _normalizeDiffOptions.normalizeDiffOptions)(options));
            };
            exports2.diffLinesUnified2 = diffLinesUnified2;
            const diffLinesRaw = (aLines, bLines) => {
              const aLength = aLines.length;
              const bLength = bLines.length;
              const isCommon = (aIndex2, bIndex2) => aLines[aIndex2] === bLines[bIndex2];
              const diffs = [];
              let aIndex = 0;
              let bIndex = 0;
              const foundSubsequence = (nCommon, aCommon, bCommon) => {
                for (; aIndex !== aCommon; aIndex += 1) {
                  diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_DELETE, aLines[aIndex]));
                }
                for (; bIndex !== bCommon; bIndex += 1) {
                  diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_INSERT, bLines[bIndex]));
                }
                for (; nCommon !== 0; nCommon -= 1, aIndex += 1, bIndex += 1) {
                  diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_EQUAL, bLines[bIndex]));
                }
              };
              (0, _diffSequences.default)(aLength, bLength, isCommon, foundSubsequence);
              for (; aIndex !== aLength; aIndex += 1) {
                diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_DELETE, aLines[aIndex]));
              }
              for (; bIndex !== bLength; bIndex += 1) {
                diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_INSERT, bLines[bIndex]));
              }
              return diffs;
            };
            exports2.diffLinesRaw = diffLinesRaw;
          },
          /***/
          "./src/diffStrings.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2["default"] = void 0;
            var _diffSequences = _interopRequireDefault(require_build());
            var _cleanupSemantic = __webpack_require__2("./src/cleanupSemantic.ts");
            function _interopRequireDefault(e) {
              return e && e.__esModule ? e : { default: e };
            }
            const diffStrings = (a, b) => {
              const isCommon = (aIndex2, bIndex2) => a[aIndex2] === b[bIndex2];
              let aIndex = 0;
              let bIndex = 0;
              const diffs = [];
              const foundSubsequence = (nCommon, aCommon, bCommon) => {
                if (aIndex !== aCommon) {
                  diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_DELETE, a.slice(aIndex, aCommon)));
                }
                if (bIndex !== bCommon) {
                  diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_INSERT, b.slice(bIndex, bCommon)));
                }
                aIndex = aCommon + nCommon;
                bIndex = bCommon + nCommon;
                diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_EQUAL, b.slice(bCommon, bIndex)));
              };
              (0, _diffSequences.default)(a.length, b.length, isCommon, foundSubsequence);
              if (aIndex !== a.length) {
                diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_DELETE, a.slice(aIndex)));
              }
              if (bIndex !== b.length) {
                diffs.push(new _cleanupSemantic.Diff(_cleanupSemantic.DIFF_INSERT, b.slice(bIndex)));
              }
              return diffs;
            };
            var _default = exports2["default"] = diffStrings;
          },
          /***/
          "./src/escapeControlCharacters.ts"(__unused_webpack_module, exports2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.escapeControlCharacters = void 0;
            const escapeControlCharacters = (str) => str.replaceAll(/[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F-\u009F]/g, (match) => {
              switch (match) {
                case "\b":
                  return "\\b";
                case "\f":
                  return "\\f";
                case "\v":
                  return "\\v";
                default: {
                  const code = match.codePointAt(0);
                  return `\\x${code.toString(16).padStart(2, "0")}`;
                }
              }
            });
            exports2.escapeControlCharacters = escapeControlCharacters;
          },
          /***/
          "./src/getAlignedDiffs.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2["default"] = void 0;
            var _cleanupSemantic = __webpack_require__2("./src/cleanupSemantic.ts");
            const concatenateRelevantDiffs = (op, diffs, changeColor) => diffs.reduce((reduced, diff) => reduced + (diff[0] === _cleanupSemantic.DIFF_EQUAL ? diff[1] : diff[0] === op && diff[1].length > 0 ? changeColor(diff[1]) : ""), "");
            class ChangeBuffer {
              op;
              line;
              // incomplete line
              lines;
              // complete lines
              changeColor;
              constructor(op, changeColor) {
                this.op = op;
                this.line = [];
                this.lines = [];
                this.changeColor = changeColor;
              }
              pushSubstring(substring) {
                this.pushDiff(new _cleanupSemantic.Diff(this.op, substring));
              }
              pushLine() {
                this.lines.push(
                  this.line.length === 1 ? this.line[0][0] === this.op ? this.line[0] : new _cleanupSemantic.Diff(this.op, this.line[0][1]) : new _cleanupSemantic.Diff(this.op, concatenateRelevantDiffs(this.op, this.line, this.changeColor))
                  // was common diff
                );
                this.line.length = 0;
              }
              isLineEmpty() {
                return this.line.length === 0;
              }
              // Minor input to buffer.
              pushDiff(diff) {
                this.line.push(diff);
              }
              // Main input to buffer.
              align(diff) {
                const string = diff[1];
                if (string.includes("\n")) {
                  const substrings = string.split("\n");
                  const iLast = substrings.length - 1;
                  for (const [i, substring] of substrings.entries()) {
                    if (i < iLast) {
                      this.pushSubstring(substring);
                      this.pushLine();
                    } else if (substring.length > 0) {
                      this.pushSubstring(substring);
                    }
                  }
                } else {
                  this.pushDiff(diff);
                }
              }
              // Output from buffer.
              moveLinesTo(lines) {
                if (!this.isLineEmpty()) {
                  this.pushLine();
                }
                lines.push(...this.lines);
                this.lines.length = 0;
              }
            }
            class CommonBuffer {
              deleteBuffer;
              insertBuffer;
              lines;
              constructor(deleteBuffer, insertBuffer) {
                this.deleteBuffer = deleteBuffer;
                this.insertBuffer = insertBuffer;
                this.lines = [];
              }
              pushDiffCommonLine(diff) {
                this.lines.push(diff);
              }
              pushDiffChangeLines(diff) {
                const isDiffEmpty = diff[1].length === 0;
                if (!isDiffEmpty || this.deleteBuffer.isLineEmpty()) {
                  this.deleteBuffer.pushDiff(diff);
                }
                if (!isDiffEmpty || this.insertBuffer.isLineEmpty()) {
                  this.insertBuffer.pushDiff(diff);
                }
              }
              flushChangeLines() {
                this.deleteBuffer.moveLinesTo(this.lines);
                this.insertBuffer.moveLinesTo(this.lines);
              }
              // Input to buffer.
              align(diff) {
                const op = diff[0];
                const string = diff[1];
                if (string.includes("\n")) {
                  const substrings = string.split("\n");
                  const iLast = substrings.length - 1;
                  for (const [i, substring] of substrings.entries()) {
                    if (i === 0) {
                      const subdiff = new _cleanupSemantic.Diff(op, substring);
                      if (this.deleteBuffer.isLineEmpty() && this.insertBuffer.isLineEmpty()) {
                        this.flushChangeLines();
                        this.pushDiffCommonLine(subdiff);
                      } else {
                        this.pushDiffChangeLines(subdiff);
                        this.flushChangeLines();
                      }
                    } else if (i < iLast) {
                      this.pushDiffCommonLine(new _cleanupSemantic.Diff(op, substring));
                    } else if (substring.length > 0) {
                      this.pushDiffChangeLines(new _cleanupSemantic.Diff(op, substring));
                    }
                  }
                } else {
                  this.pushDiffChangeLines(diff);
                }
              }
              // Output from buffer.
              getLines() {
                this.flushChangeLines();
                return this.lines;
              }
            }
            const getAlignedDiffs = (diffs, changeColor) => {
              const deleteBuffer = new ChangeBuffer(_cleanupSemantic.DIFF_DELETE, changeColor);
              const insertBuffer = new ChangeBuffer(_cleanupSemantic.DIFF_INSERT, changeColor);
              const commonBuffer = new CommonBuffer(deleteBuffer, insertBuffer);
              for (const diff of diffs) {
                switch (diff[0]) {
                  case _cleanupSemantic.DIFF_DELETE:
                    deleteBuffer.align(diff);
                    break;
                  case _cleanupSemantic.DIFF_INSERT:
                    insertBuffer.align(diff);
                    break;
                  default:
                    commonBuffer.align(diff);
                }
              }
              return commonBuffer.getLines();
            };
            var _default = exports2["default"] = getAlignedDiffs;
          },
          /***/
          "./src/joinAlignedDiffs.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.joinAlignedDiffsNoExpand = exports2.joinAlignedDiffsExpand = void 0;
            var _cleanupSemantic = __webpack_require__2("./src/cleanupSemantic.ts");
            const formatTrailingSpaces = (line, trailingSpaceFormatter) => line.replace(/\s+$/, (match) => trailingSpaceFormatter(match));
            const printDiffLine = (line, isFirstOrLast, color, indicator, trailingSpaceFormatter, emptyFirstOrLastLinePlaceholder) => line.length === 0 ? indicator === " " ? isFirstOrLast && emptyFirstOrLastLinePlaceholder.length > 0 ? color(`${indicator} ${emptyFirstOrLastLinePlaceholder}`) : "" : color(indicator) : color(`${indicator} ${formatTrailingSpaces(line, trailingSpaceFormatter)}`);
            const printDeleteLine = (line, isFirstOrLast, {
              aColor,
              aIndicator,
              changeLineTrailingSpaceColor,
              emptyFirstOrLastLinePlaceholder
            }) => printDiffLine(line, isFirstOrLast, aColor, aIndicator, changeLineTrailingSpaceColor, emptyFirstOrLastLinePlaceholder);
            const printInsertLine = (line, isFirstOrLast, {
              bColor,
              bIndicator,
              changeLineTrailingSpaceColor,
              emptyFirstOrLastLinePlaceholder
            }) => printDiffLine(line, isFirstOrLast, bColor, bIndicator, changeLineTrailingSpaceColor, emptyFirstOrLastLinePlaceholder);
            const printCommonLine = (line, isFirstOrLast, {
              commonColor,
              commonIndicator,
              commonLineTrailingSpaceColor,
              emptyFirstOrLastLinePlaceholder
            }) => printDiffLine(line, isFirstOrLast, commonColor, commonIndicator, commonLineTrailingSpaceColor, emptyFirstOrLastLinePlaceholder);
            const createPatchMark = (aStart, aEnd, bStart, bEnd, {
              patchColor
            }) => patchColor(`@@ -${aStart + 1},${aEnd - aStart} +${bStart + 1},${bEnd - bStart} @@`);
            const joinAlignedDiffsNoExpand = (diffs, options) => {
              const iLength = diffs.length;
              const nContextLines = options.contextLines;
              const nContextLines2 = nContextLines + nContextLines;
              let jLength = iLength;
              let hasExcessAtStartOrEnd = false;
              let nExcessesBetweenChanges = 0;
              let i = 0;
              while (i !== iLength) {
                const iStart = i;
                while (i !== iLength && diffs[i][0] === _cleanupSemantic.DIFF_EQUAL) {
                  i += 1;
                }
                if (iStart !== i) {
                  if (iStart === 0) {
                    if (i > nContextLines) {
                      jLength -= i - nContextLines;
                      hasExcessAtStartOrEnd = true;
                    }
                  } else if (i === iLength) {
                    const n = i - iStart;
                    if (n > nContextLines) {
                      jLength -= n - nContextLines;
                      hasExcessAtStartOrEnd = true;
                    }
                  } else {
                    const n = i - iStart;
                    if (n > nContextLines2) {
                      jLength -= n - nContextLines2;
                      nExcessesBetweenChanges += 1;
                    }
                  }
                }
                while (i !== iLength && diffs[i][0] !== _cleanupSemantic.DIFF_EQUAL) {
                  i += 1;
                }
              }
              const hasPatch = nExcessesBetweenChanges !== 0 || hasExcessAtStartOrEnd;
              if (nExcessesBetweenChanges !== 0) {
                jLength += nExcessesBetweenChanges + 1;
              } else if (hasExcessAtStartOrEnd) {
                jLength += 1;
              }
              const jLast = jLength - 1;
              const lines = [];
              let jPatchMark = 0;
              if (hasPatch) {
                lines.push("");
              }
              let aStart = 0;
              let bStart = 0;
              let aEnd = 0;
              let bEnd = 0;
              const pushCommonLine = (line) => {
                const j = lines.length;
                lines.push(printCommonLine(line, j === 0 || j === jLast, options));
                aEnd += 1;
                bEnd += 1;
              };
              const pushDeleteLine = (line) => {
                const j = lines.length;
                lines.push(printDeleteLine(line, j === 0 || j === jLast, options));
                aEnd += 1;
              };
              const pushInsertLine = (line) => {
                const j = lines.length;
                lines.push(printInsertLine(line, j === 0 || j === jLast, options));
                bEnd += 1;
              };
              i = 0;
              while (i !== iLength) {
                let iStart = i;
                while (i !== iLength && diffs[i][0] === _cleanupSemantic.DIFF_EQUAL) {
                  i += 1;
                }
                if (iStart !== i) {
                  if (iStart === 0) {
                    if (i > nContextLines) {
                      iStart = i - nContextLines;
                      aStart = iStart;
                      bStart = iStart;
                      aEnd = aStart;
                      bEnd = bStart;
                    }
                    for (let iCommon = iStart; iCommon !== i; iCommon += 1) {
                      pushCommonLine(diffs[iCommon][1]);
                    }
                  } else if (i === iLength) {
                    const iEnd = i - iStart > nContextLines ? iStart + nContextLines : i;
                    for (let iCommon = iStart; iCommon !== iEnd; iCommon += 1) {
                      pushCommonLine(diffs[iCommon][1]);
                    }
                  } else {
                    const nCommon = i - iStart;
                    if (nCommon > nContextLines2) {
                      const iEnd = iStart + nContextLines;
                      for (let iCommon = iStart; iCommon !== iEnd; iCommon += 1) {
                        pushCommonLine(diffs[iCommon][1]);
                      }
                      lines[jPatchMark] = createPatchMark(aStart, aEnd, bStart, bEnd, options);
                      jPatchMark = lines.length;
                      lines.push("");
                      const nOmit = nCommon - nContextLines2;
                      aStart = aEnd + nOmit;
                      bStart = bEnd + nOmit;
                      aEnd = aStart;
                      bEnd = bStart;
                      for (let iCommon = i - nContextLines; iCommon !== i; iCommon += 1) {
                        pushCommonLine(diffs[iCommon][1]);
                      }
                    } else {
                      for (let iCommon = iStart; iCommon !== i; iCommon += 1) {
                        pushCommonLine(diffs[iCommon][1]);
                      }
                    }
                  }
                }
                while (i !== iLength && diffs[i][0] === _cleanupSemantic.DIFF_DELETE) {
                  pushDeleteLine(diffs[i][1]);
                  i += 1;
                }
                while (i !== iLength && diffs[i][0] === _cleanupSemantic.DIFF_INSERT) {
                  pushInsertLine(diffs[i][1]);
                  i += 1;
                }
              }
              if (hasPatch) {
                lines[jPatchMark] = createPatchMark(aStart, aEnd, bStart, bEnd, options);
              }
              return lines.join("\n");
            };
            exports2.joinAlignedDiffsNoExpand = joinAlignedDiffsNoExpand;
            const joinAlignedDiffsExpand = (diffs, options) => diffs.map((diff, i, diffs2) => {
              const line = diff[1];
              const isFirstOrLast = i === 0 || i === diffs2.length - 1;
              switch (diff[0]) {
                case _cleanupSemantic.DIFF_DELETE:
                  return printDeleteLine(line, isFirstOrLast, options);
                case _cleanupSemantic.DIFF_INSERT:
                  return printInsertLine(line, isFirstOrLast, options);
                default:
                  return printCommonLine(line, isFirstOrLast, options);
              }
            }).join("\n");
            exports2.joinAlignedDiffsExpand = joinAlignedDiffsExpand;
          },
          /***/
          "./src/normalizeDiffOptions.ts"(__unused_webpack_module, exports2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.normalizeDiffOptions = exports2.noColor = void 0;
            var _chalk = _interopRequireDefault(require_source());
            function _interopRequireDefault(e) {
              return e && e.__esModule ? e : { default: e };
            }
            const noColor = (string) => string;
            exports2.noColor = noColor;
            const DIFF_CONTEXT_DEFAULT = 5;
            const OPTIONS_DEFAULT = {
              aAnnotation: "Expected",
              aColor: _chalk.default.green,
              aIndicator: "-",
              bAnnotation: "Received",
              bColor: _chalk.default.red,
              bIndicator: "+",
              changeColor: _chalk.default.inverse,
              changeLineTrailingSpaceColor: noColor,
              commonColor: _chalk.default.dim,
              commonIndicator: " ",
              commonLineTrailingSpaceColor: noColor,
              compareKeys: void 0,
              contextLines: DIFF_CONTEXT_DEFAULT,
              emptyFirstOrLastLinePlaceholder: "",
              expand: true,
              includeChangeCounts: false,
              omitAnnotationLines: false,
              patchColor: _chalk.default.yellow
            };
            const getCompareKeys = (compareKeys) => compareKeys && typeof compareKeys === "function" ? compareKeys : OPTIONS_DEFAULT.compareKeys;
            const getContextLines = (contextLines) => typeof contextLines === "number" && Number.isSafeInteger(contextLines) && contextLines >= 0 ? contextLines : DIFF_CONTEXT_DEFAULT;
            const normalizeDiffOptions = (options = {}) => ({
              ...OPTIONS_DEFAULT,
              ...options,
              compareKeys: getCompareKeys(options.compareKeys),
              contextLines: getContextLines(options.contextLines)
            });
            exports2.normalizeDiffOptions = normalizeDiffOptions;
          },
          /***/
          "./src/printDiffs.ts"(__unused_webpack_module, exports2, __webpack_require__2) {
            Object.defineProperty(exports2, "__esModule", {
              value: true
            });
            exports2.diffStringsUnified = exports2.diffStringsRaw = void 0;
            var _cleanupSemantic = __webpack_require__2("./src/cleanupSemantic.ts");
            var _diffLines = __webpack_require__2("./src/diffLines.ts");
            var _diffStrings = _interopRequireDefault(__webpack_require__2("./src/diffStrings.ts"));
            var _getAlignedDiffs = _interopRequireDefault(__webpack_require__2("./src/getAlignedDiffs.ts"));
            var _normalizeDiffOptions = __webpack_require__2("./src/normalizeDiffOptions.ts");
            function _interopRequireDefault(e) {
              return e && e.__esModule ? e : { default: e };
            }
            const hasCommonDiff = (diffs, isMultiline) => {
              if (isMultiline) {
                const iLast = diffs.length - 1;
                return diffs.some((diff, i) => diff[0] === _cleanupSemantic.DIFF_EQUAL && (i !== iLast || diff[1] !== "\n"));
              }
              return diffs.some((diff) => diff[0] === _cleanupSemantic.DIFF_EQUAL);
            };
            const diffStringsUnified = (a, b, options) => {
              if (a !== b && a.length > 0 && b.length > 0) {
                const isMultiline = a.includes("\n") || b.includes("\n");
                const diffs = diffStringsRaw(
                  isMultiline ? `${a}
` : a,
                  isMultiline ? `${b}
` : b,
                  true
                  // cleanupSemantic
                );
                if (hasCommonDiff(diffs, isMultiline)) {
                  const optionsNormalized = (0, _normalizeDiffOptions.normalizeDiffOptions)(options);
                  const lines = (0, _getAlignedDiffs.default)(diffs, optionsNormalized.changeColor);
                  return (0, _diffLines.printDiffLines)(lines, optionsNormalized);
                }
              }
              return (0, _diffLines.diffLinesUnified)(a.split("\n"), b.split("\n"), options);
            };
            exports2.diffStringsUnified = diffStringsUnified;
            const diffStringsRaw = (a, b, cleanup) => {
              const diffs = (0, _diffStrings.default)(a, b);
              if (cleanup) {
                (0, _cleanupSemantic.cleanupSemantic)(diffs);
              }
              return diffs;
            };
            exports2.diffStringsRaw = diffStringsRaw;
          }
          /******/
        };
        const __webpack_module_cache__ = {};
        function __webpack_require__(moduleId) {
          const cachedModule = __webpack_module_cache__[moduleId];
          if (cachedModule !== void 0) {
            return cachedModule.exports;
          }
          const module2 = __webpack_module_cache__[moduleId] = {
            /******/
            // no module.id needed
            /******/
            // no module.loaded needed
            /******/
            exports: {}
            /******/
          };
          __webpack_modules__[moduleId](module2, module2.exports, __webpack_require__);
          return module2.exports;
        }
        let __webpack_exports__ = {};
        (() => {
          let exports2 = __webpack_exports__;
          Object.defineProperty(exports2, "__esModule", {
            value: true
          });
          Object.defineProperty(exports2, "DIFF_DELETE", {
            enumerable: true,
            get: function() {
              return _cleanupSemantic.DIFF_DELETE;
            }
          });
          Object.defineProperty(exports2, "DIFF_EQUAL", {
            enumerable: true,
            get: function() {
              return _cleanupSemantic.DIFF_EQUAL;
            }
          });
          Object.defineProperty(exports2, "DIFF_INSERT", {
            enumerable: true,
            get: function() {
              return _cleanupSemantic.DIFF_INSERT;
            }
          });
          Object.defineProperty(exports2, "Diff", {
            enumerable: true,
            get: function() {
              return _cleanupSemantic.Diff;
            }
          });
          exports2.diff = diff;
          Object.defineProperty(exports2, "diffLinesRaw", {
            enumerable: true,
            get: function() {
              return _diffLines.diffLinesRaw;
            }
          });
          Object.defineProperty(exports2, "diffLinesUnified", {
            enumerable: true,
            get: function() {
              return _diffLines.diffLinesUnified;
            }
          });
          Object.defineProperty(exports2, "diffLinesUnified2", {
            enumerable: true,
            get: function() {
              return _diffLines.diffLinesUnified2;
            }
          });
          Object.defineProperty(exports2, "diffStringsRaw", {
            enumerable: true,
            get: function() {
              return _printDiffs.diffStringsRaw;
            }
          });
          Object.defineProperty(exports2, "diffStringsUnified", {
            enumerable: true,
            get: function() {
              return _printDiffs.diffStringsUnified;
            }
          });
          var _chalk = _interopRequireDefault(require_source());
          var _getType = require_build2();
          var _prettyFormat = require_build3();
          var _cleanupSemantic = __webpack_require__("./src/cleanupSemantic.ts");
          var _constants = __webpack_require__("./src/constants.ts");
          var _diffLines = __webpack_require__("./src/diffLines.ts");
          var _escapeControlCharacters = __webpack_require__("./src/escapeControlCharacters.ts");
          var _normalizeDiffOptions = __webpack_require__("./src/normalizeDiffOptions.ts");
          var _printDiffs = __webpack_require__("./src/printDiffs.ts");
          function _interopRequireDefault(e) {
            return e && e.__esModule ? e : { default: e };
          }
          var src_Symbol = globalThis["jest-symbol-do-not-touch"] || globalThis.Symbol;
          const getCommonMessage = (message, options) => {
            const {
              commonColor
            } = (0, _normalizeDiffOptions.normalizeDiffOptions)(options);
            return commonColor(message);
          };
          const {
            AsymmetricMatcher,
            DOMCollection,
            DOMElement,
            Immutable,
            ReactElement,
            ReactTestComponent
          } = _prettyFormat.plugins;
          const PLUGINS = [ReactTestComponent, ReactElement, DOMElement, DOMCollection, Immutable, AsymmetricMatcher];
          const FORMAT_OPTIONS = {
            plugins: PLUGINS
          };
          const FALLBACK_FORMAT_OPTIONS = {
            callToJSON: false,
            maxDepth: 10,
            plugins: PLUGINS
          };
          function diff(a, b, options) {
            if (Object.is(a, b)) {
              return getCommonMessage(_constants.NO_DIFF_MESSAGE, options);
            }
            const aType = (0, _getType.getType)(a);
            let expectedType = aType;
            let omitDifference = false;
            if (aType === "object" && typeof a.asymmetricMatch === "function") {
              if (a.$$typeof !== src_Symbol.for("jest.asymmetricMatcher")) {
                return null;
              }
              if (typeof a.getExpectedType !== "function") {
                return null;
              }
              expectedType = a.getExpectedType();
              omitDifference = expectedType === "string";
            }
            if (expectedType !== (0, _getType.getType)(b)) {
              return `  Comparing two different types of values. Expected ${_chalk.default.green(expectedType)} but received ${_chalk.default.red((0, _getType.getType)(b))}.`;
            }
            if (omitDifference) {
              return null;
            }
            switch (aType) {
              case "string":
                return (0, _diffLines.diffLinesUnified)((0, _escapeControlCharacters.escapeControlCharacters)(a).split("\n"), (0, _escapeControlCharacters.escapeControlCharacters)(b).split("\n"), options);
              case "boolean":
              case "number":
                return comparePrimitive(a, b, options);
              case "map":
                return compareObjects(sortMap(a), sortMap(b), options);
              case "set":
                return compareObjects(sortSet(a), sortSet(b), options);
              default:
                return compareObjects(a, b, options);
            }
          }
          function comparePrimitive(a, b, options) {
            const aFormat = (0, _prettyFormat.format)(a, FORMAT_OPTIONS);
            const bFormat = (0, _prettyFormat.format)(b, FORMAT_OPTIONS);
            return aFormat === bFormat ? getCommonMessage(_constants.NO_DIFF_MESSAGE, options) : (0, _diffLines.diffLinesUnified)(aFormat.split("\n"), bFormat.split("\n"), options);
          }
          function sortMap(map) {
            return new Map([...map].sort());
          }
          function sortSet(set) {
            return new Set([...set].sort());
          }
          function compareObjects(a, b, options) {
            let difference;
            let hasThrown = false;
            try {
              const formatOptions = getFormatOptions(FORMAT_OPTIONS, options);
              difference = getObjectsDifference(a, b, formatOptions, options);
            } catch {
              hasThrown = true;
            }
            const noDiffMessage = getCommonMessage(_constants.NO_DIFF_MESSAGE, options);
            if (difference === void 0 || difference === noDiffMessage) {
              const formatOptions = getFormatOptions(FALLBACK_FORMAT_OPTIONS, options);
              difference = getObjectsDifference(a, b, formatOptions, options);
              if (difference !== noDiffMessage && !hasThrown) {
                difference = `${getCommonMessage(_constants.SIMILAR_MESSAGE, options)}

${difference}`;
              }
            }
            return difference;
          }
          function getFormatOptions(formatOptions, options) {
            const {
              compareKeys
            } = (0, _normalizeDiffOptions.normalizeDiffOptions)(options);
            return {
              ...formatOptions,
              compareKeys
            };
          }
          function getObjectsDifference(a, b, formatOptions, options) {
            const formatOptionsZeroIndent = {
              ...formatOptions,
              indent: 0
            };
            const aCompare = (0, _prettyFormat.format)(a, formatOptionsZeroIndent);
            const bCompare = (0, _prettyFormat.format)(b, formatOptionsZeroIndent);
            if (aCompare === bCompare) {
              return getCommonMessage(_constants.NO_DIFF_MESSAGE, options);
            } else {
              const aDisplay = (0, _prettyFormat.format)(a, formatOptions);
              const bDisplay = (0, _prettyFormat.format)(b, formatOptions);
              return (0, _diffLines.diffLinesUnified2)(aDisplay.split("\n"), bDisplay.split("\n"), aCompare.split("\n"), bCompare.split("\n"), options);
            }
          }
        })();
        module.exports = __webpack_exports__;
      })();
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/utils/print.js
  var require_print = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/utils/print.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.printReceived = exports.printExpected = exports.tokenize = void 0;
      var jest_diff_1 = require_build4();
      var tokenize = (str) => {
        const isWhitespace = (char) => /\s/.test(char);
        const tokens = [];
        let idx = 0;
        let token;
        while (idx < str.length) {
          const char = str.charAt(idx);
          const isCurrentCharWhitespace = isWhitespace(char);
          if (token) {
            if (token.isWhitespace === isCurrentCharWhitespace) {
              token.value += char;
            } else {
              tokens.push(token);
              token = void 0;
              continue;
            }
          } else {
            token = {
              value: char,
              isWhitespace: isCurrentCharWhitespace
            };
          }
          idx += 1;
        }
        tokens.push(token);
        return tokens;
      };
      exports.tokenize = tokenize;
      var colorTokens = (str, color) => {
        const tokens = (0, exports.tokenize)(str);
        return tokens.reduce((acc, { value, isWhitespace }) => acc + (isWhitespace ? value : color(value)), "");
      };
      var printExpected = (utils, diff) => diff.reduce((acc, diffObject) => {
        const operation = diffObject[0];
        const value = diffObject[1];
        if (operation === jest_diff_1.DIFF_EQUAL)
          return acc + colorTokens(value, utils.EXPECTED_COLOR);
        if (operation === jest_diff_1.DIFF_DELETE)
          return acc + colorTokens(value, (str) => utils.INVERTED_COLOR(utils.EXPECTED_COLOR(str)));
        return acc;
      }, "");
      exports.printExpected = printExpected;
      var printReceived = (utils, diff) => diff.reduce((acc, diffObject) => {
        const operation = diffObject[0];
        const value = diffObject[1];
        if (operation === jest_diff_1.DIFF_EQUAL)
          return acc + colorTokens(value, utils.RECEIVED_COLOR);
        if (operation === jest_diff_1.DIFF_INSERT)
          return acc + colorTokens(value, (str) => utils.INVERTED_COLOR(utils.RECEIVED_COLOR(str)));
        return acc;
      }, "");
      exports.printReceived = printReceived;
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toEqualIgnoringWhitespace.js
  var require_toEqualIgnoringWhitespace = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toEqualIgnoringWhitespace.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toEqualIgnoringWhitespace = toEqualIgnoringWhitespace;
      var jest_diff_1 = require_build4();
      var print_1 = require_print();
      var removeWhitespace = (str) => str.trim().replace(/\s+/g, "");
      var getDiff = (received, expected) => {
        const diff = (0, jest_diff_1.diffStringsRaw)(expected, received, false);
        diff.forEach((diffObject) => {
          if (diffObject[1].trim())
            return;
          diffObject[0] = jest_diff_1.DIFF_EQUAL;
        });
        return diff;
      };
      function toEqualIgnoringWhitespace(actual, expected) {
        const { matcherHint, EXPECTED_COLOR } = this.utils;
        const pass = typeof actual === "string" && removeWhitespace(actual) === removeWhitespace(expected);
        return {
          pass,
          message: pass ? () => matcherHint(".not.toEqualIgnoringWhitespace") + `

Expected values to not be equal while ignoring white-space (using ===):
Expected: not  ${EXPECTED_COLOR(expected)}

` : () => {
            const diff = getDiff(String(actual), expected);
            return matcherHint(".toEqualIgnoringWhitespace") + `

Expected values to be equal while ignoring white-space (using ===):
Expected:
  ${(0, print_1.printExpected)(this.utils, diff)}

Received:
  ${(0, print_1.printReceived)(this.utils, diff)}`;
          }
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toPartiallyContain.js
  var require_toPartiallyContain = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toPartiallyContain.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toPartiallyContain = toPartiallyContain;
      var utils_1 = require_utils();
      function toPartiallyContain(actual, expected) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const pass = Array.isArray(actual) && Array.isArray([expected]) && [expected].every((partial) => actual.some((value) => typeof partial === "object" && partial != null && Object.entries(partial).every((entry) => (
          // @ts-expect-error OK to have implicit any for this.equals
          (0, utils_1.containsEntry)((a, b) => this.equals(a, b, this.customTesters), value, entry)
        ))));
        return {
          pass,
          message: () => pass ? matcherHint(".not.toPartiallyContain") + `

Expected array not to partially contain:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}` : matcherHint(".toPartiallyContain") + `

Expected array to partially contain:
  ${printExpected(expected)}
Received:
  ${printReceived(actual)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeInRange.js
  var require_toBeInRange = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/toBeInRange.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toBeInRange = toBeInRange;
      function toBeInRange(actual, min, max) {
        const { printReceived, printExpected, matcherHint } = this.utils;
        const element = actual.find((option) => {
          if (typeof option === "bigint" && typeof min === "bigint" && typeof max === "bigint") {
            return option < min || option >= max;
          }
          return option < min || option >= max;
        });
        const pass = element === void 0;
        return {
          pass,
          message: () => pass ? matcherHint(".not.toBeInRange") + `

Expected Array to not be in range ${printExpected(min)}, ${printExpected(max)}
Received:
  ${printReceived(actual)}` : matcherHint(".toBeInRange") + `

Expected: Array elements to be in range (${printExpected(min)}, ${printExpected(max)})
Received: Array element out of range ${printReceived(element)}`
        };
      }
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/index.js
  var require_matchers = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/matchers/index.js"(exports) {
      "use strict";
      Object.defineProperty(exports, "__esModule", { value: true });
      exports.toContainValue = exports.toContainKeys = exports.toContainKey = exports.toContainEntry = exports.toContainEntries = exports.toContainAnyValues = exports.toContainAnyKeys = exports.toContainAnyEntries = exports.toContainAllValues = exports.toContainAllKeys = exports.toContainAllEntries = exports.toChangeTo = exports.toChangeBy = exports.toChange = exports.toBeWithin = exports.toBeValidDate = exports.toBeTrue = exports.toBeSymbol = exports.toBeString = exports.toBeSealed = exports.toBePositive = exports.toBeOneOf = exports.toBeOdd = exports.toBeObject = exports.toBeNumber = exports.toBeNil = exports.toBeNegative = exports.toBeNaN = exports.toBeInteger = exports.toBeHexadecimal = exports.toBeFunction = exports.toBeFrozen = exports.toBeFinite = exports.toBeFalse = exports.toBeExtensible = exports.toBeEven = exports.toBeEmptyObject = exports.toBeEmpty = exports.toBeDateString = exports.toBeDate = exports.toBeBoolean = exports.toBeBigInt = exports.toBeBetween = exports.toBeBeforeOrEqualTo = exports.toBeBefore = exports.toBeArrayOfSize = exports.toBeArray = exports.toBeAfterOrEqualTo = exports.toBeAfter = exports.pass = void 0;
      exports.toBeInRange = exports.toPartiallyContain = exports.toEqualIgnoringWhitespace = exports.toThrowWithMessage = exports.toStartWith = exports.toSatisfyAny = exports.toSatisfyAll = exports.toSatisfy = exports.toResolve = exports.toReject = exports.toIncludeSameMembers = exports.toIncludeRepeated = exports.toIncludeMultiple = exports.toIncludeAnyMembers = exports.toIncludeSamePartialMembers = exports.toIncludeAllPartialMembers = exports.toIncludeAllMembers = exports.toInclude = exports.toHaveBeenCalledExactlyOnceWith = exports.toHaveBeenCalledOnce = exports.toHaveBeenCalledBefore = exports.toHaveBeenCalledAfter = exports.toEqualCaseInsensitive = exports.toEndWith = exports.toContainValues = void 0;
      var fail_1 = require_fail();
      Object.defineProperty(exports, "fail", { enumerable: true, get: function() {
        return fail_1.fail;
      } });
      var pass_1 = require_pass();
      Object.defineProperty(exports, "pass", { enumerable: true, get: function() {
        return pass_1.pass;
      } });
      var toBeAfter_1 = require_toBeAfter();
      Object.defineProperty(exports, "toBeAfter", { enumerable: true, get: function() {
        return toBeAfter_1.toBeAfter;
      } });
      var toBeAfterOrEqualTo_1 = require_toBeAfterOrEqualTo();
      Object.defineProperty(exports, "toBeAfterOrEqualTo", { enumerable: true, get: function() {
        return toBeAfterOrEqualTo_1.toBeAfterOrEqualTo;
      } });
      var toBeArray_1 = require_toBeArray();
      Object.defineProperty(exports, "toBeArray", { enumerable: true, get: function() {
        return toBeArray_1.toBeArray;
      } });
      var toBeArrayOfSize_1 = require_toBeArrayOfSize();
      Object.defineProperty(exports, "toBeArrayOfSize", { enumerable: true, get: function() {
        return toBeArrayOfSize_1.toBeArrayOfSize;
      } });
      var toBeBefore_1 = require_toBeBefore();
      Object.defineProperty(exports, "toBeBefore", { enumerable: true, get: function() {
        return toBeBefore_1.toBeBefore;
      } });
      var toBeBeforeOrEqualTo_1 = require_toBeBeforeOrEqualTo();
      Object.defineProperty(exports, "toBeBeforeOrEqualTo", { enumerable: true, get: function() {
        return toBeBeforeOrEqualTo_1.toBeBeforeOrEqualTo;
      } });
      var toBeBetween_1 = require_toBeBetween();
      Object.defineProperty(exports, "toBeBetween", { enumerable: true, get: function() {
        return toBeBetween_1.toBeBetween;
      } });
      var toBeBigInt_1 = require_toBeBigInt();
      Object.defineProperty(exports, "toBeBigInt", { enumerable: true, get: function() {
        return toBeBigInt_1.toBeBigInt;
      } });
      var toBeBoolean_1 = require_toBeBoolean();
      Object.defineProperty(exports, "toBeBoolean", { enumerable: true, get: function() {
        return toBeBoolean_1.toBeBoolean;
      } });
      var toBeDate_1 = require_toBeDate();
      Object.defineProperty(exports, "toBeDate", { enumerable: true, get: function() {
        return toBeDate_1.toBeDate;
      } });
      var toBeDateString_1 = require_toBeDateString();
      Object.defineProperty(exports, "toBeDateString", { enumerable: true, get: function() {
        return toBeDateString_1.toBeDateString;
      } });
      var toBeEmpty_1 = require_toBeEmpty();
      Object.defineProperty(exports, "toBeEmpty", { enumerable: true, get: function() {
        return toBeEmpty_1.toBeEmpty;
      } });
      var toBeEmptyObject_1 = require_toBeEmptyObject();
      Object.defineProperty(exports, "toBeEmptyObject", { enumerable: true, get: function() {
        return toBeEmptyObject_1.toBeEmptyObject;
      } });
      var toBeEven_1 = require_toBeEven();
      Object.defineProperty(exports, "toBeEven", { enumerable: true, get: function() {
        return toBeEven_1.toBeEven;
      } });
      var toBeExtensible_1 = require_toBeExtensible();
      Object.defineProperty(exports, "toBeExtensible", { enumerable: true, get: function() {
        return toBeExtensible_1.toBeExtensible;
      } });
      var toBeFalse_1 = require_toBeFalse();
      Object.defineProperty(exports, "toBeFalse", { enumerable: true, get: function() {
        return toBeFalse_1.toBeFalse;
      } });
      var toBeFinite_1 = require_toBeFinite();
      Object.defineProperty(exports, "toBeFinite", { enumerable: true, get: function() {
        return toBeFinite_1.toBeFinite;
      } });
      var toBeFrozen_1 = require_toBeFrozen();
      Object.defineProperty(exports, "toBeFrozen", { enumerable: true, get: function() {
        return toBeFrozen_1.toBeFrozen;
      } });
      var toBeFunction_1 = require_toBeFunction();
      Object.defineProperty(exports, "toBeFunction", { enumerable: true, get: function() {
        return toBeFunction_1.toBeFunction;
      } });
      var toBeHexadecimal_1 = require_toBeHexadecimal();
      Object.defineProperty(exports, "toBeHexadecimal", { enumerable: true, get: function() {
        return toBeHexadecimal_1.toBeHexadecimal;
      } });
      var toBeInteger_1 = require_toBeInteger();
      Object.defineProperty(exports, "toBeInteger", { enumerable: true, get: function() {
        return toBeInteger_1.toBeInteger;
      } });
      var toBeNaN_1 = require_toBeNaN();
      Object.defineProperty(exports, "toBeNaN", { enumerable: true, get: function() {
        return toBeNaN_1.toBeNaN;
      } });
      var toBeNegative_1 = require_toBeNegative();
      Object.defineProperty(exports, "toBeNegative", { enumerable: true, get: function() {
        return toBeNegative_1.toBeNegative;
      } });
      var toBeNil_1 = require_toBeNil();
      Object.defineProperty(exports, "toBeNil", { enumerable: true, get: function() {
        return toBeNil_1.toBeNil;
      } });
      var toBeNumber_1 = require_toBeNumber();
      Object.defineProperty(exports, "toBeNumber", { enumerable: true, get: function() {
        return toBeNumber_1.toBeNumber;
      } });
      var toBeObject_1 = require_toBeObject();
      Object.defineProperty(exports, "toBeObject", { enumerable: true, get: function() {
        return toBeObject_1.toBeObject;
      } });
      var toBeOdd_1 = require_toBeOdd();
      Object.defineProperty(exports, "toBeOdd", { enumerable: true, get: function() {
        return toBeOdd_1.toBeOdd;
      } });
      var toBeOneOf_1 = require_toBeOneOf();
      Object.defineProperty(exports, "toBeOneOf", { enumerable: true, get: function() {
        return toBeOneOf_1.toBeOneOf;
      } });
      var toBePositive_1 = require_toBePositive();
      Object.defineProperty(exports, "toBePositive", { enumerable: true, get: function() {
        return toBePositive_1.toBePositive;
      } });
      var toBeSealed_1 = require_toBeSealed();
      Object.defineProperty(exports, "toBeSealed", { enumerable: true, get: function() {
        return toBeSealed_1.toBeSealed;
      } });
      var toBeString_1 = require_toBeString();
      Object.defineProperty(exports, "toBeString", { enumerable: true, get: function() {
        return toBeString_1.toBeString;
      } });
      var toBeSymbol_1 = require_toBeSymbol();
      Object.defineProperty(exports, "toBeSymbol", { enumerable: true, get: function() {
        return toBeSymbol_1.toBeSymbol;
      } });
      var toBeTrue_1 = require_toBeTrue();
      Object.defineProperty(exports, "toBeTrue", { enumerable: true, get: function() {
        return toBeTrue_1.toBeTrue;
      } });
      var toBeValidDate_1 = require_toBeValidDate();
      Object.defineProperty(exports, "toBeValidDate", { enumerable: true, get: function() {
        return toBeValidDate_1.toBeValidDate;
      } });
      var toBeWithin_1 = require_toBeWithin();
      Object.defineProperty(exports, "toBeWithin", { enumerable: true, get: function() {
        return toBeWithin_1.toBeWithin;
      } });
      var toChange_1 = require_toChange();
      Object.defineProperty(exports, "toChange", { enumerable: true, get: function() {
        return toChange_1.toChange;
      } });
      var toChangeBy_1 = require_toChangeBy();
      Object.defineProperty(exports, "toChangeBy", { enumerable: true, get: function() {
        return toChangeBy_1.toChangeBy;
      } });
      var toChangeTo_1 = require_toChangeTo();
      Object.defineProperty(exports, "toChangeTo", { enumerable: true, get: function() {
        return toChangeTo_1.toChangeTo;
      } });
      var toContainAllEntries_1 = require_toContainAllEntries();
      Object.defineProperty(exports, "toContainAllEntries", { enumerable: true, get: function() {
        return toContainAllEntries_1.toContainAllEntries;
      } });
      var toContainAllKeys_1 = require_toContainAllKeys();
      Object.defineProperty(exports, "toContainAllKeys", { enumerable: true, get: function() {
        return toContainAllKeys_1.toContainAllKeys;
      } });
      var toContainAllValues_1 = require_toContainAllValues();
      Object.defineProperty(exports, "toContainAllValues", { enumerable: true, get: function() {
        return toContainAllValues_1.toContainAllValues;
      } });
      var toContainAnyEntries_1 = require_toContainAnyEntries();
      Object.defineProperty(exports, "toContainAnyEntries", { enumerable: true, get: function() {
        return toContainAnyEntries_1.toContainAnyEntries;
      } });
      var toContainAnyKeys_1 = require_toContainAnyKeys();
      Object.defineProperty(exports, "toContainAnyKeys", { enumerable: true, get: function() {
        return toContainAnyKeys_1.toContainAnyKeys;
      } });
      var toContainAnyValues_1 = require_toContainAnyValues();
      Object.defineProperty(exports, "toContainAnyValues", { enumerable: true, get: function() {
        return toContainAnyValues_1.toContainAnyValues;
      } });
      var toContainEntries_1 = require_toContainEntries();
      Object.defineProperty(exports, "toContainEntries", { enumerable: true, get: function() {
        return toContainEntries_1.toContainEntries;
      } });
      var toContainEntry_1 = require_toContainEntry();
      Object.defineProperty(exports, "toContainEntry", { enumerable: true, get: function() {
        return toContainEntry_1.toContainEntry;
      } });
      var toContainKey_1 = require_toContainKey();
      Object.defineProperty(exports, "toContainKey", { enumerable: true, get: function() {
        return toContainKey_1.toContainKey;
      } });
      var toContainKeys_1 = require_toContainKeys();
      Object.defineProperty(exports, "toContainKeys", { enumerable: true, get: function() {
        return toContainKeys_1.toContainKeys;
      } });
      var toContainValue_1 = require_toContainValue();
      Object.defineProperty(exports, "toContainValue", { enumerable: true, get: function() {
        return toContainValue_1.toContainValue;
      } });
      var toContainValues_1 = require_toContainValues();
      Object.defineProperty(exports, "toContainValues", { enumerable: true, get: function() {
        return toContainValues_1.toContainValues;
      } });
      var toEndWith_1 = require_toEndWith();
      Object.defineProperty(exports, "toEndWith", { enumerable: true, get: function() {
        return toEndWith_1.toEndWith;
      } });
      var toEqualCaseInsensitive_1 = require_toEqualCaseInsensitive();
      Object.defineProperty(exports, "toEqualCaseInsensitive", { enumerable: true, get: function() {
        return toEqualCaseInsensitive_1.toEqualCaseInsensitive;
      } });
      var toHaveBeenCalledAfter_1 = require_toHaveBeenCalledAfter();
      Object.defineProperty(exports, "toHaveBeenCalledAfter", { enumerable: true, get: function() {
        return toHaveBeenCalledAfter_1.toHaveBeenCalledAfter;
      } });
      var toHaveBeenCalledBefore_1 = require_toHaveBeenCalledBefore();
      Object.defineProperty(exports, "toHaveBeenCalledBefore", { enumerable: true, get: function() {
        return toHaveBeenCalledBefore_1.toHaveBeenCalledBefore;
      } });
      var toHaveBeenCalledOnce_1 = require_toHaveBeenCalledOnce();
      Object.defineProperty(exports, "toHaveBeenCalledOnce", { enumerable: true, get: function() {
        return toHaveBeenCalledOnce_1.toHaveBeenCalledOnce;
      } });
      var toHaveBeenCalledExactlyOnceWith_1 = require_toHaveBeenCalledExactlyOnceWith();
      Object.defineProperty(exports, "toHaveBeenCalledExactlyOnceWith", { enumerable: true, get: function() {
        return toHaveBeenCalledExactlyOnceWith_1.toHaveBeenCalledExactlyOnceWith;
      } });
      var toInclude_1 = require_toInclude();
      Object.defineProperty(exports, "toInclude", { enumerable: true, get: function() {
        return toInclude_1.toInclude;
      } });
      var toIncludeAllMembers_1 = require_toIncludeAllMembers();
      Object.defineProperty(exports, "toIncludeAllMembers", { enumerable: true, get: function() {
        return toIncludeAllMembers_1.toIncludeAllMembers;
      } });
      var toIncludeAllPartialMembers_1 = require_toIncludeAllPartialMembers();
      Object.defineProperty(exports, "toIncludeAllPartialMembers", { enumerable: true, get: function() {
        return toIncludeAllPartialMembers_1.toIncludeAllPartialMembers;
      } });
      var toIncludeSamePartialMembers_1 = require_toIncludeSamePartialMembers();
      Object.defineProperty(exports, "toIncludeSamePartialMembers", { enumerable: true, get: function() {
        return toIncludeSamePartialMembers_1.toIncludeSamePartialMembers;
      } });
      var toIncludeAnyMembers_1 = require_toIncludeAnyMembers();
      Object.defineProperty(exports, "toIncludeAnyMembers", { enumerable: true, get: function() {
        return toIncludeAnyMembers_1.toIncludeAnyMembers;
      } });
      var toIncludeMultiple_1 = require_toIncludeMultiple();
      Object.defineProperty(exports, "toIncludeMultiple", { enumerable: true, get: function() {
        return toIncludeMultiple_1.toIncludeMultiple;
      } });
      var toIncludeRepeated_1 = require_toIncludeRepeated();
      Object.defineProperty(exports, "toIncludeRepeated", { enumerable: true, get: function() {
        return toIncludeRepeated_1.toIncludeRepeated;
      } });
      var toIncludeSameMembers_1 = require_toIncludeSameMembers();
      Object.defineProperty(exports, "toIncludeSameMembers", { enumerable: true, get: function() {
        return toIncludeSameMembers_1.toIncludeSameMembers;
      } });
      var toReject_1 = require_toReject();
      Object.defineProperty(exports, "toReject", { enumerable: true, get: function() {
        return toReject_1.toReject;
      } });
      var toResolve_1 = require_toResolve();
      Object.defineProperty(exports, "toResolve", { enumerable: true, get: function() {
        return toResolve_1.toResolve;
      } });
      var toSatisfy_1 = require_toSatisfy();
      Object.defineProperty(exports, "toSatisfy", { enumerable: true, get: function() {
        return toSatisfy_1.toSatisfy;
      } });
      var toSatisfyAll_1 = require_toSatisfyAll();
      Object.defineProperty(exports, "toSatisfyAll", { enumerable: true, get: function() {
        return toSatisfyAll_1.toSatisfyAll;
      } });
      var toSatisfyAny_1 = require_toSatisfyAny();
      Object.defineProperty(exports, "toSatisfyAny", { enumerable: true, get: function() {
        return toSatisfyAny_1.toSatisfyAny;
      } });
      var toStartWith_1 = require_toStartWith();
      Object.defineProperty(exports, "toStartWith", { enumerable: true, get: function() {
        return toStartWith_1.toStartWith;
      } });
      var toThrowWithMessage_1 = require_toThrowWithMessage();
      Object.defineProperty(exports, "toThrowWithMessage", { enumerable: true, get: function() {
        return toThrowWithMessage_1.toThrowWithMessage;
      } });
      var toEqualIgnoringWhitespace_1 = require_toEqualIgnoringWhitespace();
      Object.defineProperty(exports, "toEqualIgnoringWhitespace", { enumerable: true, get: function() {
        return toEqualIgnoringWhitespace_1.toEqualIgnoringWhitespace;
      } });
      var toPartiallyContain_1 = require_toPartiallyContain();
      Object.defineProperty(exports, "toPartiallyContain", { enumerable: true, get: function() {
        return toPartiallyContain_1.toPartiallyContain;
      } });
      var toBeInRange_1 = require_toBeInRange();
      Object.defineProperty(exports, "toBeInRange", { enumerable: true, get: function() {
        return toBeInRange_1.toBeInRange;
      } });
    }
  });

  // tests/data/plugin_matchers/node_modules/jest-extended/dist/index.js
  var require_dist = __commonJS({
    "tests/data/plugin_matchers/node_modules/jest-extended/dist/index.js"(exports) {
      "use strict";
      var __createBinding = exports && exports.__createBinding || (Object.create ? (function(o, m, k, k2) {
        if (k2 === void 0) k2 = k;
        var desc = Object.getOwnPropertyDescriptor(m, k);
        if (!desc || ("get" in desc ? !m.__esModule : desc.writable || desc.configurable)) {
          desc = { enumerable: true, get: function() {
            return m[k];
          } };
        }
        Object.defineProperty(o, k2, desc);
      }) : (function(o, m, k, k2) {
        if (k2 === void 0) k2 = k;
        o[k2] = m[k];
      }));
      var __exportStar = exports && exports.__exportStar || function(m, exports2) {
        for (var p2 in m) if (p2 !== "default" && !Object.prototype.hasOwnProperty.call(exports2, p2)) __createBinding(exports2, m, p2);
      };
      Object.defineProperty(exports, "__esModule", { value: true });
      __exportStar(require_matchers(), exports);
    }
  });

  // tests/data/plugin_matchers/pinned-extended.js
  var p = __toESM(require_dist());
  var expect = globalThis.__ttPluginExpect || globalThis.expect;
  expect.extend(p);
})();

installed.extended = true;
})();
