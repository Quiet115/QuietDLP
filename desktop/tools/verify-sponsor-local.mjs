// Generated media and an injected loopback segment API; no external video/service.
import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..'),engines=path.join(root,'app/src-tauri/resources/engines');
if(process.argv.length!==2)throw Error('No fixture arguments accepted');
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
for(const [name,entry] of Object.entries(spec))if(hash(await fs.readFile(path.join(engines,name)))!==entry.sha256)throw Error('Unverified fixture engine');
await fs.mkdir(path.join(root,'test-data'),{recursive:true});
const data=await fs.mkdtemp(path.join(root,'test-data/sponsor-real-')),temporary=path.join(data,'temp');
await fs.mkdir(temporary);
function run(exe,args){return new Promise((resolve,reject)=>{
  const child=spawn(exe,args,{cwd:data,windowsHide:true,env:{...process.env,TEMP:temporary,TMP:temporary},stdio:['ignore','pipe','pipe']});let stdout='',stderr='';
  const timer=setTimeout(()=>{child.kill();reject(Error('Sponsor fixture timeout'));},180000);
  child.stdout.on('data',chunk=>{stdout+=chunk;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output limit'));}});
  child.stderr.on('data',chunk=>stderr=(stderr+chunk).slice(-32768));
  child.on('error',error=>{clearTimeout(timer);reject(error);});
  child.on('exit',code=>{clearTimeout(timer);code===0?resolve({stdout,stderr}):reject(Error(stderr||stdout));});
});}
const source=path.join(data,'original.mp4');
await run(path.join(engines,'ffmpeg.exe'),['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=8:size=320x180:rate=15','-f','lavfi','-i','sine=frequency=440:duration=8','-c:v','libx264','-g','15','-keyint_min','15','-sc_threshold','0','-pix_fmt','yuv420p','-c:a','aac','-shortest',source]);
const clip=await fs.readFile(source),sourceHash=hash(clip),videoId='QdlpTest001',prefix=hash(videoId).slice(0,4);
let apiRequests=0,mediaRequests=0,forbiddenRequests=0,emptySegments=false;
const server=http.createServer((request,response)=>{
  const url=new URL(request.url,'http://127.0.0.1');
  if(url.pathname===`/api/skipSegments/${prefix}`){
    const categories=JSON.parse(url.searchParams.get('categories')??'null');
    if(url.searchParams.get('service')!=='YouTube'||!Array.isArray(categories)||categories.length!==1||categories[0]!=='sponsor'){
      forbiddenRequests++;response.writeHead(400);response.end();return;
    }
    apiRequests++;const bytes=JSON.stringify([{videoID:videoId,segments:emptySegments?[]:[{segment:[2,4],category:'sponsor',actionType:'skip',videoDuration:8,UUID:'synthetic-segment'}]}]);
    response.writeHead(200,{'Content-Type':'application/json','Content-Length':Buffer.byteLength(bytes)});response.end(bytes);return;
  }
  if(url.pathname!=='/original.mp4'||url.search){forbiddenRequests++;response.writeHead(404);response.end();return;}
  mediaRequests++;const headers={'Content-Type':'video/mp4','Accept-Ranges':'bytes'};
  if(request.headers.range){
    const match=/^bytes=(\d+)-(\d*)$/.exec(request.headers.range),start=match?Number(match[1]):NaN,end=match?.[2]?Number(match[2]):clip.length-1;
    if(!Number.isSafeInteger(start)||!Number.isSafeInteger(end)||start>end||end>=clip.length){response.writeHead(416,{'Content-Range':`bytes */${clip.length}`});response.end();return;}
    response.writeHead(206,{...headers,'Content-Range':`bytes ${start}-${end}/${clip.length}`,'Content-Length':end-start+1});response.end(request.method==='HEAD'?undefined:clip.subarray(start,end+1));return;
  }
  response.writeHead(200,{...headers,'Content-Length':clip.length});response.end(request.method==='HEAD'?undefined:clip);
});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
try{
  const origin=`http://127.0.0.1:${server.address().port}`,observations=[];
  const info={id:videoId,title:'Synthetic segment fixture',extractor:'youtube',extractor_key:'Youtube',webpage_url:`${origin}/synthetic-page`,duration:8,url:`${origin}/original.mp4`,ext:'mp4',format_id:'synthetic',protocol:'http',vcodec:'h264',acodec:'aac',width:320,height:180,fps:15};
  const metadata=path.join(data,'synthetic.info.json');await fs.writeFile(metadata,JSON.stringify(info));
  for(const [kind,mode,empty] of [['video','remove',false],['video','mark',false],['audio','remove',false],['video','remove',true]]){
    emptySegments=empty;
    const directory=path.join(data,kind+'-'+mode+(empty?'-empty':''));await fs.mkdir(directory);
    const args=['--ignore-config','--no-plugin-dirs','--no-cache-dir','--proxy','','--no-playlist','--no-simulate','--ffmpeg-location',engines,'--load-info-json',metadata,'--sponsorblock-api',origin,'--sponsorblock-'+mode,'sponsor','-o',path.join(directory,'result.%(ext)s')];
    if(mode==='mark')args.push('--embed-chapters');
    if(kind==='audio')args.push('-x','--audio-format','mp3','--audio-quality','192K');
    const result=await run(path.join(engines,'yt-dlp.exe'),args);
    if(!result.stdout.includes(empty?'No matching segments':'Found 1 segments'))throw Error('Synthetic segment was not used');
    const output=path.join(directory,kind==='audio'?'result.mp3':'result.mp4');
    const details=JSON.parse((await run(path.join(engines,'ffprobe.exe'),['-v','error','-show_streams','-show_chapters','-show_format','-of','json',output])).stdout);
    const duration=Number(details.format.duration),expected=mode==='remove'&&!empty?6:8;
    if(Math.abs(duration-expected)>.3)throw Error('Wrong segment processing duration');
    const chapters=details.chapters??[];
    if(mode==='mark'&&!chapters.some(chapter=>Math.abs(Number(chapter.start_time)-2)<.1&&Math.abs(Number(chapter.end_time)-4)<.1&&chapter.tags?.title?.includes('Sponsor')))throw Error('Requested chapter missing');
    if(details.streams.some(stream=>stream.codec_type==='video')!==(kind==='video'))throw Error('Wrong stream type');
    if(empty&&hash(await fs.readFile(output))!==sourceHash)throw Error('No-segment video changed');
    observations.push({kind,mode,emptySegments:empty,duration,codecs:details.streams.map(stream=>stream.codec_name),chapters:chapters.map(chapter=>({start:Number(chapter.start_time),end:Number(chapter.end_time),title:chapter.tags?.title})),sha256:hash(await fs.readFile(output))});
  }
  if(apiRequests!==4||mediaRequests<4||forbiddenRequests!==0||hash(await fs.readFile(source))!==sourceHash)throw Error('Fixture request/source invariant failed');
  const evidence={date:new Date().toISOString(),verification:'pinned real engine with synthetic loaded metadata, generated media and injected loopback SponsorBlock API',apiRequests,mediaRequests,forbiddenRequests,sourceSha256:sourceHash,originalUnchanged:true,observations,queue:'separate fake-process integration tests; this fixture does not exercise the queue',externalService:'not contacted',ui:'not exercised'};
  await fs.writeFile(path.join(root,'spikes/evidence/sponsor-local.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}finally{server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}
