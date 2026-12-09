import {recordArtifact} from 'vitest';
export const recordLater=task=>new Promise((resolve,reject)=>{
 setTimeout(()=>{recordArtifact(task,{type:'audit:timer'}).then(resolve,reject);},0);
});
