import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
const root=path.resolve(import.meta.dirname,'..');
const source=path.resolve(root,'../app/src/test/java/com/quietdlp/app');
const map=JSON.parse(fs.readFileSync(path.join(root,'spec/android-case-map.json'),'utf8'));
if(map.format!==1||!Array.isArray(map.files))throw Error('Invalid case map');
const testNames=text=>[...text.matchAll(/@(?:org\.junit\.)?Test\s*(?:\([^)]*\)\s*)?(?:\w+\s+)*fun\s+(`[^`]+`|\w+)\s*\(/g)].map(match=>match[1].replace(/^`|`$/g,''));
const files=fs.readdirSync(source,{recursive:true}).filter(file=>file.endsWith('.kt')).map(file=>file.replaceAll('\\','/')).sort();
if(JSON.stringify(map.files.map(row=>row.source).sort())!==JSON.stringify(files))throw Error('Source-file inventory changed');
const counts={pending:0,ported:0,adapted:0,not_applicable:0,gap:0};
for(const file of map.files){
  const bytes=fs.readFileSync(path.join(source,file.source));
  if(crypto.createHash('sha256').update(bytes).digest('hex')!==file.sourceSha256)throw Error('Android source changed: '+file.source);
  const names=testNames(bytes.toString('utf8'));
  if(JSON.stringify(file.cases.map(row=>row.name))!==JSON.stringify(names))throw Error('Case inventory changed: '+file.source);
  for(const row of file.cases){
    if(!Object.hasOwn(counts,row.status))throw Error('Unknown review status');
    counts[row.status]++;
    if(row.status!=='pending'&&!row.note)throw Error('Reviewed case needs its decision');
    if(['ported','adapted'].includes(row.status)&&!row.checks?.length)throw Error('Reviewed case lacks a test reference');
    for(const check of row.checks??[]){
      if(!/^(core|app)\/[a-zA-Z0-9_./-]+\.(rs|mjs)$/.test(check.file)||check.file.split('/').includes('..'))throw Error('Invalid local test reference');
      const text=fs.readFileSync(path.join(root,check.file),'utf8');
      const rust=check.file.endsWith('.rs')&&new RegExp('\\bfn\\s+'+check.test+'\\s*\\(').test(text);
      const node=check.file.endsWith('.mjs')&&(text.includes("test('"+check.test+"'")||text.includes('test('+JSON.stringify(check.test)));
      if(!rust&&!node)throw Error('Missing named test: '+check.file+' / '+check.test);
    }
  }
}
const total=Object.values(counts).reduce((sum,n)=>sum+n,0);
console.log(JSON.stringify({files:files.length,cases:total,statuses:counts,complete:counts.pending===0&&counts.gap===0,meaning:'Inventory/hash/reference check only; does not execute tests or establish semantic parity.'},null,2));
if(process.argv.includes('--require-complete')&&(counts.pending||counts.gap))process.exitCode=1;
