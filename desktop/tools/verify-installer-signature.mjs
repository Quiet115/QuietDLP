import fs from 'node:fs/promises';
import {createReadStream} from 'node:fs';
import path from 'node:path';
import {createServer} from 'node:http';
import {Transform} from 'node:stream';
import {spawn} from 'node:child_process';
import {verifyArtifact} from './artifact.mjs';
const root=path.resolve(import.meta.dirname,'..');
const record=JSON.parse((await fs.readFile(path.join(root,'dist/build.json'),'utf8')).replace(/^\uFEFF/,''));
if(record.unsignedTestBuild!==true||record.published!==false)throw Error('Signature fixture requires an unpublished unsigned test build');
const verified=await verifyArtifact(root,record),artifact=path.join(root,verified.relativePath);
const cli=process.env.QDLP_TAURI_CLI,cargo=process.env.QDLP_CARGO;
if(!cli||!cargo)throw Error('Set QDLP_TAURI_CLI and QDLP_CARGO');
const fixture=await fs.mkdtemp(path.join(root,'spikes/installer-signature-'));
const key=path.join(fixture,'test-only.key');
const env={};
for(const name of Object.keys(process.env))if(!name.startsWith('TAURI_SIGNING_'))env[name]=process.env[name];
env.TAURI_SIGNING_PRIVATE_KEY_PATH=key;env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD='quietdlp-test-only';
function run(exe,args,childEnv=env,visible=false){
  return new Promise((resolve,reject)=>{
    const child=spawn(exe,args,{cwd:root,env:childEnv,windowsHide:true,stdio:['ignore','pipe','pipe']});
    const timer=setTimeout(()=>{child.kill();reject(Error('Signature fixture timed out'));},180000);
    child.stdout.on('data',chunk=>{if(visible)process.stdout.write(chunk);});
    child.stderr.on('data',chunk=>{if(visible)process.stderr.write(chunk);});
    child.on('error',error=>{clearTimeout(timer);reject(error);});
    child.on('exit',code=>{clearTimeout(timer);code===0?resolve():reject(Error('Installer signature fixture failed'));});
  });
}
await run(process.execPath,[cli,'signer','generate','--ci','-p','quietdlp-test-only','-w',key]);
await run(process.execPath,[cli,'signer','sign','-f',key,'-p','quietdlp-test-only','--app-version',record.version,artifact]);
const signature=(await fs.readFile(artifact+'.sig','utf8')).trim();
await fs.writeFile(path.join(fixture,'artifact.json'),JSON.stringify({version:record.version,bytes:verified.bytes,sha256:verified.sha256}));
let base;
const requests=new Set(),streams=new Set();
const server=createServer((req,res)=>{
  const requested=new URL(req.url,base).pathname;
  requests.add(requested);
  const scenario=requested.split('/').at(-1);
  if(requested.startsWith('/manifest/')){
    res.setHeader('Content-Type','application/json');
    res.end(JSON.stringify({version:scenario==='inflated-version'?'999.0.0':record.version,
      notes:'Local installer signature fixture',pub_date:new Date().toISOString(),
      url:base+'/payload/'+scenario,signature:scenario==='bad-signature'?'invalid':signature}));
    return;
  }
  if(!requested.startsWith('/payload/')){res.writeHead(404);res.end();return;}
  res.setHeader('Content-Length',String(verified.bytes+(scenario==='cut'?100:0)));
  res.setHeader('Connection','close');
  const input=createReadStream(artifact);streams.add(input);
  input.on('close',()=>streams.delete(input));input.on('error',()=>res.destroy());
  res.on('close',()=>input.destroy());
  if(scenario==='tampered'){
    let first=true;
    input.pipe(new Transform({transform(chunk,encoding,callback){if(first){first=false;chunk=Buffer.from(chunk);chunk[0]^=1;}callback(null,chunk);}})).pipe(res);
  }else input.pipe(res);
});
await new Promise((resolve,reject)=>{server.on('error',reject);server.listen(0,'127.0.0.1',resolve);});
base='http://127.0.0.1:'+server.address().port;
try{
  await run(cargo,['test','--offline','--locked','-p','quietdlp-desktop','--test','installer_signature_test','--','--ignored','--test-threads=1'],
    {...env,QDLP_INSTALLER_FIXTURE:fixture,QDLP_INSTALLER_SERVER:base},true);
  for(const scenario of ['good','bad-signature','tampered','cut','inflated-version'])
    if(!requests.has('/manifest/'+scenario)||!requests.has('/payload/'+scenario))throw Error('Signature scenario was not exercised');
  await verifyArtifact(root,record);
  const evidence={date:new Date().toISOString(),installer:record.installer,bytes:verified.bytes,sha256:verified.sha256,
    signedVersion:record.version,officialPlugin:'2.14.1',testKeyOnly:true,validSignature:true,
    invalidSignatureRejected:true,tamperedBytesRejected:true,truncatedDownloadRejected:true,
    signedVersionSubstitutionRejected:true,windowCreated:false,installerExecuted:false,published:false};
  await fs.writeFile(path.join(root,'spikes/evidence/installer-signature.json'),JSON.stringify(evidence,null,2));
  console.log(JSON.stringify(evidence,null,2));
}finally{for(const stream of streams)stream.destroy();server.closeAllConnections();await new Promise(resolve=>server.close(resolve));}
