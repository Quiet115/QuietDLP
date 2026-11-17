import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

export function writeNewMatrix(file,rows){
  if(!rows.length)throw Error('Cannot create an empty feature matrix');
  const columns=Object.keys(rows[0]);
  const quote=v=>'"'+String(v).replaceAll('"','""')+'"';
  const content=[columns.join(','),...rows.map(row=>columns.map(k=>quote(row[k])).join(','))].join('\n')+'\n';
  fs.mkdirSync(path.dirname(file),{recursive:true});
  // Exclusive creation also protects a reviewed file that appears after generation starts.
  fs.writeFileSync(file,content,{encoding:'utf8',flag:'wx'});
}

export function createInventory(root){
const source=fs.readFileSync(path.join(root,'../app/src/main/java/com/quietdlp/app/ui/FeaturesTab.kt'),'utf8');
const en=fs.readFileSync(path.join(root,'../app/src/main/res/values/strings.xml'),'utf8');
const es=fs.readFileSync(path.join(root,'../app/src/main/res/values-es/strings.xml'),'utf8');
const ids=[...source.matchAll(/R\.string\.(feature_\w+_title) to R\.string\.(feature_\w+_body)/g)];
const get=(xml,id)=>xml.match(new RegExp('<string name="'+id+'"[^>]*>([\\s\\S]*?)</string>'))?.[1]??id;
const rows=ids.map(([_,id,body],i)=>({id:`A${String(i+1).padStart(2,'0')}`,name:get(en,id),description:get(en,body),spanish:get(es,id),priority:'must',source:'Android 0.5.2 Features',destination:id.includes('ringtones')||id.includes('permissions')?'not_applicable':id.includes('share')?'adapted':'adapted',mode:/advanced|sessions|keys|cover|subtitles|trim|convert|makevideo/.test(id)?'Advanced':'Simple',status:'not_implemented',evidence:''}));
for(const [name,mode]of [['Tray and single instance','Simple'],['Desktop URL protocol','Simple'],['Per-user installer','Simple'],['Metered-network policy','Advanced'],['Transfer speed and proxy','Advanced'],['Taskbar progress and sleep prevention','Simple']])rows.push({id:`W${rows.length+1}`,name,description:name,spanish:'',priority:'must',source:'Windows DESIGN',destination:'new',mode,status:'not_implemented',evidence:''});
writeNewMatrix(path.join(root,'replica/features.csv'),rows);
return rows;
}

if(process.argv[1]&&path.resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  try{
    const rows=createInventory(path.resolve(import.meta.dirname,'..'));
    console.log(`Feature matrix created: ${rows.length} rows, ${rows.filter(r=>r.destination!=='not_applicable').length} applicable.`);
  }catch(error){
    if(error.code!=='EEXIST')throw error;
    console.error('Feature matrix already exists. Review and update its status and evidence directly; automatic replacement is disabled.');
    process.exitCode=1;
  }
}
