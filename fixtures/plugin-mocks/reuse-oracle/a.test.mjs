import {test, expect} from 'vitest';
import {advanceTo} from 'jest-date-mock';
import 'jest-localstorage-mock';
test('reuse clock '+Date.now()+' storage '+localStorage.length,()=>{advanceTo(17);localStorage.setItem('leak','yes');expect(Date.now()).toBe(17);});
