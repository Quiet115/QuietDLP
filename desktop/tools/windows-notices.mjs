import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
const hash=bytes=>crypto.createHash('sha256').update(bytes).digest('hex');

// Read only license/notice entries from an authenticated archive. Nothing is extracted to disk.
export function archiveNotices(compressed,expected,packageRoot){
  if(!/^[a-f0-9]{64}$/.test(expected)||hash(compressed)!==expected)throw Error('Registry archive checksum mismatch');
  const tar=gunzipSync(compressed,{maxOutputLength:256*1024*1024}),notices=[];
  for(let offset=0;offset+512<=tar.length;){
    const header=tar.subarray(offset,offset+512);if(header.every(byte=>byte===0))break;
    const string=(start,length)=>header.toString('utf8',start,start+length).replace(/\0.*$/s,'');
    const short=string(0,100),prefix=string(345,155),name=prefix?`${prefix}/${short}`:short;
    const sizeText=string(124,12).trim();if(!/^[0-7]+$/.test(sizeText))throw Error('Invalid registry tar size');
    const size=Number.parseInt(sizeText,8),start=offset+512,end=start+size;
    if(!Number.isSafeInteger(size)||end>tar.length)throw Error('Truncated registry archive');
    const relative=name.startsWith(`${packageRoot}/`)?name.slice(packageRoot.length+1):'';
    const parts=relative.split('/');
    const filename=parts.at(-1),regular=header[156]===0||header[156]===48;
    const license=/^(?:licen[sc]e|copying|notice|copyright)(?:[._-]|$)/i.test(filename)||/third[-_ ]?party.*(?:licen|notice)/i.test(filename);
    if(regular&&relative&&!parts.some(part=>!part||part==='..'||part==='.')&&!relative.includes('\\')&&license){
      if(size>512*1024)throw Error('License text exceeds review budget');
      const bytes=tar.subarray(start,end),text=new TextDecoder('utf-8',{fatal:true}).decode(bytes);
      if(text.trim())notices.push({file:relative,sha256:hash(bytes),text});
    }
    offset=start+Math.ceil(size/512)*512;
  }
  return notices;
}

