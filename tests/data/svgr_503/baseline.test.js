import Icon, {ReactComponent} from './icon.svg?react';
import url from './icon.svg?url';
test('current default is a render-safe content-free stub', () => {
 expect(Icon).toBe(ReactComponent);
 const ref={}; const svg=Icon.render({id:'stub'},ref);
 expect(svg.type).toBe('svg');
 expect(svg.props.id).toBe('stub');
 expect(svg.props.ref).toBe(ref);
 expect(svg.props.children).toBeUndefined();
 expect(typeof url).toBe('string');
});
