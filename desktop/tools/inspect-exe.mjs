import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
export function inspectExecutable(path){
 const b=readFileSync(path);if(b.toString('ascii',0,2)!=='MZ')throw Error('Not a PE executable');
 const pe=b.readUInt32LE(0x3c);if(b.toString('ascii',pe,pe+4)!=='PE\0\0')throw Error('Invalid PE signature');
 const count=b.readUInt16LE(pe+6),optional=pe+24,size=b.readUInt16LE(pe+20),magic=b.readUInt16LE(optional);
 if(![0x10b,0x20b].includes(magic))throw Error('Unknown PE format');
 const dd=optional+(magic===0x20b?112:96),rva=b.readUInt32LE(dd+16),sections=[];
 for(let i=0;i<count;i++){const o=optional+size+i*40;sections.push({rva:b.readUInt32LE(o+12),size:Math.max(b.readUInt32LE(o+8),b.readUInt32LE(o+16)),offset:b.readUInt32LE(o+20)});}
 const offset=address=>{const s=sections.find(s=>address>=s.rva&&address<s.rva+s.size);if(!s)throw Error('Invalid resource RVA');return s.offset+address-s.rva;};
 const root=offset(rva),resources=[];
 function directory(relative,keys,depth){if(depth>4)throw Error('Invalid resource nesting');const o=root+relative,n=b.readUInt16LE(o+12)+b.readUInt16LE(o+14);if(n>10000)throw Error('Too many resources');for(let i=0;i<n;i++){const e=o+16+i*8,id=b.readUInt32LE(e),ref=b.readUInt32LE(e+4);const key=id&0x80000000?'named':id;const next=[...keys,key];if(ref&0x80000000)directory(ref&0x7fffffff,next,depth+1);else{const d=root+ref,address=b.readUInt32LE(d),length=b.readUInt32LE(d+4);if(next[0]===24){const start=offset(address);resources.push({id:next[1],language:next[2],text:b.toString('utf8',start,start+length).replace(/\0+$/,'')});}}}}
 directory(0,[],0);
 return {machine:b.readUInt16LE(pe+4),timestamp:b.readUInt32LE(pe+8),subsystem:b.readUInt16LE(optional+68),manifests:resources};
}
if(process.argv[1]===fileURLToPath(import.meta.url)){const data=inspectExecutable(process.argv[2]);console.log(JSON.stringify(data,null,2));if(data.machine!==0x8664||data.timestamp!==0||data.subsystem!==2||data.manifests.length!==1||!['asInvoker','longPathAware','Microsoft.Windows.Common-Controls'].every(s=>data.manifests[0].text.includes(s)))process.exitCode=1;}
