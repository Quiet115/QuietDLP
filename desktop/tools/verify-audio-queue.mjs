import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..');
const engines=path.join(root,'app/src-tauri/resources/engines');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
for(const name of Object.keys(spec)){
  if(hash(await fs.readFile(path.join(engines,name)))!==spec[name].sha256)throw Error('Unverified fixture engine');
}
function run(exe,args){
  return new Promise((resolve,reject)=>{
    const child=spawn(exe,args,{cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe']});
    let stdout='',stderr='';
    const timer=setTimeout(()=>{child.kill();reject(Error('Audio fixture timeout'));},240000);
    child.stdout.on('data',chunk=>{stdout+=chunk;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output limit'));}});
    child.stderr.on('data',chunk=>{stderr=(stderr+chunk).slice(-32768);});
    child.on('error',error=>{clearTimeout(timer);reject(error);});
    child.on('exit',code=>{clearTimeout(timer);if(code===0)resolve(stdout);else reject(Error(stderr));});
  });
}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
await run(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','audio-queued']);
await fs.mkdir(path.join(root,'test-data'),{recursive:true});
const data=await fs.mkdtemp(path.join(root,'test-data/audio-real-'));
const source=path.join(data,'original.mp4');
await run(path.join(engines,'ffmpeg.exe'),['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=4:size=320x180:rate=15','-f','lavfi','-i','sine=frequency=440:duration=4','-c:v','libx264','-pix_fmt','yuv420p','-c:a','aac','-shortest',source]);
const clip=await fs.readFile(source),sourceHash=hash(clip);
let requests=0;
const server=http.createServer((request,response)=>{
  requests++;response.writeHead(200,{'Content-Type':'video/mp4','Content-Length':clip.length});response.end(clip);
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
try{
  const address=`http://127.0.0.1:${server.address().port}/original.mp4`;
  const result=JSON.parse(await run(path.join(root,'target/debug/examples/audio-queued.exe'),[engines,data,address]));
  if(result.rows.length!==11||!result.historyReopened)throw Error('Missing audio rows');
  const outputs=new Set(),rates=new Set(),observations=[];
  for(const row of result.rows){
    if(row.state!=='done'||row.pending_publication!==null||outputs.has(row.output.path))throw Error('Output completion or collision failure');
    outputs.add(row.output.path);rates.add(`${row.quality.audio_format}:${row.quality.audio_bitrate}`);
    if(hash(await fs.readFile(row.output.path))!==row.output.sha256)throw Error('Output hash mismatch');
    const info=JSON.parse(await run(path.join(engines,'ffprobe.exe'),['-v','error','-show_streams','-show_format','-of','json',row.output.path]));
    const audio=info.streams.filter(stream=>stream.codec_type==='audio');
    if(audio.length!==1||info.streams.some(stream=>stream.codec_type==='video'))throw Error('Wrong output tracks');
    const expected={best:'aac',m4a:'aac',mp3:'mp3',opus:'opus',flac:'flac',alac:'alac',wav:'pcm_s16le'}[row.quality.audio_format];
    if(audio[0].codec_name!==expected)throw Error('Wrong output codec');
    if(Math.abs(Number(info.format.duration)-4)>.3)throw Error('Wrong audio duration');
    if(row.quality.audio_format==='mp3'&&Number(audio[0].bit_rate)!==row.quality.audio_bitrate*1000)throw Error('MP3 bitrate changed');
    observations.push({format:row.quality.audio_format,requestedKbps:row.quality.audio_bitrate,codec:audio[0].codec_name,measuredBitrate:audio[0].bit_rate??null,duration:Number(info.format.duration)});
  }
  if(rates.size!==11)throw Error('Audio choice substituted or duplicated');
  if((await fs.readdir(path.join(data,'outputs'))).length!==11)throw Error('Unexpected published outputs');
  if(hash(await fs.readFile(source))!==sourceHash)throw Error('Original changed');
  const evidence={date:new Date().toISOString(),verification:'eleven real audio download presets through queue and verified engines',jobs:11,sourceSha256:sourceHash,sourceUnchanged:true,outputHashesVerified:true,outputIdentitiesVerified:true,historyReopened:true,distinctOutputs:outputs.size,requests,observations,ui:'not exercised'};
  await fs.mkdir(path.join(root,'spikes/evidence'),{recursive:true});
  await fs.writeFile(path.join(root,'spikes/evidence/audio-queue.json'),JSON.stringify(evidence,null,2));
  console.log(JSON.stringify(evidence,null,2));
}finally{
  server.closeAllConnections();await new Promise(resolve=>server.close(resolve));
}
