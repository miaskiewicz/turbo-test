import 'reflect-metadata';
let captured: unknown;
function field(target: object, key: string) {
  captured = Reflect.getMetadata('design:type', target, key);
  if (captured !== Number) throw new Error('inherited decorator metadata missing');
}
class Model {
  @field
  score!: number;
}
test('inherited TypeScript metadata keeps Number and class shape', () => {
  expect(captured).toBe(Number);
  expect(new Model()).toBeInstanceOf(Model);
});
