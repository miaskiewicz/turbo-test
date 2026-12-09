import {test,describe,expect,vi,aroundEach,aroundAll,createExpect,recordArtifact,inject} from '../vitest';
class Dog { constructor(readonly name: string) {} speak() { return this.name; } }
const MockDog=vi.fn(Dog);
const dog: Dog=new MockDog('dog');
MockDog.mockImplementation(class extends Dog {});
const SpyDog=vi.spyOn({Dog},'Dog');
const spy: Dog=new SpyDog('spy');
vi.when(vi.fn((n: number)=>n)).calledWith(1).thenReturn(2).thenThrowOnce(new Error('x'));
aroundEach(async run=>{await run();});
aroundAll(async run=>{await run();});
createExpect()(dog.speak()).toBe('dog');
const provided: number=inject<number>('answer');
test.scoped({answer:42});
test.override({answer:7});
const extended=test.extend<{answer:number}>({answer:42});
extended.scoped({answer:7});
extended.override({answer:8});
extended('typed',({answer})=>{const n:number=answer;expect(n).toBe(8);});
test('options',{retry:1},async({task,bench})=>{
 await recordArtifact(task,{type:'audit:value',value:42});
 const result=await bench('add',()=>1+1).run({time:1,iterations:2,warmup:false});
 const name:string=result.name;void name;
});
describe('options',{concurrent:false},()=>{});
expect.poll(({signal})=>signal.aborted).toBe(false);
// @ts-expect-error Vitest 5 removed the sequential helper.
test.sequential('old',()=>{});
void spy;void provided;

vi.when(vi.fn((n: number)=>n), {onUnmatched: 'passthrough'}).calledWith(1).thenReturn(2);
