export default { test: { globals: true, setupFiles: ['./setup.mjs'], environment: 'node', include: ['*.vitest.test.mjs', 'shared.test.cjs'], maxWorkers: 1 } };
