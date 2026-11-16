import {mkdir,writeFile,readFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {createHash} from 'node:crypto';
import {spawn} from 'node:child_process';
import {resolve,join} from 'node:path';
const root=resolve('spikes/update-fixture');await mkdir(root,{recursive:true});
const cli=process.env.QDLP_TAURI_CLI;if(!cli)throw Error('Set QDLP_TAURI_CLI to the installed Tauri CLI entry point');
const cargo=process.env.QDLP_CARGO;if(!cargo)throw Error('Set QDLP_CARGO to the installed Cargo executable');
const key=join(root,'test-only.key'),payload=Buffer.from('QuietDLP synthetic updater payload. Never executable.\n');
const childEnv={...Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith('TAURI_SIGNING_'))),TAURI_SIGNING_PRIVATE_KEY_PATH:key,TAURI_SIGNING_PRIVATE_KEY_PASSWORD:'quietdlp-test-only'};
async function run(exe,args,env,visible=false){return new Promise((ok,fail)=>{let detail='';const p=spawn(exe,args,{env,windowsHide:true});p.stdout.on('data',b=>{if(visible)process.stdout.write(b);});p.stderr.on('data',b=>{if(visible)process.stderr.write(b);else detail='fixture preparation failed';});p.on('error',fail);p.on('exit',c=>c===0?ok():fail(Error(visible?'Updater verification failed':detail||'Fixture preparation failed')));});}
try{await readFile(key);}catch{await run(process.execPath,[cli,'signer','generate','--ci','-p','quietdlp-test-only','-w',key],childEnv);}
const file=join(root,'payload.bin');await writeFile(file,payload);await writeFile(join(root,'payload.sha256'),createHash('sha256').update(payload).digest('hex'));
await run(process.execPath,[cli,'signer','sign','-f',key,'-p','quietdlp-test-only','--app-version','9.9.9',file],childEnv);
const signature=(await readFile(file+'.sig','utf8')).trim();
let base;const server=createServer((req,res)=>{const path=new URL(req.url,base).pathname;if(path.startsWith('/manifest/')){const mode=path.split('/').at(-1);res.setHeader('Content-Type','application/json');res.end(JSON.stringify({version:mode==='inflated-version'?'10.0.0':'9.9.9',notes:'Synthetic fixture',pub_date:'2026-11-16T00:00:00Z',url:base+'/payload/'+mode,signature:mode==='bad-signature'?'invalid':signature}));}else{res.setHeader('Content-Length',String(payload.length+(path.endsWith('/cut')?100:0)));res.end(payload);}});
await new Promise((ok,fail)=>{server.on('error',fail);server.listen(0,'127.0.0.1',ok);});base='http://127.0.0.1:'+server.address().port;
try{await run(cargo,['test','--offline','--locked','-p','quietdlp-desktop','--test','updater_test','--','--ignored','--test-threads=1'],{...childEnv,QDLP_UPDATE_FIXTURE:root,QDLP_UPDATE_SERVER:base},true);await mkdir('spikes/evidence',{recursive:true});await writeFile('spikes/evidence/updater.json',JSON.stringify({date:new Date().toISOString(),officialPlugin:'2.14.1',testKeyOnly:true,windowCreated:false,installed:false,validSignature:true,invalidSignatureRejected:true,wrongHashRejected:true,truncatedDownloadRejected:true,signedVersionSubstitutionRejected:true},null,2));}finally{server.closeAllConnections();await new Promise(ok=>server.close(ok));}
