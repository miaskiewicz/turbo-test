// Consume real async streams, preserving split UTF-8 bytes and stream errors.
async function __consumeBuffer(stream) {
  const chunks = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  return Buffer.concat(chunks);
}
async function __consumeArrayBuffer(stream) {
  const bytes = await __consumeBuffer(stream);
  return bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
}
async function __consumeText(stream) {
  const decoder = new TextDecoder();
  let text = '';
  for await (const chunk of stream) text += typeof chunk === 'string' ? chunk : decoder.decode(chunk, { stream: true });
  return text + decoder.decode();
}
const __streamConsumers = {
  buffer: __consumeBuffer,
  arrayBuffer: __consumeArrayBuffer,
  text: __consumeText,
  json: async stream => JSON.parse(await __streamConsumers.text(stream)),
  blob: async stream => new Blob([await __consumeBuffer(stream)]),
};
