describe('group <&>', () => {
  test('pass "one"', () => expect(1).toBe(1));
  test('fail <script>', () => expect('a&b').toBe('c<d'));
  test.skip('skip', () => {});
  test.todo('todo');
});
