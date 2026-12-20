const domMatchers = require('@testing-library/jest-dom/matchers');
const extendedMatchers = require('jest-extended');
const emotion = require('@emotion/jest');
expect.extend(extendedMatchers);
expect.extend(domMatchers);
expect.extend(emotion.matchers);

require('./checks.cjs')();
