"use strict";
var __getOwnPropNames = Object.getOwnPropertyNames;
var __commonJS = (cb, mod) => function __require() {
  try {
    return mod || (0, cb[__getOwnPropNames(cb)[0]])((mod = { exports: {} }).exports, mod), mod.exports;
  } catch (e) {
    throw mod = 0, e;
  }
};

// fixtures/plugin-mocks/node_modules/jest-date-mock/lib/date.js
var require_date = __commonJS({
  "fixtures/plugin-mocks/node_modules/jest-date-mock/lib/date.js"(exports2) {
    "use strict";
    Object.defineProperty(exports2, "__esModule", {
      value: true
    });
    exports2.now = exports2.clear = exports2.advanceTo = exports2.advanceBy = void 0;
    var DEFAULT = void 0;
    var nowDate = DEFAULT;
    var advanceBy = exports2.advanceBy = function advanceBy2(ms) {
      return nowDate = (nowDate === void 0 ? +/* @__PURE__ */ new Date() : nowDate) + (ms || 0);
    };
    var advanceTo = exports2.advanceTo = function advanceTo2(ms) {
      return nowDate = ms ? +new Date(ms) : 0;
    };
    var clear = exports2.clear = function clear2() {
      return nowDate = DEFAULT;
    };
    var now = exports2.now = function now2() {
      return nowDate;
    };
  }
});

// fixtures/plugin-mocks/node_modules/jest-date-mock/lib/mockDate.js
var require_mockDate = __commonJS({
  "fixtures/plugin-mocks/node_modules/jest-date-mock/lib/mockDate.js"(exports2) {
    "use strict";
    Object.defineProperty(exports2, "__esModule", {
      value: true
    });
    exports2.mockDateClass = void 0;
    var _date2 = require_date();
    function _construct(t, e, r) {
      if (_isNativeReflectConstruct()) return Reflect.construct.apply(null, arguments);
      var o = [null];
      o.push.apply(o, e);
      var p = new (t.bind.apply(t, o))();
      return r && _setPrototypeOf(p, r.prototype), p;
    }
    function _isNativeReflectConstruct() {
      try {
        var t = !Boolean.prototype.valueOf.call(Reflect.construct(Boolean, [], function() {
        }));
      } catch (t2) {
      }
      return (_isNativeReflectConstruct = function _isNativeReflectConstruct2() {
        return !!t;
      })();
    }
    function _setPrototypeOf(o, p) {
      _setPrototypeOf = Object.setPrototypeOf ? Object.setPrototypeOf.bind() : function _setPrototypeOf2(o2, p2) {
        o2.__proto__ = p2;
        return o2;
      };
      return _setPrototypeOf(o, p);
    }
    function _toConsumableArray(arr) {
      return _arrayWithoutHoles(arr) || _iterableToArray(arr) || _unsupportedIterableToArray(arr) || _nonIterableSpread();
    }
    function _nonIterableSpread() {
      throw new TypeError("Invalid attempt to spread non-iterable instance.\nIn order to be iterable, non-array objects must have a [Symbol.iterator]() method.");
    }
    function _unsupportedIterableToArray(o, minLen) {
      if (!o) return;
      if (typeof o === "string") return _arrayLikeToArray(o, minLen);
      var n = Object.prototype.toString.call(o).slice(8, -1);
      if (n === "Object" && o.constructor) n = o.constructor.name;
      if (n === "Map" || n === "Set") return Array.from(o);
      if (n === "Arguments" || /^(?:Ui|I)nt(?:8|16|32)(?:Clamped)?Array$/.test(n)) return _arrayLikeToArray(o, minLen);
    }
    function _iterableToArray(iter) {
      if (typeof Symbol !== "undefined" && iter[Symbol.iterator] != null || iter["@@iterator"] != null) return Array.from(iter);
    }
    function _arrayWithoutHoles(arr) {
      if (Array.isArray(arr)) return _arrayLikeToArray(arr);
    }
    function _arrayLikeToArray(arr, len) {
      if (len == null || len > arr.length) len = arr.length;
      for (var i = 0, arr2 = new Array(len); i < len; i++) arr2[i] = arr[i];
      return arr2;
    }
    var mockDateClass = exports2.mockDateClass = function mockDateClass2(D) {
      var mockNow = function mockNow2() {
        return (0, _date2.now)() === void 0 ? D.now() : (0, _date2.now)();
      };
      function Date2() {
        for (var _len = arguments.length, args = new Array(_len), _key = 0; _key < _len; _key++) {
          args[_key] = arguments[_key];
        }
        var dateArgs = args.length === 0 ? [mockNow()] : args;
        var instance = _construct(D, _toConsumableArray(dateArgs));
        Object.setPrototypeOf(instance, Object.getPrototypeOf(this));
        instance.constructor = Date2;
        return instance;
      }
      Date2.prototype = Object.create(D.prototype);
      Object.setPrototypeOf(Date2, D);
      Date2.now = function() {
        return mockNow();
      };
      Date2.__OriginalDate__ = D;
      Date2.current = function() {
        return D.now();
      };
      return Date2;
    };
  }
});

// fixtures/plugin-mocks/node_modules/jest-date-mock/lib/index.js
Object.defineProperty(exports, "__esModule", {
  value: true
});
Object.defineProperty(exports, "advanceBy", {
  enumerable: true,
  get: function get() {
    return _date.advanceBy;
  }
});
Object.defineProperty(exports, "advanceTo", {
  enumerable: true,
  get: function get2() {
    return _date.advanceTo;
  }
});
Object.defineProperty(exports, "clear", {
  enumerable: true,
  get: function get3() {
    return _date.clear;
  }
});
exports.version = void 0;
var _date = require_date();
var _mockDate = require_mockDate();
var dateClass = (0, _mockDate.mockDateClass)(Date);
if (global.window) {
  global.window.Date = dateClass;
} else {
  global.Date = dateClass;
}
var version = exports.version = "1.0.10";
