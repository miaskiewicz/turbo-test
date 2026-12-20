import { mockDeep } from 'vitest-mock-extended';
declare function test(name: string, fn: () => void | Promise<void>): void;
test('ambient types leave runtime package resolution intact', async () => {
 const m = mockDeep<{ nested: { load(id: string): Promise<number> } }>();
 m.nested.load.calledWith('ok').mockResolvedValue(4);
 const result: number = await m.nested.load('ok');
 if (result !== 4) throw new Error('wrong runtime mock result');
});
