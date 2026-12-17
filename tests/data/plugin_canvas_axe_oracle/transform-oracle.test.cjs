require('jest-canvas-mock');
test('transform overload oracle',()=>{
const x=document.createElement('canvas').getContext('2d');x.translate(4,5);
const before=x.getTransform();x.setTransform();const reset=x.getTransform();
expect(()=>x.setTransform({a:2,d:3,e:4,f:5})).toThrow();x.setTransform(new DOMMatrix([2,0,0,3,4,5]));const object=x.getTransform();
const p=new Path2D();p.rect(0,0,2,2);x.fill(p);
console.log('TRANSFORM_ORACLE',JSON.stringify({before:[before.a,before.b,before.c,before.d,before.e,before.f],reset:[reset.a,reset.b,reset.c,reset.d,reset.e,reset.f],object:[object.a,object.b,object.c,object.d,object.e,object.f],pathFill:x.__getDrawCalls().at(-1)}));
expect([reset.a,reset.b,reset.c,reset.d,reset.e,reset.f]).toEqual([1,0,0,1,0,0]);
});
