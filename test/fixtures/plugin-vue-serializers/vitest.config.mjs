import vue from '@vitejs/plugin-vue';
export default { plugins: [vue()], test: { environment: 'node', include: ['serializers.test.mjs', 'compat.test.mjs'], css: { include: [/.+/] } } };
