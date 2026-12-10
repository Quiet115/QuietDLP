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
  const notice='../../docs/licenses/webview2-sdk-1.0.3800.47-NOTICE.txt';
  assert.equal(config.bundle.resources[notice],'licenses/WebView2-Loader-SDK-1.0.3800.47-NOTICE.txt');
  assert.equal(hash(fs.readFileSync(path.resolve(native,notice))),
    '106423785c5b7eba0a8e61d1837f2132e9c828e20ad530f565d981c1df60dd90');
});

test('the installer includes the reviewed notices for the pinned media engines',()=>{
  const native=path.resolve(import.meta.dirname,'../../app/src-tauri');
  const config=JSON.parse(fs.readFileSync(path.join(native,'tauri.conf.json'),'utf8'));
  const notices={
    'ffmpeg-9.0.2-essentials-LICENSE.txt':'8ceb4b9ee5adedde47b31e975c1d90c73ad27b6b165a1dcd80c7c545eb65b903',
    'ffmpeg-9.0.2-GnuTLS-3.8.13-LGPL-2.1.txt':'20e50fe7aae3e56378ebf0417d9de904f55a0e61e4df315333e632a4d3555d95',
    'ffmpeg-9.0.2-Opus-503d81b1-COPYING.txt':'01e1167d54a096d123cf6dfbbeb19587278845c6481d2d66d545669846079551',
    'ffmpeg-9.0.2-bzip2-1.0.8-LICENSE.txt':'c6dbbf828498be844a89eaa3b84adbab3199e342eb5cb2ed2f0d4ba7ec0f38a3',
    'ffmpeg-9.0.2-codec-notices.txt':'805d26ce3afc2f21a4fa31cfe5f56ff9b4355b2915cd89c636e92fc10c78d6a1',
    'ffmpeg-9.0.2-x264-0480cb05-COPYING.txt':'32b1062f7da84967e7019d01ab805935caa7ab7321a7ced0e30ebe75e5df1670',
    'ffmpeg-9.0.2-x265-116b875-COPYING.txt':'d8afb1bcc7a2cfc603683b168d6987ef0a48e59e0da3693bf55c5d33b67e2b49',
    'ffmpeg-9.0.2-lame-3.100-LGPL.txt':'bfe4a52dc4645385f356a8e83cc54216a293e3b6f1cb4f79f5fc0277abf937fd',
    'ffmpeg-9.0.2-libass-b2fe9d8-COPYING.txt':'f7e30699d02798351e7f839e3d3bfeb29ce65e44efa7735c225464c4fd7dfe9c',
    'ffmpeg-9.0.2-libsrt-cae8f62-LICENSE.txt':'fab3dd6bdab226f1c08630b1dd917e11fcb4ec5e1e020e2c16f83a0a13863e85',
    'gallery-dl-1.32.20-LICENSE.txt':'8177f97513213526df2cf6184d8ff986c675afb514d4e68a404010521b880643',
    'gallery-dl-1.32.20-MarkupSafe-3.0.4.txt':'4631ec0db5fd90a547e336817264c6798214338146f8ac94b4a57f96ee8c9ec4',
    'gallery-dl-1.32.20-websockets-16.1.1.txt':'0f44514998aca209d3482d10204a8adf2aa4296ff157a36a5c0922f2280632d3',
    'gallery-dl-1.32.20-Brotli-1.2.1.txt':'60ae0f13e76cc2eaaa108677eefa4ce16b647f6bbe8cf0a1ac9429d82eca7248',
    'gallery-dl-1.32.20-certifi-2026.10.23.txt':'e93716da6b9c0d5a4a1df60fe695b370f0695603d21f6f83f053e42cfc10caf7',
    'gallery-dl-1.32.20-charset-normalizer-3.5.2.txt':'18577485d3704f1a479ded8e573c0976cfed315fd2fd17983fa988da4c2f70d1',
    'gallery-dl-1.32.20-pycryptodomex-3.24.1.txt':'60b8958a9ef9b7ec512087b725555372175ed2b02b969f8725b8534fde48acdd',
    'gallery-dl-1.32.20-PyYAML-6.0.3.txt':'8d3928f9dc4490fd635707cb88eb26bd764102a7282954307d3e5167a577e8a4',
    'gallery-dl-1.32.20-python-notices.txt':'082fc6d705d6717d5c87d418c85d480d8de538e3426b8bfbac3a05c42d88f159',
    'python-3.14.8-embed-amd64-LICENSE.txt':'935cf13e19f8c31b497d20b05d73623431a226b230c3599bc30fa3348979bc68',
    'openssl-3.5.9-LICENSE.txt':'7d5450cb2d142651b8afa315b5f238efc805dad827d91ba367d8516bc9d49e7a',
    'quickjs-ng-0.18.0-MIT.txt':'96f73f9d2a16c21a36b418f06073be26e7d6d5e7c1bc99756b21a4f2c74ef171',
    'quickjs-ng-0.18.0-mimalloc-3.5.3-MIT.txt':'82ade5d7d9b029044b5fbbc326207fc47c2d44ee4dd71e8a559c36d728217de9',
    'yt-dlp-2026.10.26-Unlicense.txt':'7e12e5df4bae12cb21581ba157ced20e1986a0508dd10d0e8a4ab9a4cf94e85c',
    'yt-dlp-2026.10.26-THIRD-PARTY-LICENSES.txt':'472aefe951c7db35e1657c1d13fd337140511ed6f2b329205105ad441c5a02b7',
    'yt-dlp-2026.10.26-pyinstaller-6.22.0-COPYING.txt':'0272fb1ecee668bf0cc359ef4cd5d5ca1551b686be0abc27a660f68a3cb85ae5',
  };
  for(const [name,expected] of Object.entries(notices)){
    const source=`../../docs/licenses/${name}`;
    assert.equal(config.bundle.resources[source],`licenses/${name}`,name);
    assert.equal(hash(fs.readFileSync(path.resolve(native,source))),expected,name);
  }
});
