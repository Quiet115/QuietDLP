import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..');
const clip=await fs.readFile(path.join(root,'spikes/media/original-test.mp4'));
const hash=data=>crypto.createHash('sha256').update(data).digest('hex');
let resumedRequests=0;
const server=http.createServer((req,res)=>{
  const start=Number(req.headers.range?.match(/bytes=(\d+)-/)?.[1]??0);
  if(start) resumedRequests++;
  res.writeHead(start?206:200,{'Content-Type':'video/mp4','Content-Length':clip.length-start,'Accept-Ranges':'bytes',...(start?{'Content-Range':`bytes ${start}-${clip.length-1}/${clip.length}`}:{})});
  res.end(clip.subarray(start));
});
await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
const url=`http://127.0.0.1:${server.address().port}/original.mp4`;
const runner=path.join(root,'target/debug/examples/run-engine.exe');
const engine=path.join(root,'spikes/bin/yt-dlp.exe');
const work=path.join(root,'spikes/work',...(process.env.QDLP_SHORT_PATH?['short-雪🎵']:Array(8).fill('long-unicode-path-雪🎵-directory')));
await fs.mkdir(work,{recursive:true});
async function run(name,cancel){
  return new Promise((resolve,reject)=>{
    const output=path.toNamespacedPath(path.join(work,name));
    const child=spawn(runner,[engine,path.join(root,'spikes/work'),'--ignore-config','--no-cache-dir','--no-playlist','--newline','--progress-template','download:%(progress)j','--continue','--limit-rate','1M','-o',output,'--',url],{windowsHide:true,env:{...process.env,...(cancel?{QDLP_CANCEL_AFTER_MS:'3000'}:{})}});
    let stdout='',stderr=''; child.stdout.on('data',chunk=>stdout+=chunk);child.stderr.on('data',chunk=>stderr+=chunk);
    child.on('error',reject);child.on('exit',code=>code===0?resolve({stdout,stderr}):reject(Error(`runner exit ${code}: ${stderr}\n${stdout}`)));
  });
}
try{
  const pause=await run('resume 雪🎵.mp4',true);
  const partial=await fs.stat(path.join(work,'resume 雪🎵.mp4.part'));
  if(partial.size<=0||partial.size>=clip.length)throw Error('No resumable partial file');
  const resumed=await run('resume 雪🎵.mp4',false);
  const clean=await run('clean 雪🎵.mp4',false);
  const resumedBytes=await fs.readFile(path.join(work,'resume 雪🎵.mp4'));
  const cleanBytes=await fs.readFile(path.join(work,'clean 雪🎵.mp4'));
  if(hash(resumedBytes)!==hash(clip)||hash(cleanBytes)!==hash(clip)||!resumedRequests)throw Error('Resume or hash verification failed');
  const progress=[pause,resumed,clean].flatMap(run=>run.stdout.split('\n').filter(line=>line.startsWith('{')).map(line=>JSON.parse(line)));
  if(!progress.some(item=>item.status==='finished'))throw Error('No completed progress event');
  const result={verification:'V1 generated clip',sha256:hash(clip),bytes:clip.length,partialBytes:partial.size,resumedRequests,progressEvents:progress.length,pathLength:work.length+30,unicode:true,console:'CREATE_NO_WINDOW; visual observation pending',orphanTests:'separate Rust process-tree tests'};
  await fs.writeFile(path.join(root,'spikes/evidence/v1.json'),JSON.stringify(result,null,2));
  console.log(JSON.stringify(result,null,2));
}finally{server.close();}
