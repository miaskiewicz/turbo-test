import { expect, it, vi } from 'vitest';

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

it('validates frame callbacks and preserves their window and clock', async () => {
  for (const invalid of [undefined, null, 1, {}, 'callback']) {
    expect(() => requestAnimationFrame(invalid)).toThrow(TypeError);
  }
  const originalNow = performance.now;
  let receiver;
  let timestamp;
  try {
    timestamp = await new Promise(resolve => {
      requestAnimationFrame(function (time) {
        receiver = this;
        performance.now = originalNow;
        resolve(time);
      });
      performance.now = () => { throw new Error('page replaced the clock'); };
    });
  } finally {
    performance.now = originalNow;
  }
  expect(receiver).toBe(globalThis);
  expect(timestamp).toBeGreaterThan(0);
});

it('frame timestamps follow the fake performance clock', () => {
  vi.useFakeTimers();
  vi.advanceTimersByTime(5);
  try {
    let timestamp;
    requestAnimationFrame(time => { timestamp = time; });
    performance.now = () => { throw new Error('page replaced the fake clock'); };
    vi.advanceTimersToNextFrame();
    expect(timestamp).toBe(16);
  } finally {
    vi.useRealTimers();
  }
});
