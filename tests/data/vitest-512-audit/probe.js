import {test,expect,afterEach,vi} from 'vitest';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const dir=path.dirname(fileURLToPath(import.meta.url));
const expectedPath=path.join(dir,'expected.json');
const expected=fs.existsSync(expectedPath)?JSON.parse(fs.readFileSync(expectedPath,'utf8')):null;
export function record(name,value){
 const actual=JSON.parse(JSON.stringify(value));
 fs.appendFileSync(path.join(dir,'observed.ndjson'),JSON.stringify({name,actual})+'\n');
 if(expected)expect(actual).toStrictEqual(expected[name]);
 return actual;
}
export function probe(name,operation){test(name,async context=>{
 try{const actual=await operation(context);record(name,actual);}
 catch(error){fs.appendFileSync(path.join(dir,'errors.ndjson'),JSON.stringify({name,error:{name:error.name,message:error.message}})+'\n');throw error;}
});}
export async function error(operation){try{await operation();return null;}catch(e){return {name:e.name,code:e.code||null};}}
export function assertion(operation){try{operation();return true;}catch{return false;}}
afterEach(()=>{if(vi.isFakeTimers())vi.useRealTimers();vi.restoreAllMocks();vi.unstubAllEnvs();vi.unstubAllGlobals();});
