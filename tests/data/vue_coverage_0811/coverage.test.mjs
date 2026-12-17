import { test, expect } from 'vitest';
import { createSSRApp } from 'vue';
import { renderToString } from '@vue/server-renderer';
import Inline, { choose } from './Inline.vue';
import External from './External.vue';
await Promise.resolve();
for (const shown of [true, false]) {
  test('inline script and template ' + shown, async () => {
    expect(choose(shown)).toBe(shown ? 'yes' : 'no');
    const html = await renderToString(createSSRApp(Inline, { shown }));
    expect(html).toContain(shown ? '>yes<' : '>no<');
  });
  test('external template ' + shown, async () => {
    const html = await renderToString(createSSRApp(External, { shown }));
    expect(html).toContain(shown ? 'external yes' : 'external no');
  });
}
