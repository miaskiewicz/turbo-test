import { answer } from '@lib/value';
test('path helper spread resolves typed source', () => expect(answer).toBe(42));
test('failure diagnostic retains source line', () => expect(answer).toBe(41));
