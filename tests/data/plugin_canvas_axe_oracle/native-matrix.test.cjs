test('native matrix bridge and prototype spy restore',()=>{
const matrix=new DOMMatrix([2,0,0,3,4,5]),readOnly=new DOMMatrixReadOnly([3,0,0,4,5,6]);
const original=DOMMatrix,proto=HTMLCanvasElement.prototype,context=document.createElement('canvas').getContext('2d');
context.setTransform(matrix);expect(context.__getEvents().at(-1).transform).toEqual([2,0,0,3,4,5]);expect(context.setTransform.mock.calls.at(-1)[0]).toBe(matrix);
context.setTransform(readOnly);expect(context.__getEvents().at(-1).transform).toEqual([3,0,0,4,5,6]);expect(DOMMatrix).toBe(original);
expect(()=>context.setTransform({a:2,d:3})).toThrow('object-form transforms');
const before=proto.getContext;const spy=jest.spyOn(proto,'getContext').mockReturnValue(null);
expect(document.createElement('canvas').getContext('2d')).toBe(null);spy.mockRestore();expect(proto.getContext).toBe(before);
expect(typeof document.createElement('canvas').getContext('2d').__getEvents).toBe('function');
});
