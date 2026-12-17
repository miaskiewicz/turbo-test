// Strict backend Response checks only for the explicit fetch adapter mode.
function __ttFetchMockEnabled() {
  const flag = globalThis.process?.env?.TURBO_FETCH_MOCK;
  return flag === '1' || flag === 'true';
}
function __ttMockResponseInit(init) {
  if (init == null || typeof init === 'object' || typeof init === 'function') return;
  throw new TypeError('Response constructor: Expected init to be an object.');
}
function __ttMockUnsignedShort(value) {
  const number = Number(value);
  return Number.isFinite(number) ? Math.trunc(number) % 65536 : 0;
}
function __ttMockResponseStatus(init, body) {
  __ttMockResponseInit(init);
  const value = init == null ? undefined : init.status;
  const status = value === undefined ? 200 : __ttMockUnsignedShort(value);
  if (status < 200 || status > 599) throw new RangeError('init["status"] must be in the range of 200 to 599, inclusive.');
  __ttMockResponseBody(status, body);
  return status;
}
function __ttMockResponseBody(status, body) {
  if (body != null && [204, 205, 304].includes(status)) throw new TypeError(`Response constructor: Invalid response status code ${status}`);
}
