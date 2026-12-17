test('FileReader keeps internal full codecs after exposed constructor replacement',async()=>{
 const saved=globalThis.TextDecoder,rows=[];
 globalThis.TextDecoder=class ReplacedDecoder{constructor(){throw new Error('page decoder must not run')}};
 try {
  for(const [label,bytes] of [['utf-16le',[65,0]],['utf-16be',[0,65]],['windows-1252',[0xe9,0x80]],['Shift_JIS',[0x82,0xa0]],['nope',[0xc3,0xa9]],['windows-1252',[0xff,0xfe,65,0]]]) {
   const reader=new FileReader();
   let watchdog;
   try {
    await new Promise((resolve,reject)=>{
     watchdog=setTimeout(()=>reject(new Error('FileReader loadend did not fire')),5000);
     reader.onloadend=resolve;
     reader.readAsText(new Blob([new Uint8Array(bytes)]),label);
    });
   } finally {clearTimeout(watchdog);}
   rows.push([reader.readyState,reader.result,reader.error]);
  }
  expect(rows).toEqual([[2,'A',null],[2,'A',null],[2,'é€',null],[2,'あ',null],[2,'é',null],[2,'A',null]]);
 } finally {globalThis.TextDecoder=saved;}
});
