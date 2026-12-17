import { test, expect } from 'vitest';
import { element } from './react-source';
import { answer } from '@lib/value';
test('React element content and tsconfig alias', () => {
  expect(element.type).toBe('main');
  expect(element.props['data-kind']).toBe('oracle');
  expect(element.props.children.type).toBe('span');
  expect(element.props.children.props.children).toBe('hello');
  expect(answer).toBe(42);
});
