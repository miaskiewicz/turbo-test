const { createSerializer } = require('@emotion/jest');
expect.addSnapshotSerializer(createSerializer());

test('Emotion serializes DOM rules and stable class names', () => {
  const style = document.createElement('style');
  style.setAttribute('data-emotion', 'css');
  style.textContent = '.css-hash { color: red; } .css-hash:hover { color: blue; }';
  document.head.appendChild(style);
  const element = document.createElement('div');
  element.className = 'css-hash';
  element.textContent = 'hello <world>';
  document.body.appendChild(element);
  expect(element).toMatchSnapshot();
  document.head.removeChild(style);
});
