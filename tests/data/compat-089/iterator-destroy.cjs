const { Readable, Transform } = require('node:stream');
test('explicit destroy in loop body is not called again by iterator cleanup', async () => {
  const stream = Readable.from([Buffer.from('data')]);
  const destroy = jest.spyOn(stream, 'destroy');
  await expect((async () => {
    for await (const chunk of stream) { stream.destroy(); throw new Error('stop'); }
  })()).rejects.toThrow('stop');
  expect(destroy).toHaveBeenCalledTimes(1);
});
test('producer error remains an observed iterator rejection', async () => {
  const source = Readable.from([Buffer.from('data')]);
  const target = new Transform({ transform(chunk, encoding, done) { done(new Error('size exceeded')); } });
  source.pipe(target);
  await expect((async () => { for await (const chunk of target) {} })()).rejects.toThrow('size exceeded');
});
