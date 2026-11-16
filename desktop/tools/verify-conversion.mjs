import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
const binaries={};
for(const name of ['ffmpeg.exe','ffprobe.exe']){
  const entry=spec[name], file=path.join(root,entry.fixture);
  if(hash(await fs.readFile(file))!==entry.sha256)throw Error('Unverified fixture engine');
  binaries[name]=file;
}
function run(exe,args,{cwd=root,allowFailure=false}={}){
  return new Promise((resolve,reject)=>{
    const child=spawn(exe,args,{cwd,windowsHide:true,stdio:['ignore','pipe','pipe']});
    let stdout='',stderr='';
    const timer=setTimeout(()=>{child.kill();reject(Error('Fixture process timed out'));},90000);
    child.stdout.on('data',c=>{stdout+=c;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output limit'));}});
    child.stderr.on('data',c=>{stderr=(stderr+c).slice(-32768);});
    child.on('error',error=>{clearTimeout(timer);reject(error);});
    child.on('exit',code=>{clearTimeout(timer);if(code!==0&&!allowFailure)reject(Error(stderr));else resolve({code,stdout,stderr});});
  });
}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
await run(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','convert-media']);
const data=path.join(root,'test-data',`conversion-real-${Date.now()}`);
await fs.mkdir(data,{recursive:true});
const source=path.join(data,'Synthetic ü 🦀.mp4');
await run(binaries['ffmpeg.exe'],['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=4:size=320x180:rate=15','-f','lavfi','-i','sine=frequency=440:duration=4','-c:v','libx264','-pix_fmt','yuv420p','-c:a','aac','-shortest','-metadata','title=Synthetic media',source]);
const originalHash=hash(await fs.readFile(source));
const example=path.join(root,'target/debug/examples/convert-media.exe');
const invoke=async(input,target,allowFailure=false)=>run(example,[binaries['ffmpeg.exe'],binaries['ffprobe.exe'],data,input,target],{allowFailure});
const first=JSON.parse((await invoke(source,'a-mp3-192')).stdout);
const second=JSON.parse((await invoke(source,'a-mp3-192')).stdout);
const video=JSON.parse((await invoke(source,'v-mkv')).stdout);
if(first.output.path===second.output.path)throw Error('Output was overwritten');
for(const result of [first,second,video]){
  if(result.progress.at(-1)!==100||!result.output.identity)throw Error('Completion or ownership missing');
  if(hash(await fs.readFile(result.output.path))!==result.output.sha256)throw Error('Published hash mismatch');
}
const inspect=async file=>JSON.parse((await run(binaries['ffprobe.exe'],['-v','error','-show_format','-show_streams','-of','json',file])).stdout);
const audioInfo=await inspect(first.output.path),videoInfo=await inspect(video.output.path);
if(audioInfo.streams.some(s=>s.codec_type==='video')||audioInfo.streams[0].codec_name!=='mp3')throw Error('Audio target mismatch');
if(!videoInfo.streams.some(s=>s.codec_name==='h264')||!videoInfo.streams.some(s=>s.codec_name==='aac'))throw Error('Video copy mismatch');
if(Math.abs(Number(audioInfo.format.duration)-4)>0.25)throw Error('Duration mismatch');
let requests=0;
const server=http.createServer((req,res)=>{requests++;res.writeHead(404);res.end();});
await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
try{
  const disguised=path.join(data,'not-a-video.mp4');
  await fs.writeFile(disguised,`#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXTINF:4,\nhttp://127.0.0.1:${server.address().port}/unexpected.ts\n#EXT-X-ENDLIST\n`);
  const rejected=await invoke(disguised,'a-mp3-192',true);
  if(rejected.code===0||!rejected.stderr.includes('unsupported_local_media')||requests!==0)throw Error('Disguised playlist was not safely rejected');
}finally{server.close();}
if(hash(await fs.readFile(source))!==originalHash)throw Error('Source changed');
if((await fs.readdir(path.join(data,'work'))).length)throw Error('Private snapshots left behind');
if((await fs.readdir(path.join(data,'outputs'))).length!==3)throw Error('Unexpected published files');
const evidence={date:new Date().toISOString(),verification:'real local read grant + private snapshot + ffprobe + ffmpeg + journaled publication',sourceUnchanged:true,sourceSha256:originalHash,audioCodec:'mp3',videoCodecs:['h264','aac'],durationSeconds:Number(audioInfo.format.duration),collisionPreserved:true,disguisedPlaylistRejected:true,unexpectedNetworkRequests:requests,privateWorkCleaned:true,ui:'not exercised'};
await fs.mkdir(path.join(root,'spikes/evidence'),{recursive:true});
await fs.writeFile(path.join(root,'spikes/evidence/conversion.json'),JSON.stringify(evidence,null,2));
console.log(JSON.stringify(evidence,null,2));
