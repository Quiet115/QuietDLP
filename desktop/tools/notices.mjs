import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
const root=path.resolve(import.meta.dirname,'..');
const cargo=process.env.CARGO_HOME??path.join(os.homedir(),'.cargo');
const registry=path.join(cargo,'registry/src');
const roots=fs.readdirSync(registry).filter(name=>name.startsWith('index.crates.io-')).map(name=>path.join(registry,name));
const blocks=fs.readFileSync(path.join(root,'Cargo.lock'),'utf8').split('[[package]]').slice(1);
const rows=[];
for(const block of blocks){
  const field=key=>block.match(new RegExp('^'+key+' = "([^"\\r\\n]+)"','m'))?.[1];
  const name=field('name'),version=field('version'),sha256=field('checksum');
  if(!field('source')?.startsWith('registry+'))continue;
  if(!name||!version||!sha256)throw Error('Incomplete lockfile entry');
  const directory=roots.map(base=>path.join(base,`${name}-${version}`)).find(base=>fs.existsSync(path.join(base,'Cargo.toml')));
  const manifest=directory?fs.readFileSync(path.join(directory,'Cargo.toml'),'utf8'):'';
  const section=manifest.split(/^\[package\]\s*$/m)[1]?.split(/^\[/m)[0]??'';
  const license=section.match(/^license = "([^"\r\n]+)"/m)?.[1]??'UNVERIFIED: published manifest not available';
  rows.push({name,version,license,sha256,source:`https://crates.io/crates/${name}/${version}`,manifestFetched:Boolean(directory)});
}
rows.sort((a,b)=>a.name.localeCompare(b.name,'en')||a.version.localeCompare(b.version,'en'));
const missing=rows.filter(row=>row.license.startsWith('UNVERIFIED')).length;
let text='# Third-party Rust dependency notices\n\nGenerated from Cargo.lock and locally fetched published Cargo manifests. Archive checksums below are those pinned in the lockfile; this inventory does not claim an independent archive check for every package. License expressions are metadata, not a complete redistribution review. Unverified licenses remain release blockers.\n\n| Package | Version | Declared license | Archive SHA-256 |\n|---|---|---|---|\n';
for(const row of rows)text+=`| ${row.name} | ${row.version} | ${row.license} | ${row.sha256} |\n`;
text+=`\nManifest license metadata not yet verified: ${missing} of ${rows.length} registry packages. The final Windows distribution graph and full applicable license texts still require review.\n`;
const unicode=roots.map(base=>path.join(base,'unicode-normalization-0.1.26/LICENSE-UNICODE')).find(file=>fs.existsSync(file));
if(rows.some(row=>row.name==='unicode-normalization')){
  if(!unicode)throw Error('Unicode data license is missing');
  text+='\n## Unicode normalization data — Unicode-3.0\n\nFrom the verified [unicode-normalization 0.1.26 published archive](https://crates.io/crates/unicode-normalization/0.1.26). The archive also provides MIT and Apache-2.0 licenses for its code.\n\n```text\n'+fs.readFileSync(unicode,'utf8').trim()+'\n```\n';
}
fs.writeFileSync(path.join(root,'AVISOS-DE-TERCEROS.md'),text);
fs.writeFileSync(path.join(root,'docs/evidence/crate-licenses.json'),JSON.stringify(rows,null,2)+'\n');
console.log(JSON.stringify({registryPackages:rows.length,unverifiedManifests:missing,unicodeNoticeIncluded:Boolean(unicode)&&rows.some(row=>row.name==='unicode-normalization')}));
