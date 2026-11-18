import fs from 'node:fs/promises';
import path from 'node:path';
import http from 'node:http';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..'),engines=path.join(root,'app/src-tauri/resources/engines');
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
function run(exe,args){return new Promise((resolve,reject)=>{
  const child=spawn(exe,args,{cwd:root,windowsHide:true,stdio:['ignore','pipe','pipe']});let stdout='',stderr='';
  const timer=setTimeout(()=>{child.kill();reject(Error('Proxy fixture timed out'));},180000);
  child.stdout.on('data',chunk=>{stdout+=chunk;if(stdout.length>8*1024*1024){child.kill();reject(Error('Fixture output budget exceeded'));}});
  child.stderr.on('data',chunk=>{stderr=(stderr+chunk).slice(-32768);});
  child.on('error',error=>{clearTimeout(timer);reject(error);});
  child.on('exit',code=>{clearTimeout(timer);code===0?resolve(stdout):reject(Error(stderr));});
});}
if(!process.env.QDLP_CARGO)throw Error('Set QDLP_CARGO');
const spec=JSON.parse(await fs.readFile(path.join(root,'spec/engines.json'),'utf8'));
for(const name of Object.keys(spec))if(hash(await fs.readFile(path.join(engines,name)))!==spec[name].sha256)throw Error('Fixture engine hash mismatch');
await run(process.env.QDLP_CARGO,['build','--offline','--locked','-p','qdlp-engine','--example','audio-queued']);
await fs.mkdir(path.join(root,'test-data'),{recursive:true});
const data=await fs.mkdtemp(path.join(root,'test-data/proxy-real-')),source=path.join(data,'original.mp4');
await run(path.join(engines,'ffmpeg.exe'),['-hide_banner','-nostdin','-loglevel','error','-f','lavfi','-i','testsrc=duration=2:size=320x180:rate=15','-c:v','libx264','-pix_fmt','yuv420p',source]);
const clip=await fs.readFile(source),sourceHash=hash(clip),token=crypto.randomBytes(24).toString('hex');
let proxyRequests=0,acceptedSourceRequests=0,rejectedDirectRequests=0,forbiddenProxyTargets=0;
const sourceServer=http.createServer((request,response)=>{
  if(request.url!=='/original.mp4'||request.headers['x-quietdlp-fixture-proxy']!==token){rejectedDirectRequests++;response.writeHead(403);response.end();return;}
  acceptedSourceRequests++;response.writeHead(200,{'Content-Type':'video/mp4','Content-Length':clip.length});response.end(request.method==='HEAD'?undefined:clip);
});
const listen=server=>new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve);});
await listen(sourceServer);
const sourceUrl=`http://127.0.0.1:${sourceServer.address().port}/original.mp4`;
const proxyServer=http.createServer((request,response)=>{
  // This fixture cannot forward to an arbitrary local port or external host.
  if(request.url!==sourceUrl||!['GET','HEAD'].includes(request.method)){forbiddenProxyTargets++;response.writeHead(403);response.end();return;}
  proxyRequests++;
  const upstream=http.request(sourceUrl,{method:request.method,headers:{'x-quietdlp-fixture-proxy':token}},result=>{
    response.writeHead(result.statusCode,result.headers);result.pipe(response);
  });
  upstream.on('error',()=>{response.writeHead(502);response.end();});
  response.on('close',()=>upstream.destroy());upstream.end();
});
proxyServer.on('connect',(_request,socket)=>{forbiddenProxyTargets++;socket.end('HTTP/1.1 403 Forbidden\r\n\r\n');});
try{
  await listen(proxyServer);
  const proxyUrl=`http://127.0.0.1:${proxyServer.address().port}/`;
  const result=JSON.parse(await run(path.join(root,'target/debug/examples/audio-queued.exe'),[engines,data,sourceUrl,'proxy',proxyUrl]));
  const row=result.rows[0];
  if(result.rows.length!==1||row.state!=='done'||row.processing.proxy!==proxyUrl||!result.historyReopened||!result.probe?.media)throw Error('Missing configured inspection, download or history');
  if(proxyRequests<3||acceptedSourceRequests!==proxyRequests||rejectedDirectRequests!==0||forbiddenProxyTargets!==0)throw Error('Proxy path not established');
  const fixture=path.toNamespacedPath(await fs.realpath(data)),output=await fs.realpath(row.output.path),relative=path.relative(fixture,path.toNamespacedPath(output));
  if(!relative||relative==='..'||relative.startsWith('..'+path.sep)||path.isAbsolute(relative))throw Error('Output outside fixture');
  if(hash(await fs.readFile(output))!==sourceHash||row.output.sha256!==sourceHash||hash(await fs.readFile(source))!==sourceHash)throw Error('Proxy changed bytes');
  await fs.writeFile(path.join(data,'result.json'),JSON.stringify(result,null,2));
  const evidence={date:new Date().toISOString(),transport:'HTTP proxy and source both loopback; source accepts only fixture-proxy forwarded requests',bytes:clip.length,proxyRequests,acceptedSourceRequests,rejectedDirectRequests,forbiddenProxyTargets,metadataThroughProxy:true,downloadThroughProxy:true,sourceSha256:sourceHash,outputBytesIdentical:true,sourceUnchanged:true,strongIdentityVerified:true,historyReopened:true,storedProxyVerified:true,externalPluginsDisabled:true,ui:'not exercised',scope:'one HTTP proxy; HTTPS proxy/TLS/CONNECT, authentication and other transports not tested',retainedWork:'not deleted; durable ownership contract pending'};
  await fs.writeFile(path.join(root,'spikes/evidence/proxy-real.json'),JSON.stringify(evidence,null,2));console.log(JSON.stringify(evidence,null,2));
}finally{
  for(const server of [proxyServer,sourceServer]){server.closeAllConnections();if(server.listening)await new Promise(resolve=>server.close(resolve));}
}
