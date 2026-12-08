// Upstream DOM RC repro: both pass with the Node environment.
test('TextDecoder accepts UTF-16LE', () => {
  expect(new TextDecoder('utf-16le').decode(new Uint8Array([0x41, 0]))).toBe('A');
});
test('TextDecoder accepts Windows-1252', () => {
  expect(new TextDecoder('windows-1252').decode(new Uint8Array([0xe9, 0x80]))).toBe('é€');
});
