import fs from 'node:fs/promises';
import path from 'node:path';
import os from 'node:os';
import crypto from 'node:crypto';
import {spawn} from 'node:child_process';
const root=path.resolve(import.meta.dirname,'..');
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
export async function prepareFixtureRuntime(executable){
  const directory=path.dirname(await fs.realpath(executable)),target=await fs.realpath(path.join(root,'target'));
  const relative=path.relative(target,directory),projectRelative=path.relative(await fs.realpath(root),target);if(relative.startsWith('..')||path.isAbsolute(relative)||projectRelative.startsWith('..')||path.isAbsolute(projectRelative))throw Error('Fixture runtime must stay inside the project build directory');
  const blocks=(await fs.readFile(path.join(root,'Cargo.lock'),'utf8')).split('[[package]]');
  const block=blocks.find(block=>/^name = "webview2-com-sys"$/m.test(block));
  const version=block?.match(/^version = "([0-9.]+)"$/m)?.[1],expected=block?.match(/^checksum = "([a-f0-9]{64})"$/m)?.[1];
  if(!version||!expected)throw Error('Locked loader package is missing');
  const cache=path.join(process.env.CARGO_HOME??path.join(os.homedir(),'.cargo'),'registry/cache');
  let archive;
  for(const name of await fs.readdir(cache)){
    if(!name.startsWith('index.crates.io-'))continue;
    const candidate=path.join(cache,name,`webview2-com-sys-${version}.crate`);
    try{if(hash(await fs.readFile(candidate))===expected){archive=candidate;break;}}catch(error){if(error.code!=='ENOENT')throw error;}
  }
  if(!archive)throw Error('The cached loader archive does not match its locked checksum');
  const bytes=await new Promise((resolve,reject)=>{
    const command=path.join(process.env.SystemRoot??'C:\\Windows','System32','tar.exe');
    const child=spawn(command,['-xOf',archive,`webview2-com-sys-${version}/x64/WebView2Loader.dll`],{windowsHide:true,stdio:['ignore','pipe','pipe']});
    const timer=setTimeout(()=>{child.kill();reject(Error('Reading the fixture loader timed out'));},30000);child.stderr.resume();
    const chunks=[];let count=0;child.stdout.on('data',chunk=>{count+=chunk.length;if(count>4*1024*1024){child.kill();reject(Error('Loader exceeds the fixture budget'));}else chunks.push(chunk);});
    child.on('error',error=>{clearTimeout(timer);reject(error);});child.on('exit',code=>{clearTimeout(timer);code===0?resolve(Buffer.concat(chunks)):reject(Error('Cannot read the verified loader from its package'));});
  });
  const pe=bytes.length>64?bytes.readUInt32LE(0x3c):0;
  if(bytes.toString('ascii',0,2)!=='MZ'||pe+6>bytes.length||bytes.toString('ascii',pe,pe+4)!=='PE\0\0'||bytes.readUInt16LE(pe+4)!==0x8664)throw Error('Fixture loader is not a valid x64 PE');
  const checksum=hash(bytes),destination=path.join(directory,'WebView2Loader.dll');
  try{const file=await fs.open(destination,'wx');try{await file.writeFile(bytes);await file.sync();}finally{await file.close();}}
  catch(error){if(error.code!=='EEXIST')throw error;if((await fs.lstat(destination)).isSymbolicLink()||hash(await fs.readFile(destination))!==checksum)throw Error('An unexpected fixture loader already exists; it was preserved');}
  return {loaderSha256:checksum,loaderBytes:bytes.length};
}
