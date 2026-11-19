import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const mode=process.argv[2]??'group';
if(process.argv.length>3||!['group','playlist','parallel'].includes(mode))throw Error('Expected group, playlist or parallel');
const playlist=mode==='playlist',parallel=mode==='parallel',jobCount=parallel?5:3;
const indexesExpected=Array.from({length:jobCount},(_,index)=>index);
const root=path.resolve(import.meta.dirname,'..'),engines=path.join(root,'app/src-tauri/resources/engines');
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
for(const name of Object.keys(spec))if(hash(await fs.readFile(path.join(engines,name)))!==spec[name].sha256)throw Error('Unverified fixture engine');
function run(exe,args){return new Promise((resolve,reject)=>{
  const child=spawn(exe,args,{cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe']});let stdout='',stderr='';
  const timer=setTimeout(()=>{child.kill();reject(Error('Group fixture timeout'));},240000);
  child.stdout.on('data',chunk=>{stdout+=chunk;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output limit'));}});
  child.stderr.on('data',chunk=>{stderr=(stderr+chunk).slice(-32768);});
  child.on('error',error=>{clearTimeout(timer);reject(error);});
  child.on('exit',code=>{clearTimeout(timer);code===0?resolve(stdout):reject(Error(stderr));});
});}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
await run(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','audio-queued']);
await fs.mkdir(path.join(root,'test-data'),{recursive:true});
const data=await fs.mkdtemp(path.join(root,parallel?'test-data/parallel-real-':'test-data/group-real-')),source=path.join(data,'original.mp4');
await run(path.join(engines,'ffmpeg.exe'),['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=4:size=320x180:rate=15','-f','lavfi','-i','sine=frequency=440:duration=4','-c:v','libx264','-pix_fmt','yuv420p','-c:a','aac','-shortest',source]);
const clip=await fs.readFile(source),sourceHash=hash(clip);
const paths=new Set(indexesExpected.map(index=>playlist?`/original-${index}.mp4`:`/original.mp4?item=${index}`));
const firstWave=new Map();
let firstWaveStarted,firstWaveMs=null,firstWaveTimer,firstWaveTimedOut=false,mediaRequests=0;
function sendMedia(request,response){
  response.writeHead(200,{'Content-Type':'video/mp4','Content-Length':clip.length});
  response.end(request.method==='HEAD'?undefined:clip);
}
const server=http.createServer((request,response)=>{
  if(playlist&&request.url==='/list.html'){
    const page='<!doctype html><title>Synthetic playlist</title>'+indexesExpected.map(index=>`<video src="/original-${index}.mp4" controls></video>`).join('');
    response.writeHead(200,{'Content-Type':'text/html','Content-Length':Buffer.byteLength(page)});response.end(request.method==='HEAD'?undefined:page);return;
  }
  if(!paths.has(request.url)){response.writeHead(404);response.end();return;}
  mediaRequests++;
  if(!parallel||firstWaveMs!==null||request.method!=='GET'){
    sendMedia(request,response);
    return;
  }
  if(firstWaveTimedOut){
    response.writeHead(503);response.end();return;
  }
  if(firstWave.has(request.url)){
    response.writeHead(409);response.end();return;
  }
  if(!firstWaveTimer){
    firstWaveStarted=performance.now();
    firstWaveTimer=setTimeout(()=>{
      firstWaveTimedOut=true;
      for(const {response} of firstWave.values()){response.writeHead(503);response.end();}
    },25000);
  }
  firstWave.set(request.url,{request,response});
  if(firstWave.size===jobCount){
    clearTimeout(firstWaveTimer);
    firstWaveMs=performance.now()-firstWaveStarted;
    for(const arrival of firstWave.values())sendMedia(arrival.request,arrival.response);
  }
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
try{
  const start=performance.now();
  const result=JSON.parse(await run(path.join(root,'target/debug/examples/audio-queued.exe'),[engines,data,`http://127.0.0.1:${server.address().port}/original.mp4`,mode]));
  const elapsedMs=performance.now()-start;
  await fs.writeFile(path.join(data,'result.json'),JSON.stringify(result,null,2));
  if(playlist&&(result.probe?.playlist?.entries?.length!==jobCount||result.probe.playlist.overflow))throw Error('Wrong advertised playlist');
  if(result.rows.length!==jobCount||!result.historyReopened)throw Error('Missing group rows');
  if(parallel&&firstWaveMs===null)throw Error('Five distinct requests did not arrive before the server released the first media responses');
  const ids=new Set(),indexes=new Set(),outputs=new Set(),fixture=path.toNamespacedPath(await fs.realpath(data));
  for(const row of result.rows){
    if(row.state!=='done'||row.pending_publication!==null||!row.group||row.group.title!=='Synthetic group')throw Error('Group was not committed');
    ids.add(row.group.id);indexes.add(row.group.index);
    const output=await fs.realpath(row.output.path),relative=path.relative(fixture,path.toNamespacedPath(output));
    if(!relative||relative==='..'||relative.startsWith('..'+path.sep)||path.isAbsolute(relative))throw Error('Output outside fixture');
    if(hash(await fs.readFile(output))!==sourceHash||row.output.sha256!==sourceHash)throw Error('Group bytes changed');
    outputs.add(output);
  }
  if(ids.size!==1||indexes.size!==jobCount||!indexesExpected.every(index=>indexes.has(index))||outputs.size!==jobCount)throw Error('Group identity, order or outputs lost');
  if((await fs.readdir(path.join(data,'outputs'))).length!==jobCount)throw Error('Unexpected output count');
  if(hash(await fs.readFile(source))!==sourceHash)throw Error('Source changed');
  const verification=parallel?'five concurrent loopback downloads with a real engine':playlist?'real playlist probe and three grouped downloads':'three real grouped downloads from distinct generated links with colliding output names';
  const evidence={date:new Date().toISOString(),verification,jobs:jobCount,groupIdentityAndOrderVerified:true,distinctOutputs:true,sourceSha256:sourceHash,allOutputHashesEqualSource:true,hashesAndIdentitiesVerified:true,historyReopened:true,externalPluginsDisabled:true,sourceUnchanged:true,ui:'not exercised'};
  if(parallel)Object.assign(evidence,{elapsedMs,firstWaveMs,requestsBeforeFirstResponse:firstWave.size,bytesPerJob:clip.length,fixture:path.relative(root,data)});
  await fs.writeFile(path.join(root,'spikes/evidence/'+mode+'-queue.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}catch(error){
  console.error(JSON.stringify({mode,mediaRequests,distinctFirstRequests:firstWave.size,firstWaveTimedOut,fixture:path.relative(root,data)}));
  throw error;
}finally{clearTimeout(firstWaveTimer);server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}
