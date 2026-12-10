// Git counts LF lines; JavaScript also counts bare CR and Unicode line separators.
function sourceLines(source) {
 const starts=[0,1],ends=[0],reverse=[0,1];let gitLine=1,parserLine=1;
 for(let at=0;at<source.length;at++) {
  const code=source.charCodeAt(at);
  if(code===10) {ends[gitLine]=parserLine;gitLine++;parserLine++;starts[gitLine]=parserLine;reverse[parserLine]=gitLine;}
  else if(code===0x2028 || code===0x2029 || code===13 && source.charCodeAt(at+1)!==10) {parserLine++;reverse[parserLine]=gitLine;}
 }
 ends[gitLine]=parserLine;
 return {starts,ends,reverse};
}
module.exports={sourceLines};
