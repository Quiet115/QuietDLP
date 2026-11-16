import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
export function releasePlan({version,tag,artifact,mode='dry-run',milestones=[]}){
 if(mode!=='dry-run')throw Error('This tool only prepares a dry run');
 if(!/^\d+\.\d+\.\d+$/.test(version)||tag!=='desktop-v'+version)throw Error('Only the matching desktop-v tag is permitted');
 if(!artifact||artifact.installer!==`QuietDLP_${version}_x64-setup.exe`||!/^[a-f0-9]{64}$/.test(artifact.sha256)||artifact.version!==version)throw Error('Invalid artifact evidence');
 const ready=milestones.length===9&&milestones.every((m,i)=>m.id==='M'+(i+1)&&m.complete===true);
 return {dryRun:true,published:false,readyForPublication:ready,blockedBy:Array.from({length:9},(_,i)=>'M'+(i+1)).filter(id=>!milestones.some(m=>m.id===id&&m.complete===true)),tag,artifact:artifact.installer,sha256:artifact.sha256,proposedArguments:['release','create',tag,'--repo','Quiet115/QuietDLP','--latest=false',artifact.installer],note:'Execution and real signing belong to Sebas and Claude.'};
}
if(process.argv[1]===fileURLToPath(import.meta.url)){const artifact=JSON.parse(readFileSync(new URL('../dist/build.json',import.meta.url),'utf8').replace(/^\uFEFF/,''));console.log(JSON.stringify(releasePlan({version:artifact.version,tag:process.argv[2],artifact,milestones:Array.from({length:9},(_,i)=>({id:'M'+(i+1),complete:false}))}),null,2));}
