// @vitest-environment jsdom
import React, { act, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { writeFileSync } from 'node:fs';
import { it, expect } from 'vitest';
import { captureDOM } from '@miaskiewicz/turbo-test/raster';

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

function StatusCard() {
  const [failed, setFailed] = useState(false);
  return React.createElement('article', { className: `card ${failed ? 'failed' : 'ready'}` },
    React.createElement('h2', null, failed ? 'Validation failed' : 'Ready to validate'),
    React.createElement('p', { id: 'status' }, failed ? 'Action completed: review required.' : 'No action has run yet.'),
    // This restricted first milestone paints ordinary containers, not native controls.
    React.createElement('div', { role: 'button', tabIndex: 0, className: 'action', onClick: () => setFailed(true) }, 'Run validation'),
  );
}

const options = {
  viewport: { width: 360, height: 200 },
  css: 'body{margin:0;background:#ffffff;font-family:sans-serif}.card{margin:12px;padding:16px;border:2px solid #155e32;width:296px;height:140px;background:#e5f8eb;color:#155e32}.failed{background:#ffe4e6;color:#9f1239;border-color:#9f1239}h2{margin:0;font-size:22px}p{font-size:14px}.action{margin-top:18px;padding:8px;background:#ffffff;border:1px solid #777777;font-size:14px}',
};

function checkPng(png) {
  expect(Array.from(png.slice(0, 8))).toEqual([137, 80, 78, 71, 13, 10, 26, 10]);
  const view = new DataView(png.buffer, png.byteOffset, png.byteLength);
  expect([view.getUint32(16), view.getUint32(20)]).toEqual([360, 200]);
}

it('paints a real React component before and after a click action', async () => {
  document.body.innerHTML = '<div id="root"></div>';
  const root = createRoot(document.getElementById('root'));
  try {
    await act(async () => root.render(React.createElement(StatusCard)));
    expect(document.getElementById('status').textContent).toBe('No action has run yet.');
    const beforePending = captureDOM(document, options);
    // Click synchronously before the capture's paint microtask; the snapshot must stay green.
    act(() => document.querySelector('[role="button"]').click());
    expect(document.getElementById('status').textContent).toBe('Action completed: review required.');
    const before = await beforePending;
    const after = await captureDOM(document, options);
    checkPng(before);
    checkPng(after);
    expect(Array.from(before)).not.toEqual(Array.from(after));
    expect(Array.from(after)).toEqual(Array.from(await captureDOM(document, options)));
    writeFileSync('/private/tmp/tt-raster-component-before.png', before);
    writeFileSync('/private/tmp/tt-raster-component-after.png', after);
  } finally {
    act(() => root.unmount());
  }
});
