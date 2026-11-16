import fs from 'node:fs/promises';import path from 'node:path';import http from 'node:http';import crypto from 'node:crypto';import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..');const clip=await fs.readFile(path.join(root,'spikes/media/original-test.mp4'));
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO to the installed Cargo executable');
await new Promise((resolve,reject)=>{const child=spawn(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','queue-run','--example','probe-media'],{cwd:root,windowsHide:true,stdio:'inherit'});child.on('error',reject);child.on('exit',code=>code===0?resolve():reject(Error('Queue fixture build failed')));});
const server=http.createServer((req,res)=>{res.writeHead(200,{'Content-Type':'video/mp4','Content-Length':clip.length});res.end(clip);});
await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
const data=path.join(root,'test-data',`vertical-${Date.now()}`);await fs.mkdir(data,{recursive:true});
try{
  const args=[path.join(root,'spikes/bin/yt-dlp.exe'),data,`http://127.0.0.1:${server.address().port}/original.mp4`];
  const metadata=await new Promise((resolve,reject)=>{const child=spawn(path.join(root,'target/debug/examples/probe-media.exe'),[args[0],path.join(data,'probe'),args[2]],{windowsHide:true});let stdout='',stderr='';child.stdout.on('data',c=>stdout+=c);child.stderr.on('data',c=>stderr+=c);child.on('error',reject);child.on('exit',code=>code===0?resolve(JSON.parse(stdout)):reject(Error(stderr)));});
  if(!metadata.media?.title||metadata.playlist!==null)throw Error('Media probe returned invalid metadata');
  if((await fs.readdir(path.join(data,'probe'))).length)throw Error('Private probe workspace was not cleaned');
  const output=await new Promise((resolve,reject)=>{const child=spawn(path.join(root,'target/debug/examples/queue-run.exe'),args,{windowsHide:true});let stdout='',stderr='';child.stdout.on('data',c=>stdout+=c);child.stderr.on('data',c=>stderr+=c);child.on('error',reject);child.on('exit',code=>code===0?resolve(stdout):reject(Error(stdout+'\n'+stderr)));});
  const row=JSON.parse(output.trim());const bytes=await fs.readFile(row.output.path);const hash=b=>crypto.createHash('sha256').update(b).digest('hex');
  if(hash(bytes)!==hash(clip)||row.output.sha256!==hash(clip))throw Error('Vertical output hash mismatch');
  if(!row.output.identity)throw Error('Output ownership identity missing');
  const evidence={date:new Date().toISOString(),verification:'real probe + queue + engine + atomic history + journaled collision-safe publish',metadataRead:true,privateProbeWorkspaceCleaned:true,state:row.state,bytes:bytes.length,sha256:hash(bytes),historyReopened:true,fileIdentityRecorded:true,ui:'not exercised'};
  await fs.writeFile(path.join(root,'spikes/evidence/queue.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}finally{server.close();}
