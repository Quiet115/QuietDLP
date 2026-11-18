import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..'),engines=path.join(root,'app/src-tauri/resources/engines');
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
const unlimited=process.argv[2]==='--unlimited';
if(process.argv.length>3||(process.argv[2]&&!unlimited))throw Error('Expected optional --unlimited');
const limit=unlimited?0:64;
function run(exe,args){return new Promise((resolve,reject)=>{
  const child=spawn(exe,args,{cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe']});let stdout='',stderr='';
  const timer=setTimeout(()=>{child.kill();reject(Error('Speed fixture timed out'));},180000);
  child.stdout.on('data',chunk=>{stdout+=chunk;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output budget exceeded'));}});
  child.stderr.on('data',chunk=>{stderr=(stderr+chunk).slice(-32768);});
  child.on('error',error=>{clearTimeout(timer);reject(error);});
  child.on('exit',code=>{clearTimeout(timer);code===0?resolve(stdout):reject(Error(stderr));});
});}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
for(const name of Object.keys(spec))if(hash(await fs.readFile(path.join(engines,name)))!==spec[name].sha256)throw Error('Fixture engine hash mismatch');
await run(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','audio-queued']);
await fs.mkdir(path.join(root,'test-data'),{recursive:true});
const data=await fs.mkdtemp(path.join(root,'test-data/speed-real-')),source=path.join(data,'original.mp4');
await run(path.join(engines,'ffmpeg.exe'),['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=2:size=320x180:rate=15','-c:v','libx264','-pix_fmt','yuv420p',source]);
// A valid MP4 free box supplies deterministic transfer volume without large media.
const padding=Buffer.alloc(512*1024);padding.writeUInt32BE(padding.length);padding.write('free',4,'ascii');
await fs.appendFile(source,padding);
const clip=await fs.readFile(source),sourceHash=hash(clip);
let requests=0;
const server=http.createServer((request,response)=>{
  if(request.url!=='/original.mp4'){response.writeHead(404);response.end();return;}
  requests++;
  const match=/^bytes=(\d+)-(\d*)$/.exec(request.headers.range??'');
  let first=0,last=clip.length-1;
  if(match){first=Number(match[1]);last=match[2]?Number(match[2]):last;}
  if(first>last||last>=clip.length){response.writeHead(416);response.end();return;}
  const headers={'Content-Type':'video/mp4','Content-Length':last-first+1,'Accept-Ranges':'bytes'};
  if(match)headers['Content-Range']=`bytes ${first}-${last}/${clip.length}`;
  response.writeHead(match?206:200,headers);response.end(request.method==='HEAD'?undefined:clip.subarray(first,last+1));
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
try{
  const started=performance.now();
  const result=JSON.parse(await run(path.join(root,'target/debug/examples/audio-queued.exe'),[engines,data,`http://127.0.0.1:${server.address().port}/original.mp4`,unlimited?'speed-unlimited':'speed']));
  const elapsedSeconds=(performance.now()-started)/1000;
  if(result.rows.length!==1||!result.historyReopened)throw Error('Wrong job/history count');
  const row=result.rows[0];
  if(row.state!=='done'||row.processing.speed_kib!==limit||row.pending_publication!==null)throw Error('Limit or completion not persisted');
  const fixture=path.toNamespacedPath(await fs.realpath(data)),output=await fs.realpath(row.output.path);
  const relative=path.relative(fixture,path.toNamespacedPath(output));
  if(!relative||relative==='..'||relative.startsWith('..'+path.sep)||path.isAbsolute(relative))throw Error('Output outside fixture');
  if(hash(await fs.readFile(output))!==sourceHash||row.output.sha256!==sourceHash||hash(await fs.readFile(source))!==sourceHash)throw Error('Transfer changed bytes');
  const media=JSON.parse(await run(path.join(engines,'ffprobe.exe'),['-v','error','-protocol_whitelist','file,pipe','-show_entries','format=duration','-of','json',output]));
  if(Math.abs(Number(media.format.duration)-2)>0.1)throw Error('Wrong generated media duration');
  await fs.writeFile(path.join(data,'result.json'),JSON.stringify(result,null,2));
  const evidence={date:new Date().toISOString(),transport:'loopback HTTP, generated MP4 with free box',limitKiBPerSecond:limit,bytes:clip.length,elapsedSeconds,approximateEndToEndKiBPerSecond:clip.length/1024/elapsedSeconds,requests,sourceSha256:sourceHash,outputBytesIdentical:true,sourceUnchanged:true,strongIdentityVerified:true,historyReopened:true,storedLimitVerified:true,mediaDurationSeconds:Number(media.format.duration),externalPluginsDisabled:true,ui:'not exercised',scope:'one job; wall time includes engine startup; not a guarantee for every transport or concurrent queue',retainedWork:'not deleted; durable ownership contract pending'};
  await fs.writeFile(path.join(root,'spikes/evidence/'+(unlimited?'speed-unlimited-real':'speed-limit-real')+'.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}finally{server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}
