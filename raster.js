'use strict';

function rasterCallbacks() {
  const freeze = globalThis.__ttRasterFreeze;
  const paint = globalThis.__ttRasterPaint;
  if (typeof freeze !== 'function' || typeof paint !== 'function') {
    throw new Error('DOM capture requires a dom-raster build and TURBO_DOM_RASTER=1');
  }
  return { freeze, paint };
}

function validateKeys(options, allowed) {
  if (Object.keys(options).some((key) => !allowed.includes(key))) {
    throw new Error('DOM raster unsupported option');
  }
}

function viewportSize(viewport) {
  if (!viewport) throw new TypeError('DOM raster requires an integral viewport');
  const { width, height } = viewport;
  if (!Number.isInteger(width) || !Number.isInteger(height)) {
    throw new TypeError('DOM raster requires an integral viewport');
  }
  validateKeys(viewport, ['width', 'height']);
  if (Math.min(width, height) < 1 || Math.max(width, height) > 4096) {
    throw new RangeError('DOM raster viewport axes must be 1..4096');
  }
  if (width * height > 4194304) throw new RangeError('DOM raster pixel budget exceeded');
  return { width, height };
}

function rasterOptions(options) {
  if (!options) throw new TypeError('DOM raster requires explicit CSS');
  const css = options.css;
  if (typeof css !== 'string') throw new TypeError('DOM raster requires explicit CSS');
  validateKeys(options, ['css', 'viewport']);
  if (css.length > 1048576) throw new RangeError('DOM raster CSS exceeds 1 MiB budget');
  const forbidden = /@|\\|\/\*|\(|filter|mask|blend|transform|animation|transition|:(?:hover|focus|active|visited|checked|target|popover-open)/i;
  if (forbidden.test(css)) throw new Error('DOM raster unsupported CSS resource, dynamic state or paint effect');
  return { css, ...viewportSize(options.viewport) };
}

function captureDOM(document, options) {
  const { freeze, paint } = rasterCallbacks();
  const { css, width, height } = rasterOptions(options);
  const html = freeze(document, css, width, height);
  // Only owned frozen primitives cross this asynchronous boundary.
  return Promise.resolve().then(() => paint(html, css, width, height));
}

module.exports = { captureDOM };
