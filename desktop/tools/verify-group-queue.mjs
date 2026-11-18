import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const playlist=process.argv[2]==='playlist';if(process.argv.length>3||(process.argv[2]&&!playlist))throw Error('Expected optional playlist mode');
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
const data=await fs.mkdtemp(path.join(root,'test-data/group-real-')),source=path.join(data,'original.mp4');
await run(path.join(engines,'ffmpeg.exe'),['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=4:size=320x180:rate=15','-f','lavfi','-i','sine=frequency=440:duration=4','-c:v','libx264','-pix_fmt','yuv420p','-c:a','aac','-shortest',source]);
const clip=await fs.readFile(source),sourceHash=hash(clip);
const server=http.createServer((request,response)=>{
  if(playlist&&request.url==='/list.html'){
    const page='<!doctype html><title>Synthetic playlist</title>'+[0,1,2].map(index=>`<video src="/original-${index}.mp4" controls></video>`).join('');
    response.writeHead(200,{'Content-Type':'text/html','Content-Length':Buffer.byteLength(page)});response.end(request.method==='HEAD'?undefined:page);return;
  }
  if(!(playlist?/^\/original-[0-2]\.mp4$/:/^\/original\.mp4\?item=[0-2]$/).test(request.url)){response.writeHead(404);response.end();return;}
  response.writeHead(200,{'Content-Type':'video/mp4','Content-Length':clip.length});response.end(request.method==='HEAD'?undefined:clip);
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
try{
  const result=JSON.parse(await run(path.join(root,'target/debug/examples/audio-queued.exe'),[engines,data,`http://127.0.0.1:${server.address().port}/original.mp4`,playlist?'playlist':'group']));
  await fs.writeFile(path.join(data,'result.json'),JSON.stringify(result,null,2));
  if(playlist&&(result.probe?.playlist?.entries?.length!==3||result.probe.playlist.overflow))throw Error('Wrong advertised playlist');
  if(result.rows.length!==3||!result.historyReopened)throw Error('Missing group rows');
  const ids=new Set(),indexes=new Set(),outputs=new Set(),fixture=path.toNamespacedPath(await fs.realpath(data));
  for(const row of result.rows){
    if(row.state!=='done'||row.pending_publication!==null||!row.group||row.group.title!=='Synthetic group')throw Error('Group was not committed');
    ids.add(row.group.id);indexes.add(row.group.index);
    const output=await fs.realpath(row.output.path),relative=path.relative(fixture,path.toNamespacedPath(output));
    if(!relative||relative==='..'||relative.startsWith('..'+path.sep)||path.isAbsolute(relative))throw Error('Output outside fixture');
    if(hash(await fs.readFile(output))!==sourceHash||row.output.sha256!==sourceHash)throw Error('Group bytes changed');
    outputs.add(output);
  }
  if(ids.size!==1||indexes.size!==3||![0,1,2].every(index=>indexes.has(index))||outputs.size!==3)throw Error('Group identity, order or outputs lost');
  if((await fs.readdir(path.join(data,'outputs'))).length!==3)throw Error('Unexpected output count');
  if(hash(await fs.readFile(source))!==sourceHash)throw Error('Source changed');
  const evidence={date:new Date().toISOString(),verification:playlist?'real playlist probe and three grouped downloads':'three real grouped downloads from distinct generated links with colliding output names',jobs:3,groupIdentityAndOrderVerified:true,distinctOutputs:true,sourceSha256:sourceHash,allOutputHashesEqualSource:true,hashesAndIdentitiesVerified:true,historyReopened:true,externalPluginsDisabled:true,sourceUnchanged:true,ui:'not exercised',retainedWork:'not deleted; durable ownership contract pending'};
  await fs.writeFile(path.join(root,'spikes/evidence/'+(playlist?'playlist-queue':'group-queue')+'.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}finally{server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}
