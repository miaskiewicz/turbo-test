module.exports = {
  testEnvironment: 'node',
  testMatch: ['**/diagnostics.test.ts'],
  transform: { '^.+\\.ts$': ['ts-jest', { tsconfig: '<rootDir>/tsconfig.check.json', diagnostics: true }] },
};
