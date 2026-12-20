import { mockDeep } from 'vitest-mock-extended';
const m = mockDeep<{ nested: { load(id: string): Promise<number> } }>();
m.nested.load.calledWith('ok').mockResolvedValue(4);
// @ts-expect-error wrong argument
m.nested.load.calledWith(2);
// @ts-expect-error wrong async value
m.nested.load.mockResolvedValue('bad');
// @ts-expect-error unknown nested member
m.nested.missing();
