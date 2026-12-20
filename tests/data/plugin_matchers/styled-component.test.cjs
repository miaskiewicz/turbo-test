const React = require('react');
const { createRoot } = require('react-dom/client');
const styled = require('@emotion/styled').default;
const { matchers, createSerializer } = require('@emotion/jest');
expect.extend(matchers);
expect.addSnapshotSerializer(createSerializer());
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

test('Emotion styled React component retains rules and snapshot', async () => {
  const Button = styled('button')({ color: 'red', '&:hover': { color: 'blue' } });
  const container = document.createElement('div');
  document.body.appendChild(container);
  const root = createRoot(container);
  try {
    await React.act(async () => root.render(React.createElement(Button, null, 'Save')));
    const button = container.querySelector('button');
    expect(button).toHaveStyleRule('color', 'red');
    expect(button).toHaveStyleRule('color', 'blue', { target: ':hover' });
    expect(button).not.toHaveStyleRule('color', 'green');
    expect(button).toMatchSnapshot();
  } finally {
    await React.act(async () => root.unmount());
    container.remove();
  }
});
