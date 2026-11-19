import test from 'node:test';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import {gzipSync} from 'node:zlib';
import fs from 'node:fs';
import path from 'node:path';
import {archiveNotices,supplementalNotices} from '../windows-notices.mjs';
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');
function archive(entries){
  const blocks=[];
  for(const [name,text,type='0']of entries){
    const content=Buffer.from(text),header=Buffer.alloc(512);
    header.write(name,0,100);header.write(content.length.toString(8).padStart(11,'0')+'\0',124,12);header.write(type,156,1);
    blocks.push(header,content,Buffer.alloc((512-content.length%512)%512));
  }
  return gzipSync(Buffer.concat([...blocks,Buffer.alloc(1024)]));
}
test('only authenticated regular notices within the selected package are collected',()=>{
  const data=archive([['sample-1/LICENSE','Synthetic license'],['sample-1/src/code.rs','private code'],['other-1/LICENSE','foreign notice'],['sample-1/../LICENSE','escape'],['sample-1/linked/LICENSE','symlink','2']]);
  assert.deepEqual(archiveNotices(data,hash(data),'sample-1'),[{file:'LICENSE',sha256:hash(Buffer.from('Synthetic license')),text:'Synthetic license'}]);
  assert.throws(()=>archiveNotices(data,'0'.repeat(64),'sample-1'),/checksum mismatch/);
});
test('truncated authenticated archives are rejected rather than producing a partial notice',()=>{
  const header=Buffer.alloc(512);header.write('sample-1/LICENSE');header.write('00000001000\0',124,12);header.write('0',156,1);
  const data=gzipSync(header);
  assert.throws(()=>archiveNotices(data,hash(data),'sample-1'),/Truncated registry archive/);
});
test('supplemental notices cannot escape their directory or silently change the reviewed text',()=>{
  const base=path.resolve(import.meta.dirname,'../../target/test-fixtures');fs.mkdirSync(base,{recursive:true});
  const root=fs.mkdtempSync(path.join(base,'license-notice-'));fs.mkdirSync(path.join(root,'docs/licenses'),{recursive:true});
  const file=path.join(root,'docs/licenses/example.txt'),text='Synthetic reviewed license';fs.writeFileSync(file,text,{flag:'wx'});
  const source={file:'example.txt',sha256:hash(Buffer.from(text)),packages:['example@1'],origin:'pinned_repository',url:'https://example.test/LICENSE'};
  assert.equal(supplementalNotices(root,[source])[0].text,text);
  assert.throws(()=>supplementalNotices(root,[{...source,file:'../../outside.txt'}]),/Invalid supplemental/);
  fs.writeFileSync(file,'Changed text');assert.throws(()=>supplementalNotices(root,[source]),/checksum mismatch/);
});

test('the installer includes the reviewed notice for the pinned WebView2 loader',()=>{
  const native=path.resolve(import.meta.dirname,'../../app/src-tauri');
  const source='../../docs/licenses/webview2-sdk-1.0.3800.47.txt';
  const config=JSON.parse(fs.readFileSync(path.join(native,'tauri.conf.json'),'utf8'));
  assert.equal(config.bundle.resources[source],'licenses/WebView2-Loader-SDK-1.0.3800.47.txt');
  assert.equal(hash(fs.readFileSync(path.resolve(native,source))),
    '324083bf015092054be9d5851dafa1b79cbfab3331ff983476d502839515d8bb');
});
