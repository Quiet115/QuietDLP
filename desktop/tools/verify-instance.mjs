import fs from 'node:fs/promises';
import path from 'node:path';
import {spawn} from 'node:child_process';
import {prepareFixtureRuntime} from './prepare-fixture-runtime.mjs';
import {inspectExecutable} from './inspect-exe.mjs';
const root=path.resolve(import.meta.dirname,'..');
const children=[];
const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms));
function start(exe,args){const child=spawn(exe,args,{cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe']});let stdout='',stderr='';const run={child,done:null,error:null};child.stdout.on('data',chunk=>stdout=(stdout+chunk).slice(-65536));child.stderr.on('data',chunk=>stderr=(stderr+chunk).slice(-65536));const done=new Promise((resolve,reject)=>{child.on('error',error=>{run.error=error;reject(error);});child.on('exit',code=>resolve({code,stdout,stderr}));});done.catch(()=>{});run.done=done;children.push(run);return run;}
async function finish(run,timeout=20000){let timer;try{return await Promise.race([run.done,new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error('Instance fixture timed out')),timeout);})]);}finally{clearTimeout(timer);}}
async function exists(file){try{await fs.access(file);return true;}catch{return false;}}
async function waitFile(file,run){const deadline=Date.now()+20000;while(Date.now()<deadline){if(await exists(file))return;if(run.error)throw run.error;if(run.child.exitCode!==null){const result=await run.done;throw Error(result.stderr||`Fixture exited before readiness (${result.code})`);}await sleep(25);}throw Error('Native instance did not become ready');}
async function records(file){if(!await exists(file))return [];return (await fs.readFile(file,'utf8')).trim().split('\n').filter(Boolean).map(line=>JSON.parse(line));}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
const build=await finish(start(process.env.QDLP_CARGO,['build','--offline','--locked','-p','quietdlp-desktop','--example','instance-fixture','--features','desktop-fixtures']),180000);
if(build.code!==0)throw Error(build.stderr);
const helper=path.join(root,'target/debug/examples/instance-fixture.exe');
const runtime=await prepareFixtureRuntime(helper);
const pe=inspectExecutable(helper);if(pe.manifests.length!==1||!pe.manifests[0].text.includes('Microsoft.Windows.Common-Controls'))throw Error('Native fixture manifest is incomplete');
const data=path.join(root,'test-data',`instance-check-${Date.now()}-${Math.random().toString(16).slice(2,8)}`);
await fs.mkdir(data,{recursive:false});const isolated=path.join(data,'isolated');await fs.mkdir(isolated);
const referenceId='app.quietdlp.fixturecheck.r'+Date.now();
const identity=await finish(start(helper,['--identity',referenceId,isolated]));if(identity.code!==0)throw Error(`Identity fixture exited (${identity.code}): ${identity.stderr}`);const fixtureId=identity.stdout.trim();if(fixtureId===referenceId||!fixtureId.startsWith(referenceId+'.fixture.'))throw Error('Fixture identifier was not separated');
try{
  const reference=start(helper,[referenceId,data,'reference']);await waitFile(path.join(data,'reference.ready'),reference);
  const primary=start(helper,[fixtureId,data,'isolated']);await waitFile(path.join(data,'isolated.ready'),primary);
  const rawAddress='https://example.test/雪/🦀?value=one|two&name=Ñ',address=new URL(rawAddress).href;
  const protocolAddress='https://example.test/encoded?one=1&two=2';const protocol='quietdlp://download?url='+encodeURIComponent(protocolAddress);
  const addAddress='https://example.test/add/niño/🦀?one=1&two=2',addProtocol='quietdlp://add?url='+encodeURIComponent(addAddress);
  for(const [label,payload]of [['secondary-direct',rawAddress],['secondary-add',addProtocol],['secondary-protocol',protocol]]){const secondary=await finish(start(helper,[fixtureId,data,label,payload]));if(secondary.code!==0)throw Error(`Secondary exited (${secondary.code}): ${secondary.stderr}`);if(await exists(path.join(data,label+'.ready')))throw Error('A duplicate instance started');}
  const delivered=await records(path.join(data,'isolated.events'));
  if(delivered.length!==3||delivered[0].urls?.[0]!==address||delivered[1].urls?.[0]!==new URL(addAddress).href||delivered[2].urls?.[0]!==protocolAddress)throw Error('Native forwarding changed or lost the link');
  if((await records(path.join(data,'reference.events'))).length)throw Error('Test arguments reached the reference namespace');
  const referenceLink='https://reference.invalid/control';const control=await finish(start(helper,[referenceId,data,'reference-secondary',referenceLink]));if(control.code!==0)throw Error(control.stderr);
  const referenceEvents=await records(path.join(data,'reference.events'));if(referenceEvents.length!==1||referenceEvents[0].urls?.[0]!==referenceLink)throw Error('Reference control was not delivered independently');
  await fs.writeFile(path.join(data,'isolated.stop'),'stop');if((await finish(primary)).code!==0)throw Error('Primary did not release its lock');
  const reopened=start(helper,[fixtureId,data,'reopened']);await waitFile(path.join(data,'reopened.ready'),reopened);await fs.writeFile(path.join(data,'reopened.stop'),'stop');if((await finish(reopened)).code!==0)throw Error('Reopened fixture failed');
  await fs.writeFile(path.join(data,'reference.stop'),'stop');if((await finish(reference)).code!==0)throw Error('Reference did not stop');
  const evidence={date:new Date().toISOString(),verification:'real Windows single-instance IPC with MockRuntime; no WebViews',...runtime,isolatedNamespace:true,referenceReceivedOnlyItsControl:true,encodedProtocolPreserved:true,canonicalAddProtocolPreserved:true,legacyDownloadProtocolPreserved:true,literalPipePreserved:true,unicodeArgumentPreserved:true,secondaryForwardedWithoutStarting:true,lockReleasedAndReopened:true,realProductionIdentifierContacted:false,ui:'not exercised; plugin IPC event targets only'};
  await fs.writeFile(path.join(root,'spikes/evidence/instance.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}finally{
  for(const label of ['reference','isolated','reopened'])await fs.writeFile(path.join(data,label+'.stop'),'stop').catch(()=>{});
  for(const run of children){if(run.child.exitCode===null)run.child.kill();await run.done.catch(()=>{});}
}
