require('jest-canvas-mock');
test('canvas mock contract',()=>{
 const canvas=document.createElement('canvas'),ctx=canvas.getContext('2d');
 ctx.fillStyle='red';ctx.fillRect(1,2,3,4);ctx.beginPath();ctx.moveTo(0,0);ctx.lineTo(1,1);ctx.stroke();
 console.log('CANVAS_EVENTS',JSON.stringify(ctx.__getEvents()));
 console.log('CANVAS_DRAW',JSON.stringify(ctx.__getDrawCalls()));
 console.log('CANVAS_PATH',JSON.stringify(ctx.__getPath()));
 expect(ctx.fillRect).toHaveBeenCalledWith(1,2,3,4);
 const count=ctx.__getEvents().length;expect(()=>ctx.arc(0,0,-1,0,1)).toThrow();expect(ctx.__getEvents().length).toBe(count);
 ctx.__clearEvents();expect(ctx.__getEvents()).toEqual([]);expect(ctx.__getDrawCalls().length).toBe(2);
});
