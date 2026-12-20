import base from './vitest.config.mjs';
import {fileURLToPath} from 'node:url';
const file = name => fileURLToPath(new URL('../../vendor/plugin-mocks/'+name, import.meta.url));
export default { ...base, resolve:{alias: [
 {find:'jest-date-mock',replacement:file('jest-date-mock.cjs')},
 {find:'jest-localstorage-mock',replacement:file('jest-localstorage-mock.cjs')},
 {find:'jest-fetch-mock',replacement:file('jest-fetch-mock.cjs')},
 {find:'vitest-fetch-mock',replacement:file('vitest-fetch-mock.mjs')},
 {find:'@fetch-mock/vitest',replacement:file('fetch-mock-vitest.mjs')},
]} };
