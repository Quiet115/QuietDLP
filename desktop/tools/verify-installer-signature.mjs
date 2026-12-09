import fs from 'node:fs/promises';
import {constants, createReadStream} from 'node:fs';
import path from 'node:path';
import {createServer} from 'node:http';
import {Transform} from 'node:stream';
import {spawn} from 'node:child_process';
import {parseArgs} from 'node:util';
import {verifyArtifact} from './artifact.mjs';
const root=path.resolve(import.meta.dirname,'..');
const {values}=parseArgs({options:{stage:{type:'string'},sha256:{type:'string'},bytes:{type:'string'}}});
const {stage,sha256,bytes}=values;
const readJson=async filename=>JSON.parse((await fs.readFile(path.join(root,filename),'utf8')).replace(/^\uFEFF/,''));
let record;
if(stage===undefined){
  if(sha256!==undefined||bytes!==undefined)throw Error('Supply stage, SHA-256 and bytes together');
  record=await readJson('dist/build.json');
}else{
  if(!/^[a-f0-9]{64}$/.test(sha256??'')||!/^\d+$/.test(bytes??''))
    throw Error('Supply stage, SHA-256 and bytes together');
  const {version}=await readJson('app/src-tauri/tauri.conf.json');
  record={version,architecture:'x64',installer:`QuietDLP_${version}_x64-setup.exe`,
    bytes:Number(bytes),sha256,unsignedTestBuild:true,published:false};
}
if(record.unsignedTestBuild!==true||record.published!==false)throw Error('Signature fixture requires an unpublished unsigned test build');
const verified=await verifyArtifact(root,record,{stage}),artifact=path.join(root,verified.relativePath);
const cli=process.env.QDLP_TAURI_CLI,cargo=process.env.QDLP_CARGO;
if(!cli||!cargo)throw Error('Set QDLP_TAURI_CLI and QDLP_CARGO');
const fixture=await fs.mkdtemp(path.join(root,'spikes/installer-signature-'));
const key=path.join(fixture,'test-only.key');
const untrustedKey=path.join(fixture,'untrusted-test-only.key');
const localInstaller=path.join(fixture,record.installer);
const signatureFile=localInstaller+'.sig';
const metadataFile=path.join(fixture,'artifact.json');
const env={};
for(const name of Object.keys(process.env))if(!name.startsWith('TAURI_SIGNING_'))env[name]=process.env[name];
env.TAURI_SIGNING_PRIVATE_KEY_PATH=key;env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD='quietdlp-test-only';
function run(exe,args,childEnv=env,visible=false){
  return new Promise((resolve,reject)=>{
    const child=spawn(exe,args,{cwd:root,env:childEnv,windowsHide:true,stdio:['ignore','pipe','pipe']});
    let timedOut=false;
    const timer=setTimeout(()=>{timedOut=true;child.kill();},180000);
    child.stdout.on('data',chunk=>{if(visible)process.stdout.write(chunk);});
    child.stderr.on('data',chunk=>{if(visible)process.stderr.write(chunk);});
    child.on('error',error=>{clearTimeout(timer);reject(error);});
    child.on('close',code=>{
      clearTimeout(timer);
      if(timedOut)reject(Error('Signature fixture timed out'));
      else if(code===0)resolve();
      else reject(Error('Installer signature fixture failed'));
    });
  });
}
try {
  await fs.copyFile(artifact,localInstaller,constants.COPYFILE_EXCL);
  const signature=await signFixture(key);
  const untrustedSignature=await signFixture(untrustedKey);
  if((await fs.readFile(key+'.pub')).equals(await fs.readFile(untrustedKey+'.pub')))
    throw Error('Signature fixture requires distinct test keys');
  await fs.writeFile(metadataFile,JSON.stringify({version:record.version,bytes:verified.bytes,sha256:verified.sha256}));
  await verifySignature(signature,untrustedSignature);
} finally {
  for (const file of [localInstaller,signatureFile,metadataFile,key,key+'.pub',untrustedKey,untrustedKey+'.pub']) {
    await fs.rm(file,{force:true});
  }
  await fs.rmdir(fixture);
}

