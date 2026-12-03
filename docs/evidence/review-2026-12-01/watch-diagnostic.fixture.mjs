import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import {test} from 'vitest';
test('idle watcher polling diagnostic', async()=>{
const root=fs.mkdtempSync(path.join(os.tmpdir(),'tt-watch-review-'));
const watchers=[];
try { for(let i=0;i<16;i++)watchers.push(fs.watch(root,()=>{}));
const before=performance.now(); for(const watcher of watchers)watcher._poll(); const sync=performance.now()-before;
const start=performance.now();await new Promise(r=>setTimeout(r,20));const elapsed=performance.now()-start;
throw Error(JSON.stringify({sync,elapsed}));
} finally {for(const watcher of watchers)watcher.close();fs.rmSync(root,{recursive:true,force:true})}
});
