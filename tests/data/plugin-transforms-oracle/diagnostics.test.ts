declare function test(name: string, callback: () => void): void;
declare function expect(value: unknown): any;
const value: number = 'wrong';
test('native transpilation is not a type checker', () => expect(typeof value).toBe('string'));
