import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import path from 'node:path';
import {verifyArtifact} from './artifact.mjs';

const milestoneIds = ['M1', 'M2', 'M3', 'M4', 'M5', 'M6', 'M7', 'M8', 'M9'];

export function releasePlan({version,tag,artifact,mode='dry-run',milestones=[]}){
 if(mode!=='dry-run')throw Error('This tool only prepares a dry run');
 if(!/^\d+\.\d+\.\d+$/.test(version)||tag!=='desktop-v'+version)throw Error('Only the matching desktop-v tag is permitted');
 if(!artifact||artifact.installer!==`QuietDLP_${version}_x64-setup.exe`||!/^[a-f0-9]{64}$/.test(artifact.sha256)||artifact.version!==version)throw Error('Invalid artifact evidence');
 if (!Array.isArray(milestones)) throw Error('Invalid milestone results');
 const results = new Map();
 for (const milestone of milestones) {
   if (!milestoneIds.includes(milestone?.id) || typeof milestone.complete !== 'boolean') {
     throw Error('Invalid milestone result');
   }
   if (results.has(milestone.id)) throw Error(`Duplicate milestone result for ${milestone.id}`);
   results.set(milestone.id, milestone.complete);
 }
 const blockedBy = milestoneIds.filter(id => results.get(id) !== true);
 const artifactBlockers = [];
 if (artifact.unsignedTestBuild !== false) artifactBlockers.push('unsigned_test_build');
 if (artifact.acceptanceComplete !== true) artifactBlockers.push('acceptance_incomplete');
 return {
   dryRun: true,
   published: false,
   readyForPublication: blockedBy.length === 0 && artifactBlockers.length === 0,
   blockedBy,
   artifactBlockers,
   tag,
   artifact: artifact.installer,
   sha256: artifact.sha256,
   proposedArguments: ['release', 'create', tag, '--repo', 'Quiet115/QuietDLP', '--latest=false', `target/release/bundle/nsis/${artifact.installer}`],
   note: 'Execution and real signing belong to Sebas and Claude.',
 };
}
if(process.argv[1]===fileURLToPath(import.meta.url)){
 try{
  const artifact=JSON.parse(readFileSync(new URL('../dist/build.json',import.meta.url),'utf8').replace(/^\uFEFF/,''));
  const plan=releasePlan({version:artifact.version,tag:process.argv[2],artifact});
  const verified=await verifyArtifact(path.resolve(import.meta.dirname,'..'),artifact);
  console.log(JSON.stringify({...plan,artifactVerified:verified},null,2));
 }catch(error){console.error(error.message);process.exitCode=1;}
}
