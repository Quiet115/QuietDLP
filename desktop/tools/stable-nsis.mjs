import fs from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {randomUUID,createHash} from 'node:crypto';

// Tauri 2.12.4 emits resource-directory commands from HashSets. Reorder only
// consecutive directory commands; preserve every command, file and hook.
export function normalizeNsis(text){
  if(typeof text!=='string'||Buffer.byteLength(text)>2*1024*1024||!text.includes('Unicode true')||!text.includes('; Copy resources')||!text.includes('; Delete resources')||text.includes('{{')||/^\s*RMDir[^\r\n]*\/r[ \t]+"\$INSTDIR(?:\\|")/im.test(text))throw Error('Unsupported generated NSIS script');
  const lines=text.replaceAll('\r\n','\n').split('\n');let creates=0,removes=0;
  const command=line=>{
    const match=/^\s*(CreateDirectory|RMDir \/REBOOTOK) "\$INSTDIR\\([^"\r\n]*)"\s*$/.exec(line);
    if(!match)return null;
    const name=match[2],parts=name.split('\\').filter(Boolean);
    if(parts.some(part=>part==='.'||part==='..'||/[\x00-\x1f\x7f"$:/]/.test(part)))throw Error('Unsupported resource directory');
    return {line,op:match[1],name,depth:parts.length};
  };
  for(let i=0;i<lines.length;){
    const first=command(lines[i]);if(!first){i++;continue;}
    const group=[first];let end=i+1;
    for(;end<lines.length;end++){const next=command(lines[end]);if(!next||next.op!==first.op)break;group.push(next);}
    if(first.op==='CreateDirectory')creates++;else removes++;
    group.sort((a,b)=>{
      const depth=(first.op==='CreateDirectory'?1:-1)*(a.depth-b.depth);
      return depth||(a.name<b.name?-1:a.name>b.name?1:a.line<b.line?-1:a.line>b.line?1:0);
    });
    lines.splice(i,group.length,...group.map(entry=>entry.line));i=end;
  }
  if(!creates||!removes)throw Error('Resource directory blocks not found');
  return lines.join('\n');
}
async function writeGenerated(file,text){
  try{const entry=await fs.lstat(file);if(!entry.isFile()||entry.isSymbolicLink())throw Error('Unsafe generated output');}catch(error){if(error.code!=='ENOENT')throw error;}
  const temporary=file+'.'+randomUUID()+'.new';
  await fs.writeFile(temporary,text,{encoding:'utf8',flag:'wx'});
  await fs.rename(temporary,file);
}
if(process.argv[1]===fileURLToPath(import.meta.url)){
  if(process.argv.length!==2)throw Error('No arbitrary paths accepted');
  const root=await fs.realpath(path.resolve(import.meta.dirname,'..')),directory=path.join(root,'dist');
  await fs.mkdir(directory,{recursive:true});
  const actual=await fs.realpath(directory),relative=path.relative(root,actual);
  if(relative.startsWith('..')||path.isAbsolute(relative))throw Error('Generated directory escapes project');
  const input=path.join(root,'target/release/nsis/x64/installer.nsi'),entry=await fs.lstat(input);
  if(!entry.isFile()||entry.isSymbolicLink())throw Error('Unsafe generated script');
  const real=await fs.realpath(input),inside=path.relative(root,real);
  if(inside.startsWith('..')||path.isAbsolute(inside))throw Error('Generated script escapes project');
  const raw=await fs.readFile(real),text=new TextDecoder('utf-8',{fatal:true}).decode(raw);
  const normalized=normalizeNsis(text),template=path.join(actual,'installer-stable.nsi');
  await writeGenerated(template,normalized);
  await writeGenerated(path.join(actual,'nsis-stable.json'),JSON.stringify({bundle:{windows:{nsis:{template}}}},null,2));
  console.log(JSON.stringify({template:'dist/installer-stable.nsi',scriptSha256:createHash('sha256').update(normalized).digest('hex'),method:'same rendered script with deterministic resource-directory order'}));
}
