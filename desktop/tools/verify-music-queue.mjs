import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..'),engines=path.join(root,'app/src-tauri/resources/engines');
const defaults=process.argv[3]==='defaults';
if(process.argv.length>4||(process.argv[3]&&!defaults))throw Error('Expected optional defaults mode');
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
for(const name of Object.keys(spec))if(hash(await fs.readFile(path.join(engines,name)))!==spec[name].sha256)throw Error('Unverified fixture engine');
function run(exe,args){return new Promise((resolve,reject)=>{
  const child=spawn(exe,args,{cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe']});let stdout='',stderr='';
  const timer=setTimeout(()=>{child.kill();reject(Error('Music fixture timeout'));},240000);
  child.stdout.on('data',chunk=>{stdout+=chunk;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output limit'));}});
  child.stderr.on('data',chunk=>{stderr=(stderr+chunk).slice(-32768);});
  child.on('error',error=>{clearTimeout(timer);reject(error);});
  child.on('exit',code=>{clearTimeout(timer);code===0?resolve(stdout):reject(Error(stderr));});
});}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
await run(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','audio-queued']);
await fs.mkdir(path.join(root,'test-data'),{recursive:true});
const imageFormat=process.argv[2]??'jpg';if(!['jpg','png','webp','none'].includes(imageFormat))throw Error('Unsupported fixture image format');
const imageEncoding=imageFormat==='none'?'jpg':imageFormat;
const data=await fs.mkdtemp(path.join(root,'test-data/music-real-')),source=path.join(data,'original.mp4'),image=path.join(data,'poster.'+imageEncoding);
const ffmpeg=path.join(engines,'ffmpeg.exe');
await run(ffmpeg,['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=4:size=320x180:rate=15','-f','lavfi','-i','sine=frequency=440:duration=4','-c:v','libx264','-pix_fmt','yuv420p','-c:a','aac','-shortest',source]);
await run(ffmpeg,['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','color=c=blue:s=640x360','-frames:v','1',image]);
const clip=await fs.readFile(source),picture=await fs.readFile(image),sourceHash=hash(clip),imageHash=hash(picture);
const server=http.createServer((request,response)=>{
  let bytes,type;
  if(request.url==='/page.html'){
    const imageMeta=imageFormat==='none'?'':`<meta property="og:image" content="http://127.0.0.1:${server.address().port}/poster.${imageFormat}">`;
    bytes=Buffer.from(`<!doctype html><title>Synthetic Artist - Synthetic Song (Official Audio)</title><meta property="og:title" content="Synthetic Artist - Synthetic Song (Official Audio)">${imageMeta}<video src="/original.mp4" controls></video>`);type='text/html';
  }else if(request.url==='/original.mp4'){bytes=clip;type='video/mp4';}
  else if(request.url==='/poster.'+imageFormat){bytes=picture;type=imageFormat==='jpg'?'image/jpeg':'image/'+imageFormat;}
  else{response.writeHead(404);response.end();return;}
  response.writeHead(200,{'Content-Type':type,'Content-Length':bytes.length});response.end(request.method==='HEAD'?undefined:bytes);
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
try{
  const result=JSON.parse(await run(path.join(root,'target/debug/examples/audio-queued.exe'),[engines,data,`http://127.0.0.1:${server.address().port}/page.html`,defaults?'music-defaults':'music']));
  if(result.rows.length!==(defaults?1:2)||!result.historyReopened)throw Error('Missing music rows');
  const observations=[];
  for(const row of result.rows){
    if(row.state!=='done'||!row.processing.cover||row.pending_publication!==null)throw Error('Processing options not committed');
    if(hash(await fs.readFile(row.output.path))!==row.output.sha256)throw Error('Music output hash mismatch');
    const info=JSON.parse(await run(path.join(engines,'ffprobe.exe'),['-v','error','-show_streams','-show_format','-of','json',row.output.path]));
    const cover=info.streams.find(stream=>stream.disposition?.attached_pic===1);
    if(Boolean(cover)!==(imageFormat!=='none'))throw Error('Unexpected embedded cover presence');
    if(row.quality.kind==='audio'){
      if(cover&&(cover.width!==360||cover.height!==360))throw Error('Audio cover not square');
      if(info.format.tags?.artist!=='Synthetic Artist'||info.format.tags?.title!=='Synthetic Song (1)')throw Error('Artist or song tags not cleaned');
      if(path.basename(row.output.path)!==`Synthetic Artist - Synthetic Song (1).${defaults?'m4a':'mp3'}`)throw Error('Music output name not cleaned');
    }else if(cover&&(cover.width!==640||cover.height!==360))throw Error('Video cover framing changed');
    if(defaults&&!info.streams.some(stream=>stream.codec_name==='aac'))throw Error('Default M4A codec mismatch');
    observations.push({kind:row.quality.kind,coverWidth:cover?.width??null,coverHeight:cover?.height??null,artist:info.format.tags?.artist??null,title:info.format.tags?.title??null,duration:Number(info.format.duration)});
  }
  if(hash(await fs.readFile(source))!==sourceHash||hash(await fs.readFile(image))!==imageHash)throw Error('Original fixture changed');
  const evidence={date:new Date().toISOString(),verification:defaults?'real default M4A processing preferences in queue':'real queue names/tags and embedded covers from a generated page, audio and image',jobs:result.rows.length,defaults,imageFormat,externalPluginsDisabled:true,sourceUnchanged:true,imageUnchanged:true,sourceSha256:sourceHash,imageSha256:imageHash,hashesAndIdentitiesVerified:true,historyReopened:true,observations,ui:'not exercised',retainedWork:'not deleted; durable ownership contract pending'};
  await fs.writeFile(path.join(root,'spikes/evidence/'+(defaults?'music-defaults-':'music-queue-')+imageFormat+'.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}finally{server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}
