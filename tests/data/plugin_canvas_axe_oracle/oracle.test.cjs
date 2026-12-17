const {axe,toHaveNoViolations}=require('jest-axe');
expect.extend(toHaveNoViolations);
test('axe real engine identifies good and bad markup',async()=>{
const options={runOnly:{type:'rule',values:['image-alt','button-name']}};
const good=await axe('<main><img alt="cat" src="x"><button>Go</button></main>',options);
expect(good).toHaveNoViolations();
const bad=await axe('<main><img src="x"><button></button></main>',options);
expect(bad.violations.map(v=>v.id).sort()).toEqual(['button-name','image-alt']);
expect(bad).not.toHaveNoViolations();
console.log('AXE_VERSION',bad.testEngine.version);
});
test('canvas baseline inventory',()=>{
const canvas=document.createElement('canvas'),ctx=canvas.getContext('2d');
console.log('CANVAS_INVENTORY',JSON.stringify({context:!!ctx,helpers:ctx&&typeof ctx.__getEvents,ctor:typeof CanvasRenderingContext2D}));
});
