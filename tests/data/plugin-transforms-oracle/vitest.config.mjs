import react from '@vitejs/plugin-react';
import paths from 'vite-tsconfig-paths';
export default { plugins: [paths(), react()], test: { environment: 'node', include: ['react.test.tsx'] } };
