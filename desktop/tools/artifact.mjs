import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';

// Build evidence is not a signature. Check the actual generated file again
// before proposing a release or signing a fixture. Fixtures can name a staging slot.
export async function verifyArtifact(root,record,{stage}={}){
  if(stage!==undefined&&(typeof stage!=='string'||!/^[A-Za-z0-9][A-Za-z0-9_-]{0,79}$/.test(stage)))
    throw Error('Invalid installer staging slot');
  if(!/^\d+\.\d+\.\d+$/.test(record?.version)
    ||record.architecture!=='x64'
    ||record.installer!==`QuietDLP_${record.version}_x64-setup.exe`
    ||!/^[a-f0-9]{64}$/.test(record.sha256)
    ||!Number.isSafeInteger(record.bytes)||record.bytes<88||record.bytes>1024*1024*1024)
    throw Error('Invalid artifact record');
  const base=await fs.realpath(root),prefix=stage===undefined?'target':`target/${stage}`;
  const relativePath=`${prefix}/release/bundle/nsis/${record.installer}`;
  const named=path.join(base,relativePath),entry=await fs.lstat(named);
  if(!entry.isFile()||entry.isSymbolicLink())throw Error('Artifact must be a regular executable');
  const real=await fs.realpath(named),relative=path.relative(base,real);
  if(relative.startsWith('..')||path.isAbsolute(relative))throw Error('Artifact escapes the project');
  if(stage!==undefined&&relative!==path.normalize(relativePath))throw Error('Artifact resolves outside its staging slot');
  const file=await fs.open(real,'r');
  try{
    const before=await file.stat();
    if(!before.isFile()||before.size!==record.bytes)throw Error('Artifact size differs from its record');
    const header=Buffer.alloc(4096),{bytesRead}=await file.read(header,0,header.length,0);
    const pe=header.readUInt32LE(0x3c);
    if(header.toString('ascii',0,2)!=='MZ'||pe<64||pe+24>bytesRead
      ||header.toString('ascii',pe,pe+4)!=='PE\0\0'
      ||![0x14c,0x8664].includes(header.readUInt16LE(pe+4)))
      throw Error('Artifact is not a supported Windows executable');
    const digest=createHash('sha256');let bytes=0;
    for await(const chunk of file.createReadStream({start:0,autoClose:false,highWaterMark:65536})){
      bytes+=chunk.length;
      if(bytes>record.bytes)throw Error('Artifact size changed while reading');
      digest.update(chunk);
    }
    const sha256=digest.digest('hex'),after=await file.stat(),current=await fs.lstat(named);
    if(bytes!==record.bytes||after.size!==before.size||after.mtimeMs!==before.mtimeMs
      ||!current.isFile()||current.isSymbolicLink()||current.ino!==before.ino
      ||current.dev!==before.dev||current.size!==before.size||current.mtimeMs!==before.mtimeMs)
      throw Error('Artifact changed while reading');
    if(sha256!==record.sha256)throw Error('Artifact checksum differs from its record');
    return {relativePath,sha256,bytes,peMachine:header.readUInt16LE(pe+4)};
  }finally{await file.close();}
}
