import { expect, it } from 'vitest';

it('recursive animation frames leave room for a later timer', async () => {
  const timestamps = [];
  let handle;
  let running = true;
  const frame = timestamp => {
    timestamps.push(timestamp);
    if (running && timestamps.length < 200) handle = requestAnimationFrame(frame);
  };
  handle = requestAnimationFrame(frame);
  await new Promise(resolve => setTimeout(resolve, 50));
  running = false;
  cancelAnimationFrame(handle);
  expect(timestamps.length).toBeGreaterThan(0);
  expect(timestamps.length).toBeLessThan(200);
  expect(timestamps[0]).toBeGreaterThan(0);
  expect(timestamps.every((value, index) => Number.isFinite(value)
    && (index === 0 || value > timestamps[index - 1]))).toBe(true);
});

it('cancelled animation frames do not invoke their callbacks', async () => {
  let calls = 0;
  const handle = requestAnimationFrame(() => { calls++; });
  cancelAnimationFrame(handle);
  await new Promise(resolve => setTimeout(resolve, 50));
  expect(calls).toBe(0);
});