function packageIds(tree){return new Set(tree.split(/\r?\n/).map(line=>line.match(/^([^ ]+) v([^ ]+)/)).filter(Boolean).map(match=>`${match[1]}@${match[2]}`));}
export function supplementalNotices(root,sources){
  const directory=fs.realpathSync(path.join(root,'docs/licenses'));
  return sources.map(source=>{
    if(!/^[a-zA-Z0-9][a-zA-Z0-9._-]*\.(?:txt|md)$/.test(source.file))throw Error('Invalid supplemental license filename');
    const file=path.join(directory,source.file);
    if(fs.lstatSync(file).isSymbolicLink()||path.dirname(fs.realpathSync(file))!==directory)throw Error('Linked supplemental license');
    const bytes=fs.readFileSync(file);
    if(bytes.length>512*1024||hash(bytes)!==source.sha256)throw Error('Supplemental license checksum mismatch');
    return {...source,file:`docs/licenses/${source.file}`,text:new TextDecoder('utf-8',{fatal:true}).decode(bytes)};
  });
}
export function generateWindowsNotices(root,cargo){
  const run=args=>execFileSync(cargo,args,{cwd:root,windowsHide:true,encoding:'utf8',maxBuffer:32*1024*1024});
  const metadata=JSON.parse(run(['metadata','--offline','--locked','--format-version','1','--filter-platform','x86_64-pc-windows-gnu']));
  const tree=edges=>run(['tree','--offline','--locked','-p','quietdlp-desktop','--target','x86_64-pc-windows-gnu','--edges',edges,'--prefix','none','--format','{p}','--no-dedupe']);
  const normal=packageIds(tree('normal')),build=packageIds(tree('normal,build'));
  const checksums=new Map(fs.readFileSync(path.join(root,'Cargo.lock'),'utf8').split('[[package]]').slice(1).map(block=>{
    const field=name=>block.match(new RegExp(`^${name} = "([^"\\r\\n]+)"`,'m'))?.[1];
    return [`${field('name')}@${field('version')}`,field('checksum')];
  }));
  const rows=[],texts=new Map();
  const supplements=supplementalNotices(root,JSON.parse(fs.readFileSync(path.join(root,'spec/notice-sources.json'),'utf8')));
  const packages=metadata.packages.filter(pkg=>pkg.source?.startsWith('registry+')&&build.has(`${pkg.name}@${pkg.version}`)).sort((a,b)=>a.name.localeCompare(b.name,'en')||a.version.localeCompare(b.version,'en'));
  for(const pkg of packages){
    const id=`${pkg.name}@${pkg.version}`,directory=path.dirname(pkg.manifest_path),registry=path.dirname(directory);
    const archive=path.join(path.dirname(path.dirname(registry)),'cache',path.basename(registry),`${pkg.name}-${pkg.version}.crate`);
    let notices=[],verified=false;
    if(fs.existsSync(archive)){
      notices=archiveNotices(fs.readFileSync(archive),checksums.get(id),`${pkg.name}-${pkg.version}`).map(notice=>({...notice,origin:'registry_archive'}));verified=true;
    }
    for(const source of supplements.filter(source=>source.packages.includes(id))){
      notices.push({file:source.file,sha256:source.sha256,text:source.text,origin:source.origin,source:source.url,additionalSources:source.additionalSources,basis:source.basis});
    }
    for(const notice of notices)if(!texts.has(notice.sha256))texts.set(notice.sha256,notice.text);
    rows.push({name:pkg.name,version:pkg.version,license:pkg.license,graph:normal.has(id)?'normal_edges':'build_only_edges',source:`https://crates.io/crates/${pkg.name}/${pkg.version}`,archiveSha256:checksums.get(id),archiveVerified:verified,notices:notices.map(({text,...notice})=>notice),status:!verified?'archive_unavailable':notices.length?'text_found_not_legal_review':'notice_text_missing'});
  }
  const missing=rows.filter(row=>row.status!=='text_found_not_legal_review');
  let output='# Rust notices for the declared Windows graph\n\nGenerated offline from the locked x86_64-pc-windows-gnu dependency graph. Includes normal edges and build-only edges; normal edges can include proc macros or unused declared dependencies. This is not a claim that each package is linked into the executable. Archive bytes are independently compared with Cargo.lock before reading any notice. No user data or signature keys are read.\n\nLicense expressions and the presence of a text do not establish complete obligations. Missing texts, source obligations, embedded native libraries, redistributed engines and the WebView2 loader remain separate release gates. Existing AVISOS-DE-TERCEROS.md retains the complete lockfile inventory.\n\n';
  output+='Some packages omit their license text from the archive. Supplemental files come from pinned upstream revisions, or the official MPL 2.0 text named by a verified source header. Their downloaded bytes and URLs are recorded separately in spec/notice-sources.json and checked on every generation. The MIT license of the WebView2 Rust wrapper does not cover Microsoft WebView2Loader.dll.\n\n';
  output+=`Registry packages: ${rows.length}. Normal-edge graph: ${rows.filter(row=>row.graph==='normal_edges').length}. Build-only additions: ${rows.filter(row=>row.graph==='build_only_edges').length}. Archives independently verified: ${rows.filter(row=>row.archiveVerified).length}. Packages without verified notice text: ${missing.length}. Unique notice texts found: ${texts.size}.\n\n| Package | License metadata | Graph | Notice files |\n|---|---|---|---|\n`;
  for(const row of rows)output+=`| [${row.name} ${row.version}](${row.source}) | ${row.license??'UNVERIFIED'} | ${row.graph} | ${row.notices.length?row.notices.map(notice=>`[${notice.file}](#notice-${notice.sha256})`).join(', '):row.status} |\n`;
  for(const [sha256,text]of [...texts].sort(([a],[b])=>a.localeCompare(b)))output+=`\n<a id="notice-${sha256}"></a>\n\n## Notice ${sha256}\n\n${text.trimEnd()}\n`;
  fs.writeFileSync(path.join(root,'AVISOS-RUST-WINDOWS.md'),output);
  fs.writeFileSync(path.join(root,'docs/evidence/windows-license-files.json'),JSON.stringify({target:'x86_64-pc-windows-gnu',scope:'declared normal and build graph; not binary linkage',rows},null,2)+'\n');
  return {packages:rows.length,verifiedArchives:rows.filter(row=>row.archiveVerified).length,uniqueTexts:texts.size,missing:missing.map(row=>`${row.name}@${row.version}`)};
}
if(process.argv[1]&&path.resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  const cargo=process.argv[2]??process.env.QDLP_CARGO;
  if(!cargo)throw Error('Pass the installed Cargo executable or set QDLP_CARGO');
  console.log(JSON.stringify(generateWindowsNotices(path.resolve(import.meta.dirname,'..'),cargo),null,2));
}
