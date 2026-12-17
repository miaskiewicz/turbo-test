import {test,expect} from 'vitest';import {axe,configureAxe} from 'vitest-axe';import {toHaveNoViolations} from 'vitest-axe/matchers';expect.extend({toHaveNoViolations});
test('real axe good/bad/config/error/restoration',async()=>{
const options={runOnly:{type:'rule',values:['image-alt','button-name']}};
document.body.innerHTML='<aside>keep</aside>';
const good=await axe('<main><img alt="cat" src="x"><button>Go</button></main>',options);
expect(good).toHaveNoViolations();expect(good.testEngine.name).toBe('axe-core');
expect(document.body.innerHTML).toBe('<aside>keep</aside>');
const bad=await axe('<main><img src="x"><button></button></main>',options);
expect(bad.violations.map(v=>v.id).sort()).toEqual(['button-name','image-alt']);
expect(bad).not.toHaveNoViolations();expect(()=>expect(bad).toHaveNoViolations()).toThrow('button-name');
const configured=configureAxe({runOnly:{type:'rule',values:['button-name']}});
expect((await configured('<main><button></button></main>')).violations.map(v=>v.id)).toEqual(['button-name']);
await expect(axe('<button></button>',{runOnly:{type:'rule',values:['definitely-invalid-rule']}})).rejects.toThrow();
expect(document.body.innerHTML).toBe('<aside>keep</aside>');
expect(()=>axe('not markup')).toThrow();
console.log('GENUINE_ENGINE',JSON.stringify({name:bad.testEngine.name,version:bad.testEngine.version,screenType:typeof screen,ids:bad.violations.map(v=>v.id).sort()}));
});
