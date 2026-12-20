module.exports = () => {
afterEach(() => { document.body.innerHTML = ''; document.head.innerHTML = ''; });

test('DOM content, classes, attributes, HTML and negation', () => {
  document.body.innerHTML = '<div id="root" class="one two" data-x="yes"><span>Hello <b>world</b></span></div>';
  const root = document.getElementById('root');
  expect(root).toBeInTheDocument();
  expect(root).toHaveTextContent(/Hello world/);
  expect(root).toHaveClass('one', 'two', { exact: true });
  expect(root).toHaveAttribute('data-x', expect.stringContaining('ye'));
  expect(root).toContainHTML('<b>world</b>');
  expect(root).toContainElement(root.querySelector('span'));
  expect(document.createElement('div')).not.toBeInTheDocument();
  expect(root).not.toBeEmptyDOMElement();
  expect(() => expect(root).toHaveTextContent('missing')).toThrow(/missing/);
});

test('DOM form states, values and checked states', () => {
  document.body.innerHTML = '<form data-testid="f"><input name="name" value="Ada" required><input name="on" type="checkbox" checked><select name="choice"><option value="x" selected>X</option></select><button disabled>Go</button></form>';
  const [input, checkbox] = document.querySelectorAll('input');
  const button = document.querySelector('button');
  expect(input).toBeRequired();
  expect(input).toBeEnabled();
  expect(input).toHaveValue('Ada');
  expect(input).toHaveDisplayValue('Ada');
  expect(checkbox).toBeChecked();
  checkbox.indeterminate = true;
  expect(checkbox).toBePartiallyChecked();
  expect(button).toBeDisabled();
  expect(document.querySelector('form')).toHaveFormValues({ name: 'Ada', on: true, choice: 'x' });
  input.value = '';
  expect(input).toBeInvalid();
  input.value = 'Ada';
  expect(input).toBeValid();
});

test('DOM accessible name, description, role, visibility and focus', () => {
  document.body.innerHTML = '<p id="d">Extra hint</p><button aria-label="Save" aria-describedby="d" style="color: red">Text</button><div hidden>Hidden</div>';
  const button = document.querySelector('button');
  expect(button).toHaveAccessibleName('Save');
  expect(button).toHaveAccessibleDescription('Extra hint');
  expect(button).toHaveRole('button');
  expect(button).toHaveStyle({ color: 'rgb(255, 0, 0)' });
  expect(button).toBeVisible();
  expect(document.querySelector('div')).not.toBeVisible();
  button.focus();
  expect(button).toHaveFocus();
  expect(() => expect(button).toHaveAccessibleName('No')).toThrow(/No/);
});

test('extended scalar and collection pass, fail, asymmetric and negated forms', () => {
  expect(4).toBeEven();
  expect(3).toBeOdd();
  expect(1n).toBeBigInt();
  expect(null).toBeNil();
  expect('Hello').toStartWith('He');
  expect('Hello').toEndWith('lo');
  expect('ABcd').toEqualCaseInsensitive('abCD');
  expect([1, 2, 2]).toIncludeSameMembers([2, 1, 2]);
  expect({ a: 1, b: 2 }).toContainAllEntries([['a', 1], ['b', 2]]);
  expect([1, 2]).toSatisfyAll((x) => x > 0);
  expect([1, -2]).toSatisfyAny((x) => x < 0);
  expect(4).not.toBeOdd();
  expect({ value: 4 }).toEqual({ value: expect.toBeEven() });
  expect({ value: 3 }).toEqual({ value: expect.not.toBeEven() });
  expect(() => expect(3).toBeEven()).toThrow(/even/i);
  expect(() => expect([1, 2]).toIncludeSameMembers([1, 1])).toThrow();
});

test('extended async matcher forms', async () => {
  await expect(Promise.resolve(2)).toResolve();
  await expect(Promise.reject(new Error('x'))).toReject();
  await expect(Promise.resolve(4)).resolves.toBeEven();
  await expect(Promise.reject(new Error('x'))).rejects.toThrow('x');
});

test('Emotion real style rules, nested target, media and diagnostics', () => {
  const style = document.createElement('style');
  style.setAttribute('data-emotion', 'css');
  style.textContent = '.css-test { color: red; } .css-test:hover { color: blue; } @media (max-width: 600px) { .css-test { color: green; } }';
  document.head.appendChild(style);
  const element = document.createElement('div');
  element.className = 'css-test';
  document.body.appendChild(element);
  expect(element).toHaveStyleRule('color', 'red');
  expect(element).toHaveStyleRule('color', 'blue', { target: ':hover' });
  expect(element).toHaveStyleRule('color', 'green', { media: '(max-width: 600px)' });
  expect(element).not.toHaveStyleRule('color', 'pink');
  expect(() => expect(element).toHaveStyleRule('color', 'pink')).toThrow(/pink/);
});

test('matcher input errors retain real diagnostics', async () => {
  expect(() => expect({}).toHaveTextContent('x')).toThrow(/Node/);
  expect(() => expect(document.createElement('div')).toBeChecked()).toThrow(/checked|checkbox|radio/i);
  expect(() => expect(document.body).toHaveClass()).toThrow(/class/i);
  expect(() => expect('four').toBeEven()).toThrow(/even/i);
  await expect(expect(Promise.resolve(2)).toReject()).rejects.toThrow();
});


test('all DOM query matcher families retain positive and negative behavior', () => {
  document.body.innerHTML = '<section><label for="name">Name</label><input id="name" value="Ada" placeholder="User"><img alt="Cat"><button data-testid="save" title="Tip">Save</button></section>';
  const root = document.querySelector('section');
  for (const [family, value] of [['AltText', 'Cat'], ['DisplayValue', 'Ada'], ['LabelText', 'Name'], ['PlaceholderText', 'User'], ['Role', 'button'], ['TestId', 'save'], ['Text', 'Save'], ['Title', 'Tip']]) {
    expect(root)['toContainOneBy' + family](value);
    expect(root)['toContainAnyBy' + family](value);
    expect(root).not['toContainAnyBy' + family]('missing');
  }
  expect(() => expect(root).toContainOneByText('missing')).toThrow(/missing/);
});

test('DOM ordering and accessible error and pressed states', () => {
  document.body.innerHTML = '<p id="error">Bad value</p><input aria-invalid="true" aria-errormessage="error"><button aria-pressed="true">On</button><button aria-pressed="mixed">Mixed</button><div><!-- empty --></div>';
  const input = document.querySelector('input');
  const [on, mixed] = document.querySelectorAll('button');
  expect(input).toHaveAccessibleErrorMessage('Bad value');
  expect(on).toBePressed();
  expect(mixed).toBePartiallyPressed();
  expect(input).toAppearBefore(on);
  expect(on).toAppearAfter(input);
  expect(document.querySelector('div')).toBeEmptyDOMElement();
});


};
