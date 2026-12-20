import { test, expect } from 'vitest';
import { createSSRApp } from 'vue';
import { renderToString } from '@vue/server-renderer';
import Compat from './Compat.vue';
import Module from './Module.vue';
test('external Pug, Sass and CSS-module SFC matches Vite Vue rendering', async () => {
  const html = await renderToString(createSSRApp(Compat));
  expect(html).toMatch(/<section[^>]*><p[^>]*>works &amp; real<\/p><\/section>/);
  expect(Compat.__cssModules.$style.red).toMatch(/^_red_/);
  const moduleHtml = await renderToString(createSSRApp(Module));
  expect(moduleHtml).toContain('class="' + Module.__cssModules.$style.red + '"');
});
