import {test,expect} from 'vitest';
import 'vitest-canvas-mock';
import {axe} from 'vitest-axe';
import {toHaveNoViolations} from 'vitest-axe/matchers';
expect.extend({toHaveNoViolations});
test('real Vitest canvas package records and validates',()=>{
const x=document.createElement('canvas').getContext('2d');x.fillRect(1,2,3,4);
expect(x.fillRect).toHaveBeenCalledWith(1,2,3,4);expect(x.__getDrawCalls()[0].props).toEqual({x:1,y:2,width:3,height:4});
expect(()=>x.arc(0,0,-1,0,1)).toThrow();x.__clearEvents();expect(x.__getEvents()).toEqual([]);
});
test('real Vitest axe engine checks good and bad markup',async()=>{
const options={runOnly:{type:'rule',values:['image-alt','button-name']}};
expect(await axe('<main><img alt="cat" src="x"><button>Go</button></main>',options)).toHaveNoViolations();
const bad=await axe('<main><img src="x"><button></button></main>',options);
expect(bad.violations.map(v=>v.id).sort()).toEqual(['button-name','image-alt']);expect(bad).not.toHaveNoViolations();
});
