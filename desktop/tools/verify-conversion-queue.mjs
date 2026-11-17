import fs from 'node:fs/promises';
import path from 'node:path';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
const binaries={};
for(const name of ['yt-dlp.exe','ffmpeg.exe','ffprobe.exe']){
  const file=path.join(root,spec[name].fixture);
  if(hash(await fs.readFile(file))!==spec[name].sha256)throw Error('Unverified fixture engine');
  binaries[name]=file;
}
function run(exe,args,{allowFailure=false}={}){
  return new Promise((resolve,reject)=>{
    const child=spawn(exe,args,{cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe']});
    let stdout='',stderr='';
    const timer=setTimeout(()=>{child.kill();reject(Error('Fixture process timed out'));},90000);
    child.stdout.on('data',c=>{stdout+=c;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output limit'));}});
    child.stderr.on('data',c=>{stderr=(stderr+c).slice(-32768);});
    child.on('error',error=>{clearTimeout(timer);reject(error);});
    child.on('exit',code=>{clearTimeout(timer);if(code!==0&&!allowFailure)reject(Error(stderr));else resolve({code,stdout,stderr});});
  });
}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
await run(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','convert-queued']);
const data=path.join(root,'test-data',`conversion-queue-real-${Date.now()}`);
await fs.mkdir(data,{recursive:true});
const source=path.join(data,'Synthetic ü 🦀.mp4');
await run(binaries['ffmpeg.exe'],['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=4:size=320x180:rate=15','-f','lavfi','-i','sine=frequency=440:duration=4','-c:v','libx264','-pix_fmt','yuv420p','-c:a','aac','-shortest',source]);
const sourceHash=hash(await fs.readFile(source));
const example=path.join(root,'target/debug/examples/convert-queued.exe');
const invoke=async target=>JSON.parse((await run(example,[binaries['yt-dlp.exe'],binaries['ffmpeg.exe'],binaries['ffprobe.exe'],data,source,target])).stdout);
const results=[await invoke('a-mp3-192'),await invoke('a-mp3-192'),await invoke('v-mkv')];
const outputs=new Set();
for(const result of results){
  const {row,events}=result;
  if(row.state!=='done'||row.progress!==100||row.pending_publication!==null||!result.historyReopened)throw Error('Queue completion was not committed');
  if(!events.some(event=>event.state==='queued')||!events.some(event=>event.state==='processing')||events.at(-1).state!=='done')throw Error('Queue state sequence missing');
  if(outputs.has(row.output.path))throw Error('Output overwritten');
  outputs.add(row.output.path);
  if(hash(await fs.readFile(row.output.path))!==row.output.sha256)throw Error('Published hash mismatch');
}
const inspect=async file=>JSON.parse((await run(binaries['ffprobe.exe'],['-v','error','-show_format','-show_streams','-of','json',file])).stdout);
const audio=await inspect(results[0].row.output.path),video=await inspect(results[2].row.output.path);
if(audio.streams[0].codec_name!=='mp3'||audio.streams.some(s=>s.codec_type==='video'))throw Error('Wrong audio output');
if(!video.streams.some(s=>s.codec_name==='h264')||!video.streams.some(s=>s.codec_name==='aac'))throw Error('Wrong video copy output');
if(Math.abs(Number(audio.format.duration)-4)>.25)throw Error('Wrong output duration');
if(hash(await fs.readFile(source))!==sourceHash)throw Error('Original changed');
const stored=JSON.parse(await fs.readFile(path.join(data,'state/queue.json'),'utf8'));
function containsSource(value){if(typeof value==='string')return value.includes(source);if(Array.isArray(value))return value.some(containsSource);return value&&typeof value==='object'&&Object.values(value).some(containsSource);}
if(containsSource(stored))throw Error('Source grant path was persisted');
if((await fs.readdir(path.join(data,'state/conversion-work'))).length)throw Error('Private work not cleaned');
if((await fs.readdir(path.join(data,'outputs'))).length!==3)throw Error('Unexpected outputs');
const evidence={date:new Date().toISOString(),verification:'real local selection capability + shared queue + ffprobe/ffmpeg + publication journal + reopened history',jobs:3,states:['queued','processing','done'],sourceUnchanged:true,sourceSha256:sourceHash,sourcePathPersisted:false,readLockedVerifiedBinariesExecuted:true,collisionPreserved:true,privateWorkCleaned:true,audioCodec:'mp3',videoCodecs:['h264','aac'],durationSeconds:Number(audio.format.duration),ui:'not exercised'};
await fs.mkdir(path.join(root,'spikes/evidence'),{recursive:true});
await fs.writeFile(path.join(root,'spikes/evidence/conversion-queue.json'),JSON.stringify(evidence,null,2));
console.log(JSON.stringify(evidence,null,2));
