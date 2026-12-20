function responseErrorName(body,init) {
 try { new Response(body,init); } catch(error) { return error.name; }
}
test('Response status conversion matches real Node',()=>{
 for(const [input,expected] of [[undefined,200],[200,200],[599,599],[200.9,200],['201',201],[65736,200],[200n,200]]) expect(new Response(null,{status:input}).status).toBe(expected);
 for(const status of [null,0,NaN,Infinity,-Infinity,199,600,999,-65336]) expect(responseErrorName(null,{status})).toBe('RangeError');
 expect(responseErrorName(null,{status:Symbol('status')})).toBe('TypeError');
 for(const init of [3,'x',true,1n]) expect(responseErrorName(null,init)).toBe('TypeError');
 for(const status of [204,205,304]) {
  expect(new Response(null,{status}).status).toBe(status);
  expect(new Response(undefined,{status}).status).toBe(status);
  expect(responseErrorName('',{status})).toBe('TypeError');
 }
 let reads=0; expect(new Response(null,{get status(){reads++;return 201;}}).status).toBe(201); expect(reads).toBe(1);
});
