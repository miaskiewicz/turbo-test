const { pathsToModuleNameMapper } = require('ts-jest');
const { compilerOptions } = require('./tsconfig.base.json');
module.exports = () => ({
  testEnvironment: 'node',
  testMatch: ['**/mapper.test.ts'],
  moduleNameMapper: { ...pathsToModuleNameMapper(compilerOptions.paths, { prefix: '<rootDir>/' }) },
  transform: { '^.+\\.tsx?$': ['ts-jest', { tsconfig: './tsconfig.json', diagnostics: false }] },
});
