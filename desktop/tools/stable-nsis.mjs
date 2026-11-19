import fs from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {randomUUID,createHash} from 'node:crypto';

const KEEP_DATA_UI='; QuietDLP: keep application data during uninstall.';
const KEEP_DATA_BODY='  ; QuietDLP: application data is preserved.';
function checkPreservedData(text){
  if(/^\s*RmDir(?:[ \t]+\/[^\s"]+)*[ \t]+\/r(?:[ \t]|$)/im.test(text)
      || /^\s*(?:Delete|RmDir)(?:[ \t]+\/[^\s"]+)*[ \t]+["']?\$(?:LOCAL)?APPDATA\b/im.test(text)
      || /\bDeleteAppDataCheckbox\b|Function un\.Confirm(?:Show|Leave)\b/.test(text)){
    throw Error('Uninstaller still contains data removal or its checkbox');
  }
}
// Review exact sections when upgrading the pinned bundler; never silently accept drift.
export function preserveUninstallData(input){
  if(typeof input!=='string'||input.length>2*1024*1024)throw Error('Unsupported generated NSIS script');
  let text=input.replaceAll('\r\n','\n');
  if(text.includes(KEEP_DATA_UI)){
    if(text.split(KEEP_DATA_UI).length!==2||text.split(KEEP_DATA_BODY).length!==2)throw Error('Unknown preserved-data template');
    checkPreservedData(text);return text;
  }
  const section=(start,end,expected)=>{
    const first=text.indexOf(start),last=text.indexOf(end,first+start.length);
    if(first<0||last<0||text.indexOf(start,first+start.length)>=0)throw Error('Pinned data-removal section absent or duplicated');
    const block=text.slice(first,last);
    if(createHash('sha256').update(block).digest('hex')!==expected)throw Error('Pinned data-removal section changed');
    return block;
  };
  const ui=section('Var DeleteAppDataCheckbox\n','!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassive\n!insertmacro MUI_UNPAGE_CONFIRM','a08ab8a025a5a134d1553596418de3a77c8d7ca476f939925280f3bce3ec7b74');
  const body=section('  ; Delete app data if the checkbox is selected','  !ifmacrodef NSIS_HOOK_POSTUNINSTALL','6e53dd29990496d8a7f4c3301243d9650f668f0c4c5cd35d5fca6d59273ea5db');
  text=text.replace(ui,`Var DeleteAppDataCheckboxState\n${KEEP_DATA_UI}\n`).replace(body,`${KEEP_DATA_BODY}\n\n`);
  checkPreservedData(text);return text;
}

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
  const normalized=normalizeNsis(preserveUninstallData(text)),template=path.join(actual,'installer-stable.nsi');
  await writeGenerated(template,normalized);
  await writeGenerated(path.join(actual,'nsis-stable.json'),JSON.stringify({bundle:{windows:{nsis:{template}}}},null,2));
  console.log(JSON.stringify({template:'dist/installer-stable.nsi',scriptSha256:createHash('sha256').update(normalized).digest('hex'),method:'pinned data-removal sections omitted, all other operations preserved with deterministic resource-directory order'}));
}
