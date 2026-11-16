import {languages,defaults,palettes,REGISTRY,searchSettings,effectivePalette,quality,visibleRows,rowWindow} from './model.js';
const invoke=window.__TAURI__?.core.invoke;
let settings={...defaults},items=[],page='queue',settingsPage='downloads',query='',height='0',kind='video',format='m4a',link='';
const root=document.querySelector('#app'),status=document.querySelector('#status');
const t=key=>(languages[settings.language]??languages.en)[key]??languages.en[key]??key;
function el(tag,attributes={},children=[]){const node=document.createElement(tag);for(const [key,value]of Object.entries(attributes)){if(key==='text')node.textContent=value;else if(key.startsWith('on'))node.addEventListener(key.slice(2),value);else if(key==='checked')node.checked=value;else node.setAttribute(key,value);}for(const child of children)node.append(child);return node;}
const button=(text,onClick,attributes={})=>el('button',{type:'button',text,onclick:onClick,...attributes});
async function action(command,args={}){try{if(!invoke)throw Error('unimplemented');const result=await invoke(command,args);status.textContent='';return result;}catch(error){const raw=String(error);status.textContent=t(raw in languages.en?raw:'unknownError');return undefined;}}
function theme(){const palette=palettes[effectivePalette(settings,matchMedia('(prefers-color-scheme:dark)').matches)];for(const key of ['bg','surface','accent','text'])document.documentElement.style.setProperty('--'+key,palette[key]);document.documentElement.style.colorScheme=palette.dark?'dark':'light';document.documentElement.lang=settings.language;}
function label(key,control){const id='control-'+key;control.id=id;return el('label',{},[el('span',{text:t(key),class:'muted'}),control]);}
function select(values,current,onChange){const node=el('select',{onchange:event=>onChange(event.target.value)});for(const [value,text]of values){const option=el('option',{value,text});option.selected=value===String(current);node.append(option);}return node;}
async function persist(key,value){const result=await action('save_settings',{values:{[key]:value}});if(result!==undefined){settings[key]=value;render();status.textContent=t('settingsSaved');}}
function render(){theme();root.replaceChildren();
  const header=el('header',{},[el('div',{class:'brand'},[el('h1',{text:t('app')})]),el('div',{class:'actions'},[button(t(settings.advanced?'advanced':'simple'),()=>persist('advanced',!settings.advanced)),button(t('settings'),()=>{page='settings';render();},{'aria-current':page==='settings'?'page':'false'})])]);
  const url=el('input',{type:'url',value:link,placeholder:t('linkHint'),oninput:event=>link=event.target.value,onkeydown:event=>{if(event.key==='Enter')download();}});
  const bar=el('section',{class:'inputbar'},[label('link',url),label('quality',select([['0',t('best')],['2160','2160p'],['1440','1440p'],['1080','1080p'],['720','720p'],['480','480p']],height,value=>height=value)),label('video',select([['video',t('video')],['audio',t('audio')]],kind,value=>{kind=value;render();})),button(t('download'),download,{class:'primary'})]);
  if(kind==='audio')bar.append(label('audioFormat',select(['m4a','mp3','opus','flac','alac','wav','best'].map(v=>[v,v.toUpperCase()]),format,value=>format=value)));
  const main=el('main',{id:'content',tabindex:'-1'}),nav=el('nav',{},['queue','history','following'].map(key=>button(t(key),()=>{page=key;render();},{'aria-current':page===key?'page':'false'})));
  root.append(header,bar,el('div',{class:'workspace'},[nav,main]));
  if(page==='settings'){renderSettings(main);return;}
  if(page==='following'){main.append(empty('followingEmpty','followingHelp'));return;}
  renderDownloads(main);
}
function renderDownloads(main){
  const scrollTop=main.scrollTop;main.replaceChildren();const rows=visibleRows(items,page);
  if(!rows.length){main.append(empty(page==='queue'?'emptyQueue':'emptyHistory',page==='queue'?'emptyQueueHelp':'emptyHistoryHelp'));return;}
  const spacer=el('div',{class:'spacer'}),slice=el('div',{class:'slice'});spacer.append(slice);main.append(spacer);
  function draw(){const view=rowWindow(rows.length,main.scrollTop,88,main.clientHeight);spacer.style.height=view.total+'px';slice.style.top=view.top+'px';slice.replaceChildren(...rows.slice(view.start,view.end).map(row));}main.onscroll=draw;main.scrollTop=scrollTop;draw();
}
function empty(title,help){return el('section',{class:'empty'},[el('h2',{text:t(title)}),el('p',{text:t(help)})]);}
function row(item){const text=el('div',{},[el('div',{class:'title',text:item.title,title:item.title}),el('p',{text:t(item.state)+(item.progress?' · '+Math.round(item.progress)+'%':'')})]);if(item.state==='downloading')text.append(el('progress',{value:item.progress,max:100,'aria-label':t('downloading')}));if(item.message)text.append(el('p',{text:t(item.message in languages.en?item.message:'download_failed')}));const actions=el('div',{class:'actions'});for(const key of (item.state==='downloading'||item.state==='queued'?['pause','cancel']:['paused','failed','canceled'].includes(item.state)?['resume']:[]))actions.append(button(t(key),()=>action(key,{id:item.id})));return el('article',{class:'row'},[text,actions]);}
async function download(){if(!link)return;const result=await action('enqueue',{url:link,quality:quality(kind,height,format)});if(result!==undefined){link='';page='queue';render();}}
function renderSettings(main){const results=el('div');const search=el('input',{class:'search',type:'search',placeholder:t('searchSettings'),'aria-label':t('searchSettings'),value:query,oninput:event=>{query=event.target.value;renderSettingsResults(results);}});const tabs=['downloads','network','sites','sessions','backup','appearance','language','updates','features','feedback','about'];main.append(search,el('div',{class:'tabs',role:'tablist'},tabs.map(key=>button(t(key),()=>{settingsPage=key;query='';render();},{role:'tab','aria-selected':String(settingsPage===key)}))),results);renderSettingsResults(results);}
function renderSettingsResults(target){target.replaceChildren();if(query){const found=searchSettings(query);if(!found.length)target.append(el('p',{text:t('noResults')}));for(const item of found)target.append(button(t(item.title)+' · '+t(item.page),()=>{settingsPage=item.page;query='';render();const control=document.querySelector('#setting-'+item.id);control?.scrollIntoView({block:'center'});control?.classList.add('highlight');setTimeout(()=>control?.classList.remove('highlight'),1800);}));return;}
  for(const item of REGISTRY.filter(item=>item.page===settingsPage)){let control;if(item.kind==='boolean')control=el('input',{type:'checkbox',checked:settings[item.id],onchange:e=>persist(item.id,e.target.checked)});else if(item.kind==='number')control=el('input',{type:'number',min:item.min,max:item.max,value:settings[item.id],onchange:e=>persist(item.id,Number(e.target.value))});else{const values=item.kind==='language'?[['en','English'],['es','Español']]:Object.entries(palettes).filter(([,p])=>item.kind==='darkPalette'?p.dark:item.kind==='lightPalette'?!p.dark:true).map(([id])=>[id,id[0].toUpperCase()+id.slice(1)]);control=select(values,settings[item.id],value=>persist(item.id,value));}control.id='setting-'+item.id;target.append(el('div',{class:'setting'},[el('label',{for:control.id,text:t(item.title)}),control]));}
  if(settingsPage==='features')for(const key of ['featureDownload','featureProfiles','featurePrivacy'])target.append(el('p',{text:t(key)}));
  else if(settingsPage==='about')target.append(el('h2',{text:t('app')+' 0.1.0'}),el('p',{text:t('offline')}),el('p',{text:t('sourceUnavailable')}));
  else if(settingsPage==='feedback')target.append(el('p',{text:t('feedbackPrivacy')}));
  else if(!REGISTRY.some(item=>item.page===settingsPage))target.append(el('p',{text:t('unimplemented')}));
}
matchMedia('(prefers-color-scheme:dark)').addEventListener('change',theme);
document.addEventListener('dragover',event=>event.preventDefault());document.addEventListener('drop',event=>{event.preventDefault();link=event.dataTransfer.getData('text/uri-list')||event.dataTransfer.getData('text/plain');render();});
render();
if(invoke){const initial=await action('snapshot');if(initial){settings={...defaults,...initial.settings};items=initial.items;render();}await window.__TAURI__.event.listen('queue-changed',event=>{items=event.payload;if(['queue','history'].includes(page)&&!document.activeElement?.closest('article'))renderDownloads(document.querySelector('main'));});}
