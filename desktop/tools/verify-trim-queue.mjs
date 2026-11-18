import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..'),engines=path.join(root,'app/src-tauri/resources/engines');
const filename=process.argv[2]==='filename';
if(process.argv.length>3||(process.argv[2]&&!filename))throw Error('Expected no argument or filename');
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
for(const name of Object.keys(spec))if(hash(await fs.readFile(path.join(engines,name)))!==spec[name].sha256)throw Error('Unverified fixture engine');
function run(exe,args){return new Promise((resolve,reject)=>{
  const child=spawn(exe,args,{cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe']});let stdout='',stderr='';
  const timer=setTimeout(()=>{child.kill();reject(Error('Trim fixture timeout'));},240000);
  child.stdout.on('data',chunk=>{stdout+=chunk;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output limit'));}});
  child.stderr.on('data',chunk=>{stderr=(stderr+chunk).slice(-32768);});
  child.on('error',error=>{clearTimeout(timer);reject(error);});
  child.on('exit',code=>{clearTimeout(timer);code===0?resolve(stdout):reject(Error(stderr));});
});}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
await run(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','audio-queued']);
await fs.mkdir(path.join(root,'test-data'),{recursive:true});
const data=await fs.mkdtemp(path.join(root,'test-data/trim-real-')),source=path.join(data,'original.mp4');
await run(path.join(engines,'ffmpeg.exe'),['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=8:size=320x180:rate=15','-f','lavfi','-i','sine=frequency=440:duration=8','-c:v','libx264','-pix_fmt','yuv420p','-c:a','aac','-shortest',source]);
const clip=await fs.readFile(source),sourceHash=hash(clip);
let rangedRequests=0;
const server=http.createServer((request,response)=>{
  if(request.url!=='/original.mp4'){response.writeHead(404);response.end();return;}
  const headers={'Content-Type':'video/mp4','Accept-Ranges':'bytes'};
  if(request.headers.range){
    const match=/^bytes=(\d+)-(\d*)$/.exec(request.headers.range);
    const start=match?Number(match[1]):NaN,end=match?.[2]?Number(match[2]):clip.length-1;
    if(!Number.isSafeInteger(start)||!Number.isSafeInteger(end)||start>end||end>=clip.length){response.writeHead(416,{'Content-Range':`bytes */${clip.length}`});response.end();return;}
    rangedRequests++;response.writeHead(206,{...headers,'Content-Range':`bytes ${start}-${end}/${clip.length}`,'Content-Length':end-start+1});
    response.end(request.method==='HEAD'?undefined:clip.subarray(start,end+1));return;
  }
  response.writeHead(200,{...headers,'Content-Length':clip.length});response.end(request.method==='HEAD'?undefined:clip);
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
try{
  const address=`http://127.0.0.1:${server.address().port}/original.mp4`;
  const result=JSON.parse(await run(path.join(root,'target/debug/examples/audio-queued.exe'),[engines,data,address,filename?'filename':'trim']));
  if(result.rows.length!==(filename?3:2)||!result.historyReopened)throw Error('Missing trimmed rows');
  const observations=[];
  for(const row of result.rows){
    if(row.state!=='done'||row.trim.start!==2||row.trim.end!==5||row.pending_publication!==null)throw Error('Trim not committed');
    if(!path.basename(row.output.path).includes('0m02s-0m05s'))throw Error('Trim filename missing');
    if(filename&&(row.processing.filename!=='..Preview(exec)s{title}'||!path.basename(row.output.path).startsWith('..Preview(exec)s')||path.basename(row.output.path).includes('%')))throw Error('Unsafe filename syntax survived');
    if(hash(await fs.readFile(row.output.path))!==row.output.sha256)throw Error('Trim hash mismatch');
    const info=JSON.parse(await run(path.join(engines,'ffprobe.exe'),['-v','error','-show_streams','-show_format','-of','json',row.output.path]));
    const duration=Number(info.format.duration),video=info.streams.some(stream=>stream.codec_type==='video');
    if(Math.abs(duration-3)>.3||video!==(row.quality.kind==='video'))throw Error('Wrong trimmed tracks or duration');
    observations.push({kind:row.quality.kind,start:2,end:5,duration,codecs:info.streams.map(stream=>stream.codec_name),...(filename?{filename:path.basename(row.output.path)}:{})});
  }
  if(filename&&new Set(result.rows.map(row=>row.output.path.toLowerCase())).size!==3)throw Error('Repeated name overwritten');
  if(hash(await fs.readFile(source))!==sourceHash)throw Error('Original changed');
  const evidence={date:new Date().toISOString(),verification:filename?'real queue custom filenames, sanitization, collision and 2–5-second trims':'real queue trims 2–5 seconds of generated 8-second video and audio',jobs:result.rows.length,...(filename?{globalPreferenceJobs:2,explicitPatternJobs:1}:{}),rangedRequests,originalUnchanged:true,sourceSha256:sourceHash,hashesAndIdentitiesVerified:true,historyReopened:true,observations,ui:'not exercised',retainedWork:'not deleted; durable ownership contract pending'};
  await fs.writeFile(path.join(root,filename?'spikes/evidence/filename-queue.json':'spikes/evidence/trim-queue.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}finally{server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}
