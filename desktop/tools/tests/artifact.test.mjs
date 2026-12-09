import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import {createHash} from 'node:crypto';
import {verifyArtifact} from '../artifact.mjs';
const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
async function fixture(){
  const parent=path.resolve(import.meta.dirname,'../../target/test-fixtures');
  await fs.mkdir(parent,{recursive:true});
  const root=await fs.mkdtemp(path.join(parent,'release-artifact-'));
  const record={version:'0.1.0',architecture:'x64',installer:'QuietDLP_0.1.0_x64-setup.exe'};
  const file=path.join(root,'target/release/bundle/nsis',record.installer);
  await fs.mkdir(path.dirname(file),{recursive:true});
  const bytes=Buffer.alloc(256);bytes.write('MZ');bytes.writeUInt32LE(64,0x3c);bytes.write('PE\0\0',64);bytes.writeUInt16LE(0x14c,68);
  await fs.writeFile(file,bytes);
  return {root,file,bytes,record:{...record,bytes:bytes.length,sha256:hash(bytes)}};
}
test('dry-run evidence is checked against the actual file instead of trusting its record',async()=>{
  const {root,file,bytes,record}=await fixture();
  const result=await verifyArtifact(root,record);
  assert.equal(result.sha256,record.sha256);
  assert.equal(result.bytes,256);
  assert.equal(result.relativePath,'target/release/bundle/nsis/QuietDLP_0.1.0_x64-setup.exe');
  bytes[200]=1;await fs.writeFile(file,bytes);
  await assert.rejects(verifyArtifact(root,record),/checksum/);
});
test('artifact verification rejects wrong lengths and unrecognizable executables',async()=>{
  const {root,file,bytes,record}=await fixture();
  await assert.rejects(verifyArtifact(root,{...record,bytes:255}),/size/);
  bytes.write('NO',0);await fs.writeFile(file,bytes);
  await assert.rejects(verifyArtifact(root,{...record,sha256:hash(bytes)}),/executable/);
});
test('records cannot select another version or a path outside the generated artifact slot',async()=>{
  const {root,record}=await fixture();
  for(const installer of ['../elsewhere.exe','QuietDLP_0.2.0_x64-setup.exe','C:\\synthetic.exe'])
    await assert.rejects(verifyArtifact(root,{...record,installer}),/record/);
  await assert.rejects(verifyArtifact(root,{...record,architecture:'arm64'}),/record/);
});
test('a signature fixture can verify one named staging slot independently of the release slot',async()=>{
  const {root,bytes,record}=await fixture();
  const stage='m8-example';
  const stagePath=path.join(root,'target',stage,'release','bundle','nsis',record.installer);
  await fs.mkdir(path.dirname(stagePath),{recursive:true});
  bytes[201]=42;
  await fs.writeFile(stagePath,bytes);
  const stagedRecord={...record,sha256:hash(bytes)};
  await assert.rejects(verifyArtifact(root,stagedRecord),/checksum/);
  const result=await verifyArtifact(root,stagedRecord,{stage});
  assert.equal(result.relativePath,`target/${stage}/release/bundle/nsis/${record.installer}`);
  assert.equal(result.sha256,stagedRecord.sha256);
  for(const invalid of ['..','../m8-example','C:\\m8-example','m8/example','-switch']){
    await assert.rejects(verifyArtifact(root,stagedRecord,{stage:invalid}),/staging slot/);
  }
});
