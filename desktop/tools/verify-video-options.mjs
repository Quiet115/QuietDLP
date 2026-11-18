import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..'),engines=path.join(root,'app/src-tauri/resources/engines');
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
for(const name of Object.keys(spec))if(hash(await fs.readFile(path.join(engines,name)))!==spec[name].sha256)throw Error('Unverified fixture engine');
function run(exe,args){return new Promise((resolve,reject)=>{
  const child=spawn(exe,args,{cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe']});let stdout='',stderr='';
  const timer=setTimeout(()=>{child.kill();reject(Error('Video fixture timeout'));},240000);
  child.stdout.on('data',chunk=>{stdout+=chunk;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output limit'));}});
  child.stderr.on('data',chunk=>{stderr=(stderr+chunk).slice(-32768);});
  child.on('error',error=>{clearTimeout(timer);reject(error);});
  child.on('exit',code=>{clearTimeout(timer);code===0?resolve(stdout):reject(Error(stderr));});
});}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
await run(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','audio-queued']);
await fs.mkdir(path.join(root,'test-data'),{recursive:true});
const data=await fs.mkdtemp(path.join(root,'test-data/video-options-')),source=path.join(data,'original.mp4');
await run(path.join(engines,'ffmpeg.exe'),['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=4:size=320x180:rate=15','-f','lavfi','-i','sine=frequency=440:duration=4','-c:v','libx264','-pix_fmt','yuv420p','-c:a','aac','-shortest',source]);
const clip=await fs.readFile(source),sourceHash=hash(clip);
const captions={es:'WEBVTT\n\n00:00.000 --> 00:02.000\nEnsayo español\n\n00:02.000 --> 00:04.000\nSegunda parte\n',en:'WEBVTT\n\n00:00.000 --> 00:02.000\nEnglish fixture\n\n00:02.000 --> 00:04.000\nSecond part\n'};
const server=http.createServer((request,response)=>{
  let bytes,type;
  if(request.url==='/page.html'){
    bytes=Buffer.from('<!doctype html><title>Synthetic subtitles</title><video src="/original.mp4" controls><track kind="subtitles" srclang="es" src="/es.vtt"><track kind="subtitles" srclang="en" src="/en.vtt"></video>');type='text/html';
  }else if(request.url==='/chapters.html'){
    const metadata={'@context':'https://schema.org','@type':'VideoObject',name:'Synthetic chapters',duration:'PT4S',contentUrl:`http://127.0.0.1:${server.address().port}/original.mp4`,encodingFormat:'video/mp4',hasPart:[{'@type':'Clip',name:'First chapter',startOffset:0,endOffset:2},{'@type':'Clip',name:'Second chapter',startOffset:2,endOffset:4}]};
    bytes=Buffer.from(`<!doctype html><title>Synthetic chapters</title><script type="application/ld+json">${JSON.stringify(metadata)}</script>`);type='text/html';
  }else if(request.url==='/original.mp4'){bytes=clip;type='video/mp4';}
  else if(request.url==='/es.vtt'||request.url==='/en.vtt'){bytes=Buffer.from(captions[request.url.slice(1,3)]);type='text/vtt';}
  else{response.writeHead(404);response.end();return;}
  response.writeHead(200,{'Content-Type':type,'Content-Length':bytes.length});response.end(request.method==='HEAD'?undefined:bytes);
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
try{
  const result=JSON.parse(await run(path.join(root,'target/debug/examples/audio-queued.exe'),[engines,data,`http://127.0.0.1:${server.address().port}/page.html`,'video-options']));
  await fs.writeFile(path.join(data,'result.json'),JSON.stringify(result,null,2));
  if(result.rows.length!==3||!result.historyReopened)throw Error('Missing video rows');
  if(result.chapterProbe?.media?.chapterCount!==2||result.probe?.media?.subtitles?.length!==2)throw Error('Probe did not advertise fixture chapters and subtitles');
  const observations=[];
  for(const row of result.rows){
    const output=await fs.realpath(row.output?.path??'');
    const relative=path.relative(path.toNamespacedPath(await fs.realpath(data)),path.toNamespacedPath(output));
    if(!relative||relative==='..'||relative.startsWith('..'+path.sep)||path.isAbsolute(relative)||row.state!=='done'||row.pending_publication!==null)throw Error('Unexpected video output');
    if(hash(await fs.readFile(output))!==row.output.sha256)throw Error('Video output hash mismatch');
    const info=JSON.parse(await run(path.join(engines,'ffprobe.exe'),['-v','error','-protocol_whitelist','file,pipe','-format_whitelist','mov,matroska','-show_streams','-show_chapters','-show_format','-of','json',output]));
    const expected=row.processing.subtitles?.mode==='mkv'?'mkv':'mp4';
    if(path.extname(output)!=='.'+expected)throw Error('Wrong subtitle container');
    const subtitles=info.streams.filter(stream=>stream.codec_type==='subtitle');
    if(row.processing.subtitles&&(subtitles.length!==2||!subtitles.some(stream=>stream.tags?.language==='spa')||!subtitles.some(stream=>stream.tags?.language==='eng')))throw Error('Missing subtitle languages');
    if(subtitles.some(stream=>stream.codec_name!==(expected==='mkv'?'subrip':'mov_text')))throw Error('Wrong subtitle codec');
    if(row.processing.embed_chapters&&(info.chapters?.length!==2||info.chapters[0].tags?.title!=='First chapter'||info.chapters[1].tags?.title!=='Second chapter'||Math.abs(Number(info.chapters[1].start_time)-2)>0.1))throw Error('Chapter times or names missing');
    if(!info.streams.some(stream=>stream.codec_name==='h264')||!info.streams.some(stream=>stream.codec_name==='aac'))throw Error('Source codecs changed');
    for(let index=0;index<subtitles.length;index++){
      const extracted=await run(path.join(engines,'ffmpeg.exe'),['-hide_banner','-nostdin','-loglevel','error','-protocol_whitelist','file,pipe','-format_whitelist','mov,matroska','-i',output,'-map',`0:s:${index}`,'-f','srt','pipe:1']);
      if(!extracted.includes(subtitles[index].tags.language==='spa'?'Ensayo español':'English fixture'))throw Error('Subtitle text lost');
    }
    observations.push({container:expected,subtitleCodecs:subtitles.map(stream=>stream.codec_name),languages:subtitles.map(stream=>stream.tags.language),chapterTitles:info.chapters.map(chapter=>chapter.tags.title),duration:Number(info.format.duration),subtitleTextVerified:subtitles.length?true:null});
  }
  if((await fs.readdir(path.join(data,'outputs'))).length!==3)throw Error('Unexpected sidecars published');
  if(hash(await fs.readFile(source))!==sourceHash)throw Error('Original fixture changed');
  const evidence={date:new Date().toISOString(),verification:'real queue embedded subtitles and chapters in separate advertised fixture pages',jobs:3,sourceSha256:sourceHash,sourceUnchanged:true,hashesAndIdentitiesVerified:true,historyReopened:true,observations,externalPluginsDisabled:true,ui:'not exercised',retainedWork:'not deleted; durable ownership contract pending'};
  await fs.writeFile(path.join(root,'spikes/evidence/video-options.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}finally{server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}
