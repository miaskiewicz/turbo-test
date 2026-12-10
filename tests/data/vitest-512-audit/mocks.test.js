import * as V from 'vitest';
import {probe,error} from './probe.js';
const {vi,expect}=V;
probe('surface.new-and-removed',()=>Object.fromEntries(['aroundEach','aroundAll','bench','createExpect','recordArtifact'].map(k=>[k,typeof V[k]]).concat(['when','mockObject','waitUntil','advanceTimersToNextFrame'].map(k=>['vi.'+k,typeof vi[k]]))));
probe('mock.class-prototype',()=>{class Dog{constructor(n){this.n=n;}speak(){return this.n;}}const Mock=vi.fn(Dog),dog=new Mock('woof');return {speak:typeof dog.speak,value:dog.speak(),implementation:dog instanceof Dog,mock:dog instanceof Mock,chain:Object.getPrototypeOf(Mock.prototype)===Dog.prototype};});
probe('mock.class-reset',()=>{class A{value(){return 'A';}}class B{value(){return 'B';}}const Mock=vi.fn(A);Mock.mockImplementation(B);const b=new Mock();Mock.mockReset();const a=new Mock();return [b.value(),a.value(),b instanceof B,a instanceof A];});
probe('mock.class-spy',()=>{const owner={Dog:class{value(){return 42;}}};const Real=owner.Dog;const spy=vi.spyOn(owner,'Dog');const dog=new owner.Dog();return [dog.value(),dog instanceof Real,dog instanceof spy,spy.mock.instances.length];});
probe('mock.constructor-return-object',()=>{const obj={n:42};const fn=vi.fn(function(){this.n=1;return obj;});const result=new fn();return {same:result===obj,recorded:fn.mock.instances[0]===result,context:fn.mock.contexts[0]===result};});
probe('mock.settled-results',async()=>{const fn=vi.fn().mockResolvedValueOnce('ok').mockRejectedValueOnce('bad');await fn();try{await fn();}catch{}return fn.mock.settledResults;});
probe('mock.withImplementation-async',async()=>{const fn=vi.fn(()=>1);const values=[];await fn.withImplementation(()=>2,async()=>{await Promise.resolve();values.push(fn());});values.push(fn());return values;});
probe('mock.withImplementation-rejection',async()=>{const fn=vi.fn(()=>1);try{await fn.withImplementation(()=>2,async()=>{throw Error('x');});}catch{}return fn();});
probe('mock.object-deep',()=>{const source={n:3,nested:{fn:()=>42},list:[1,2],fn:()=>7};const mock=vi.mockObject(source);return {n:mock.n,nested:mock.nested.fn(),length:mock.list.length,fn:mock.fn(),mock:vi.isMockFunction(mock.nested.fn)};});
probe('mock.object-spy',()=>{const mock=vi.mockObject({nested:{fn:x=>x+1}},{spy:true});const value=mock.nested.fn(4);return {value,calls:mock.nested.fn.mock.calls};});
probe('mock.object-cycle',()=>{const object={fn:()=>3};object.self=object;const mock=vi.mockObject(object);return {cycle:mock.self===mock,fn:vi.isMockFunction(mock.fn)};});
probe('mock.inherited-getter-restore',()=>{const parent={get value(){return 7;}};const object=Object.create(parent);const spy=vi.spyOn(object,'value','get').mockReturnValue(9);const before=object.value;spy.mockRestore();return {before,after:object.value,own:Object.hasOwn(object,'value')};});
probe('mock.symbol-dispose',()=>{const object={f:()=>1};const spy=vi.spyOn(object,'f').mockReturnValue(2);spy[Symbol.dispose]();return object.f();});
probe('when.dispatch-and-fallback',()=>{const fn=vi.fn(x=>'base:'+x);vi.when(fn).calledWith(1).thenReturn('one');return [fn(1),fn(2)];});
probe('when.once-stack',()=>{const fn=vi.fn();vi.when(fn).calledWith('a').thenReturn('base').thenReturnOnce('first');return [fn('a'),fn('a')];});
probe('when.asymmetric',()=>{const fn=vi.fn();vi.when(fn).calledWith(expect.objectContaining({n:1})).thenReturn(42);return fn({n:1,more:true});});
probe('when.resolve-reject',async()=>{const fn=vi.fn();vi.when(fn).calledWith('ok').thenResolve(42);vi.when(fn).calledWith('bad').thenReject('bad');let rejected;try{await fn('bad');}catch(e){rejected=e;}return [await fn('ok'),rejected];});
probe('when.unmatched-throw',()=>error(()=>{const fn=vi.fn();vi.when(fn,{onUnmatched:'throw'}).calledWith(1).thenReturn(2);fn(3);}));
probe('when.dispose',()=>{const fn=vi.fn(()=>1);const when=vi.when(fn);when.calledWith(2).thenReturn(3);const value=fn(2);when[Symbol.dispose]();return [value,fn(2)];});
probe('mock.invocation-order',()=>{const a=vi.fn(),b=vi.fn();a();b();a();return [a.mock.invocationCallOrder[0]<b.mock.invocationCallOrder[0],b.mock.invocationCallOrder[0]<a.mock.invocationCallOrder[1]];});
probe('mock.object-shared-reference',()=>{const child={fn:()=>42};const mock=vi.mockObject({left:child,right:child});return {same:mock.left===mock.right,bothMock:vi.isMockFunction(mock.left.fn)&&vi.isMockFunction(mock.right.fn)};});
probe('mock.object-spy-cycle',()=>{const source={fn:()=>42};source.self=source;const mock=vi.mockObject(source,{spy:true});return {cycle:mock.self===mock,called:mock.fn(),mock:vi.isMockFunction(mock.self.fn)};});
probe('when.times-boundaries',async()=>{
 const values=[];
 for(const times of [0,-1,0.5,NaN,'2',null,Infinity]){
  const fn=vi.fn(()=> 'base');let failure=null;
  try{vi.when(fn).calledWith(1).thenReturn('hit',{times});}catch(e){failure=e.name;}
  values.push([failure,fn(1),fn(1),fn(1)]);
 }
 return values;
});
probe('when.same-args-stack',()=>{const fn=vi.fn(()=>0),when=vi.when(fn);when.calledWith(1).thenReturn(1);when.calledWith(1).thenReturnOnce(2);return [fn(1),fn(1)];});
probe('when.throw-and-throw-once',async()=>{const fn=vi.fn(()=>0);vi.when(fn).calledWith(1).thenThrow('base').thenThrowOnce('first');const values=[];for(let i=0;i<2;i++){try{fn(1);}catch(e){values.push(e);}}return values;});
probe('when.resolve-reject-once',async()=>{const fn=vi.fn(()=>0);vi.when(fn).calledWith(1).thenResolveOnce(1).thenRejectOnce('bad');let fail;try{await fn(1);}catch(e){fail=e;}return [fail,await fn(1),fn(1)];});
probe('when.unmatched-function',()=>{const fn=vi.fn(()=>0);vi.when(fn,{onUnmatched:x=>x+5});return fn(3);});
probe('when.invalid-mock',()=>error(()=>vi.when(()=>1)));
probe('when.dispose-empty',()=>{const fn=vi.fn();const when=vi.when(fn);when.calledWith(1).thenReturn(2);when[Symbol.dispose]();return [fn(1),typeof fn.getMockImplementation()];});
probe('mock.class-once-chain',()=>{class A{value(){return 'A';}}class B{value(){return 'B';}}const Mock=vi.fn(A).mockImplementationOnce(B);const one=new Mock(),two=new Mock();return [one.value(),two.value(),one instanceof A,one instanceof B,two instanceof A];});
probe('mock.class-temporary-chain',async()=>{class A{value(){return 'A';}}class B{value(){return 'B';}}const Mock=vi.fn(A);let result;await Mock.withImplementation(B,async()=>{const instance=new Mock();result=[instance.value(),instance instanceof A,instance instanceof B];});const after=new Mock();return [result,after.value(),after instanceof A,after instanceof B];});
probe('mock.object-function-alias',()=>{const fn=()=>1;const mock=vi.mockObject({left:fn,right:fn});return mock.left===mock.right;});
probe('mock.object-reentrant-getter',()=>{const child={fn:()=>1},root={left:child,get extra(){vi.mockObject({inner:{}});return 1;},right:child};const mock=vi.mockObject(root);return [mock.left===mock.right,mock.extra];});
probe('when.exhaustion-matcher',()=>{const fn=vi.fn(),when=vi.when(fn).calledWith(1).thenReturnOnce(2);let before,after;try{expect(when).toHaveBeenExhausted();before=true;}catch{before=false;}fn(1);try{expect(when).toHaveBeenExhausted();after=true;}catch{after=false;}return [before,after];});
probe('when.null-options',()=>{const fn=vi.fn();vi.when(fn).calledWith(1).thenReturn(2,null);return fn(1);});
probe('when.exhaustion-invalid',()=>error(()=>expect({}).toHaveBeenExhausted()));
probe('when.exhaustion-empty-and-unlimited',()=>{const fn=vi.fn(),chain=vi.when(fn);const check=()=>{try{expect(chain).toHaveBeenExhausted();return true;}catch{return false;}};const empty=check();chain.calledWith(1).thenReturn(2);const unused=check();fn(1);return [empty,unused,check()];});
probe('mock.temporary-empty-implementation',()=>{const fn=vi.fn();fn.withImplementation(()=>42,()=>fn());return typeof fn();});
probe('mock.deep-static-cycle',()=>{function fn(){}fn.self=fn;fn.data={next:{next:{next:{next:{call:()=>42}}}}};const mock=vi.mockObject(fn);return [mock.self===mock,vi.isMockFunction(mock.data.next.next.next.next.call)];});
probe('mock.spy-static-getter',()=>{function fn(){}let value=7;fn.data={get value(){return value;},set value(n){value=n;}};const mock=vi.mockObject(fn,{spy:true});const before=mock.data.value;mock.data.value=8;return [before,mock.data.value];});
probe('mock.array-alias',()=>{const list=[1,2],mock=vi.mockObject({a:list,b:list});return [mock.a===mock.b,mock.a.length];});
probe('mock.spy-array-elements',()=>{const fn=()=>42,source={list:[fn,{fn}]};const mock=vi.mockObject(source,{spy:true});return [vi.isMockFunction(mock.list[0]),mock.list[0](),vi.isMockFunction(mock.list[1].fn),mock.list[1].fn()];});
probe('mock.spy-function-alias',()=>{const fn=()=>42,mock=vi.mockObject({a:fn,b:fn},{spy:true});return [mock.a===mock.b,mock.a()];});
probe('mock.deep-static-members',()=>{const fn=()=>1;fn.member=()=>2;const mock=vi.mockObject({a:{b:{c:{d:fn}}}});return [vi.isMockFunction(mock.a.b.c.d),vi.isMockFunction(mock.a.b.c.d.member)];});
probe('mock.spy-static-identity',()=>{function fn(){}const data={call:()=>42};fn.data=data;const mock=vi.mockObject(fn,{spy:true});return [mock.data===data,vi.isMockFunction(data.call),mock.data.call()];});
probe('when.exhaustion-null',()=>error(()=>expect(null).toHaveBeenExhausted()));
probe('when.exhaustion-unconfigured',()=>{const fn=vi.fn(),chain=vi.when(fn).calledWith(1);return error(()=>expect(chain).toHaveBeenExhausted());});
probe('mock.getter-and-setter',()=>{let value=1;const mock=vi.mockObject({get value(){return value;},set value(n){value=n;}});mock.value=2;return [typeof mock.value,value];});
probe('when.pending-diagnostics',()=>{const fn=vi.fn(),chain=vi.when(fn).calledWith(1).thenReturn('finite',{times:2}).thenReturnOnce('once');fn(1);try{expect(chain).toHaveBeenExhausted();}catch(error){return error.message;}return 'no error';});
probe('when.unreachable-diagnostics',()=>{const fn=vi.fn(),chain=vi.when(fn).calledWith(1).thenReturn('finite',{times:2}).thenReturn('forever');try{expect(chain).toHaveBeenExhausted();}catch(error){return error.message;}return 'no error';});
probe('when.negated-exhaustion',()=>{const fn=vi.fn(),chain=vi.when(fn).calledWith(1).thenReturn('forever');fn(1);try{expect(chain).not.toHaveBeenExhausted();}catch(error){return error.message;}return 'no error';});
probe('mock.spy-static-array',()=>{function fn(){}fn.values=[1,null,()=>42];const mock=vi.mockObject(fn,{spy:true});return [mock.values[0],mock.values[1],vi.isMockFunction(mock.values[2]),mock.values[2]()];});
probe('mock.spy-primitive-members',()=>{const mock=vi.mockObject({n:1,child:{value:null}},{spy:true});return [mock.n,mock.child.value];});

probe('when.consumed-unlimited-diagnostics',()=>{const fn=vi.fn(),chain=vi.when(fn).calledWith(1).thenReturn('finite',{times:2}).thenReturn('forever');fn(1);try{expect(chain).toHaveBeenExhausted();}catch(error){return error.message;}return 'no error';});

probe('when.is-chain-public',()=>{const fn=vi.fn(),chain=vi.when(fn);return [vi.isWhenChain(chain),vi.isWhenChain(fn),vi.isWhenChain(null),vi.isWhenChain({}),vi.isWhenChain(42)];});
