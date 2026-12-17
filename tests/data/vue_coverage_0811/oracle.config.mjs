import vue from '@vitejs/plugin-vue';
export default {
  plugins: [vue()],
  test: {
    environment: 'node', include: ['coverage.test.mjs'],
    coverage: { provider: 'v8', enabled: true, include: ['Inline.vue', 'External.vue', 'template.html'], reporter: ['lcov', 'json-summary'], reportsDirectory: './coverage-oracle' },
  },
};
