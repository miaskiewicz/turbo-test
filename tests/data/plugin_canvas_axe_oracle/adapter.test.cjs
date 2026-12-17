require('../../../src/plugin_canvas_axe.js');globalThis.__ttInstallAxeMatcher();
const {axe,configureAxe,toHaveNoViolations}=require('./.generated-axe-adapter.cjs');
test('genuine axe adapter good and bad markup, config, restoration',async()=>{
document.body.innerHTML='<aside>keep</aside>';
const options={runOnly:{type:'rule',values:['image-alt','button-name']}};
expect(await axe('<main><img alt="cat" src="x"><button>Go</button></main>',options)).toHaveNoViolations();
expect(document.body.innerHTML).toBe('<aside>keep</aside>');
const bad=await axe('<main><img src="x"><button></button></main>',options);
expect(bad.violations.map(v=>v.id).sort()).toEqual(['button-name','image-alt']);expect(bad).not.toHaveNoViolations();
const configured=configureAxe(options);const configuredResult=await configured('<main><img src="x"><button></button></main>',{rules:{'image-alt':{enabled:false}}});
expect(configuredResult.violations.map(v=>v.id).sort()).toEqual(['button-name','image-alt']);
expect(()=>expect(bad).toHaveNoViolations()).toThrow('button-name');
expect(typeof toHaveNoViolations.toHaveNoViolations).toBe('function');
await expect(axe('<button></button>',{runOnly:{type:'rule',values:['definitely-invalid-rule']}})).rejects.toThrow();
expect(document.body.innerHTML).toBe('<aside>keep</aside>');
expect(()=>axe('not markup')).toThrow('markup');
});