async function signFixture(signingKey){
  const childEnv={...env,TAURI_SIGNING_PRIVATE_KEY_PATH:signingKey};
  await run(process.execPath,[cli,'signer','generate','--ci','-p','quietdlp-test-only','-w',signingKey],childEnv);
  await run(process.execPath,[cli,'signer','sign','-f',signingKey,'-p','quietdlp-test-only','--app-version',record.version,localInstaller],childEnv);
  const signature=(await fs.readFile(signatureFile,'utf8')).trim();
  await fs.unlink(signatureFile);
  return signature;
}

async function verifySignature(signature,untrustedSignature) {
  let base;
  const requests=new Set(),streams=new Set();
  const alternateSignatures=new Map([['bad-signature','invalid'],['untrusted-key',untrustedSignature]]);
  const server=createServer((req,res)=>{
    const requested=new URL(req.url,base).pathname;
    requests.add(requested);
    const scenario=requested.split('/').at(-1);
    if(requested.startsWith('/manifest/')){
      res.setHeader('Content-Type','application/json');
      res.end(JSON.stringify({version:scenario==='inflated-version'?'999.0.0':record.version,
        notes:'Local installer signature fixture',pub_date:new Date().toISOString(),
        url:base+'/payload/'+scenario,signature:alternateSignatures.get(scenario)??signature}));
      return;
    }
    if(!requested.startsWith('/payload/')){res.writeHead(404);res.end();return;}
    res.setHeader('Content-Length',String(verified.bytes+(scenario==='cut'?100:0)));
    res.setHeader('Connection','close');
    const input=createReadStream(localInstaller);streams.add(input);
    input.on('close',()=>streams.delete(input));input.on('error',()=>res.destroy());
    res.on('close',()=>input.destroy());
    if(scenario==='tampered'){
      let first=true;
      input.pipe(new Transform({transform(chunk,encoding,callback){if(first){first=false;chunk=Buffer.from(chunk);chunk[0]^=1;}callback(null,chunk);}})).pipe(res);
    }else input.pipe(res);
  });
  try{
    await new Promise((resolve,reject)=>{server.on('error',reject);server.listen(0,'127.0.0.1',resolve);});
    base='http://127.0.0.1:'+server.address().port;
    await run(cargo,['test','--offline','--locked','-p','quietdlp-desktop','--test','installer_signature_test','--','--ignored','--test-threads=1'],
      {...env,QDLP_INSTALLER_FIXTURE:fixture,QDLP_INSTALLER_SERVER:base},true);
    for(const scenario of ['good','bad-signature','untrusted-key','tampered','cut','inflated-version'])
      if(!requests.has('/manifest/'+scenario)||!requests.has('/payload/'+scenario))throw Error('Signature scenario was not exercised');
    await verifyArtifact(root,record,{stage});
    const evidence={date:new Date().toISOString(),installer:record.installer,bytes:verified.bytes,sha256:verified.sha256,
      signedVersion:record.version,officialPlugin:'2.14.1',testKeyOnly:true,validSignature:true,
      invalidSignatureRejected:true,untrustedKeyRejected:true,tamperedBytesRejected:true,truncatedDownloadRejected:true,
      signedVersionSubstitutionRejected:true,signedAnIsolatedCopy:true,windowCreated:false,installerExecuted:false,published:false,
      artifactPath:verified.relativePath};
    const filename=stage===undefined?'installer-signature.json':`installer-signature-${stage}.json`;
    await fs.writeFile(path.join(root,'spikes/evidence',filename),JSON.stringify(evidence,null,2));
    console.log(JSON.stringify(evidence,null,2));
  }finally{
    server.closeAllConnections();
    await new Promise(resolve=>server.close(resolve));
    await Promise.all([...streams].map(stream=>new Promise(resolve=>{stream.once('close',resolve);stream.destroy();})));
  }
}
