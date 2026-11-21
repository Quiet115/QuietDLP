import {createSiteRules} from './site-rules.js';
import {createGroups,requestGroupControl} from './groups.js';
import {createFeedback} from './feedback.js';
import {createAppUpdate,createUpdateNotice} from './app-update.js';
import {createPaletteEditor} from './palette-editor.js';
import {languages,defaults,paletteCatalog,settingsRegistry,sponsorCategories,searchSettings,effectivePalette,quality,settingsGroups,settingsTabDestination,visibleRows,queueGroupRows,rowWindow,availableVideoHeights,currentInspection,applyQueueSnapshot,applyQueueChange,downloadAnnouncement,incomingView,afterSubmittedLink,rowActions,groupActions,describeSettingsProfile,FEATURES} from './model.js';
import {createDuplicatePrompt,enqueueWithDuplicateConfirmation} from './duplicate.js';
import {createConfirmationPrompt,requestWithLocalAddressConsent} from './confirmation.js';
import {createConversion,createSlideshow} from './conversion.js';
import {startupFailure} from './model.js';
import {copyVerifiedOutputPath,createJobDetails} from './job-details.js';
import {createShutdown} from './shutdown.js';
import {createSessions} from './sessions.js';
import {createFollowing} from './following.js';
import {rowStateText,createFollowSummary} from './model.js';
import {engineUpdateMessage} from './model.js';
import {audioOptionsView} from './model.js';
import {audioOptionsForMode,simpleAudioId,videoHeightForChoices} from './model.js';
import {trimRequest} from './model.js';
import {videoProcessingRequest,subtitleTracksView} from './model.js';
import {initialQuality,processingPreferences,processingRequest,createFilenamePreview} from './model.js';
import {qualityForLink,appliedRememberedQuality,downloadModesView,videoHeightForMode,filterHistory,historyChangeAffectsView} from './model.js';
const invoke=window.__TAURI__?.core.invoke;
let settings={...defaults},items=[],page='queue',settingsPage='downloads',query='',height='0',kind='video',audioId='m4a:0',audioMenu=[],link='';
let engineUpdate=null,engineUpdateEvents=0;
let isolated=false;
let profileBusy=null;
let probeBusy=false,inspection=null,modeMenu=[],siteRules=[],sessionInfo={cookie_count:0,domains:[]};
let galleryBusy=false,galleryPreview=null;
let trimEnabled=false,trimStart='0:00',trimEnd='';
let coverEnabled=false,musicTags=false;
let subtitleMode='off',subtitleCodes=[],embedChapters=false;
let availablePalettes=paletteCatalog();
let editablePalettes=[];
let filenameEnabled=false,filenamePattern='{title}',filenamePresets=[],filenamePreview=null;
let downloadsView=null,queueSequence=-1,refreshingQueue=false;
let historyQuery='',historySearchView=null,showHiddenHistory=false;
let followPagesWithNew=null;
const downloadOptionsOpen={queue:true};
let startupError=null;
let incomingPending=[],incomingError=null,incomingSequence=-1,readingIncoming=false,incomingAgain=false,incomingAcknowledgements=0,submitting=false;
const rowModels=new WeakMap();
const root=document.querySelector('#app'),status=document.querySelector('#status');
const updateNoticeHost=document.querySelector('#update-notice');
const updateAnnouncement=document.querySelector('#update-announcement');
const announcements=document.createElement('div');announcements.className='sr-only';announcements.setAttribute('role','status');announcements.setAttribute('aria-live','polite');announcements.setAttribute('aria-atomic','true');document.body.append(announcements);
const t=key=>(languages[settings.language]??languages.en)[key]??languages.en[key]??key;
const updateNotice=createUpdateNotice({el,t,host:updateNoticeHost,
  announce:text=>updateAnnouncement.textContent=text,
  hasFocus:()=>updateNoticeHost.contains(document.activeElement),
  restoreFocus:()=>{
    if(document.activeElement?.id==='settings-tab-updates')return;
    const target=document.querySelector('#simulate-app-update')??document.querySelector('nav [aria-current="page"]')??document.querySelector('#settings-button');
    target?.focus({preventScroll:true});
    target?.scrollIntoView({block:'nearest',inline:'nearest'});
  },
});
const appUpdate=createAppUpdate({el,t,check:automatic=>invoke('check_app_update',{automatic}),
  allowStartupCheck:()=>!isolated&&settings.app_update_check===true&&!shutdown.active(),
  onStartupUpdate:()=>updateNotice.show(()=>{
    if(shutdown.active())return;
    page='settings';
    settingsPage='updates';
    query='';
    render();
    document.getElementById('settings-tab-updates')?.focus();
  },'appUpdateNoticeDetails'),
  allowSimulation:()=>isolated,
  onSimulate:()=>{
    if(shutdown.active())return false;
    if(!updateNotice.show(()=>status.textContent=t('appUpdateSimulationComplete')))return false;
    document.getElementById('install-from-app-update-notice')?.focus({preventScroll:true});
    return true;
  },
  requestRender:()=>{if(page==='settings'&&settingsPage==='updates'&&!query&&!shutdown.active())render();},
  announce:text=>{if(page==='settings'&&settingsPage==='updates'&&!query&&!shutdown.active())announcements.textContent=text;},
});
function updateFollowNavigation(){
  const nav=document.querySelector('#nav-following');if(!nav)return;
  const caption=followPagesWithNew===null?t('followNavUnavailable'):followPagesWithNew>0?t('followNavCount').replace('{count}',followPagesWithNew):t('following');
  const description=followPagesWithNew===null?t('followCountUnavailable'):followPagesWithNew>0?t('followNewPagesCount').replace('{count}',followPagesWithNew):t('following');
  nav.textContent=caption;nav.setAttribute('aria-label',description);nav.title=description;
}
const followSummary=createFollowSummary(async()=>{try{return {value:await invoke('followed_pages')};}catch{return {error:'follow_action_failed'};}},count=>{followPagesWithNew=count;updateFollowNavigation();},()=>{followPagesWithNew=null;updateFollowNavigation();});
const feedback=createFeedback({el,button:(...args)=>button(...args),label,t,getLanguage:()=>settings.language,
  announce:text=>status.textContent=text,
  prepare:async kind=>{try{if(!invoke)return {error:'unimplemented'};return {value:await invoke('prepare_feedback',{kind})};}catch(error){const key=String(error);return {error:Object.hasOwn(languages.en,key)?key:'unknownError'};}},
  copy:async text=>{if(!navigator.clipboard?.writeText)throw Error('Clipboard unavailable');await navigator.clipboard.writeText(text);},
  open:(kind,url)=>invoke('open_feedback',{kind,reviewedUrl:url}),
  requestRender:()=>{if(page==='settings'&&settingsPage==='feedback')render();},
});
const localAddressPrompt=createConfirmationPrompt({el,button:(...args)=>button(...args),t,
  append:dialog=>document.body.append(dialog),returnFocus:()=>{},
},'local-address',({command,request})=>({
  title:'localAddressTitle',
  subject:request.url ? new URL(request.url.trim()).host : undefined,
  help:command==='follow_page'?'localAddressFollowHelp':request.urls?'localAddressGroupHelp':'localAddressHelp',
  confirm:'localAddressContinue',
}));
function invokeWithLocalAddressConsent(command,args){
  return requestWithLocalAddressConsent(command,args,invoke,async(command,request)=>{
    const trigger=document.activeElement;
    const allowed=await localAddressPrompt.ask({command,request});
    if(trigger?.isConnected&&!trigger.disabled)trigger.focus({preventScroll:true});
    return allowed;
  });
}
const groups=createGroups({el,button:(...args)=>button(...args),label,select,t,getModes:()=>modeMenu,
  inspectPlaylist:async url=>{try{if(!invoke)return {error:'unimplemented'};return {value:await invokeWithLocalAddressConsent('probe_link',{url,playlist:true})};}catch(error){const key=String(error);return {error:Object.hasOwn(languages.en,key)?key:'unknownError'};}},
  request:async args=>{try{if(!invoke)return {error:'unimplemented'};return {value:await invokeWithLocalAddressConsent('enqueue_group',args)};}catch(error){const key=String(error);return {error:Object.hasOwn(languages.en,key)?key:'unknownError'};}},
  requestRender:()=>{if(page==='groups')render();},onQueued:result=>{if(page==='groups'){page='queue';render();document.querySelector('main')?.focus({preventScroll:true});}status.textContent=t(result.warning??'groupQueued').replace('{count}',result.ids.length);},
});
const conversion=createConversion({el,button:(...args)=>button(...args),label,select,t,action,requestRender:()=>render(),onOpen:()=>{page='convert';render();},onQueued:()=>{page='queue';render();document.querySelector('main')?.focus({preventScroll:true});}});
const slideshowView=createSlideshow({el,button:(...args)=>button(...args),label,select,t,action,
  requestRender:()=>{if(page==='convert'&&!shutdown.active())render();},
  onOpen:()=>{page='convert';render();},
  onQueued:()=>{page='queue';render();document.querySelector('main')?.focus({preventScroll:true});},
  focus:id=>{
    const control=document.getElementById(id);
    control?.focus({preventScroll:true});
    control?.scrollIntoView({block:'nearest',inline:'nearest'});
  },
});
const rulesEditor=createSiteRules({el,button:(...args)=>button(...args),label,select,t,
  request:async(command,args)=>{try{if(!invoke)return {error:'unimplemented'};return {value:await invoke(command,args)};}catch(error){const key=String(error);return {error:Object.hasOwn(languages.en,key)?key:'unknownError'};}},
  getModes:()=>modeMenu,getRules:()=>siteRules,onRules:rules=>siteRules=rules,requestRender:()=>render(),
  canRestoreFocus:()=>document.activeElement===document.body,restoreFocus:()=>document.querySelector('#control-siteRuleHost')?.focus({preventScroll:true}),
});
const duplicatePrompt=createDuplicatePrompt({el,button:(...args)=>button(...args),t,append:dialog=>document.body.append(dialog),returnFocus:()=>document.querySelector('#control-link')?.focus({preventScroll:true}),reportError:()=>{status.textContent=t('unknownError');}});
const paletteRemoval=createConfirmationPrompt({el,button:(...args)=>button(...args),t,append:dialog=>document.body.append(dialog),returnFocus:()=>{}},
  'palette-removal',name=>({title:'paletteRemoveTitle',subject:name,help:'paletteRemoveHelp',confirm:'paletteRemove'}));
const paletteEditor=createPaletteEditor({el,button:(...args)=>button(...args),label,t,
  definitions:()=>editablePalettes,
  request:change=>invoke('edit_palette',{change}),
  confirmRemoval:async name=>{
    const trigger=document.activeElement;
    const confirmed=await paletteRemoval.ask(name);
    if(trigger?.isConnected)trigger.focus({preventScroll:true});
    return confirmed;
  },
  apply:result=>{
    for(const key of ['palette','palette_dark','palette_light','custom_palettes'])settings[key]=result.settings[key];
    applyPaletteCatalog(result);
    theme();
  },
  renderView:()=>{if(page==='settings'&&settingsPage==='appearance'&&!query&&!shutdown.active())render();},
  focus:id=>{
    const target=document.getElementById(id);
    target?.focus({preventScroll:true});
    target?.scrollIntoView({block:id==='control-paletteEditorName'?'center':'nearest',inline:'nearest'});
  },
});
const sessionEditor=createSessions({el,button:(...args)=>button(...args),t,
  request:async(command,args)=>{try{if(!invoke)return {error:'unimplemented'};return {value:await invoke(command,args)};}catch(error){return {error:String(error)};}},
  getInfo:()=>sessionInfo,onImported:info=>sessionInfo=info,
  requestRender:()=>{if(page==='settings'&&settingsPage==='sessions'&&!query&&!shutdown.active())render();},
});
const followingView=createFollowing({el,button:(...args)=>button(...args),label,select,t,getModes:()=>modeMenu,getLanguage:()=>settings.language,
  announce:text=>status.textContent=text,
  request:async(command,args)=>{try{if(!invoke)return {error:'unimplemented'};return {value:await invokeWithLocalAddressConsent(command,args)};}catch(error){return {error:String(error)};}},
  requestRender:()=>{if(page==='following'&&!shutdown.active()){const top=document.querySelector('main')?.scrollTop??0;render();const main=document.querySelector('main');if(main)main.scrollTop=top;}},
});
const groupCancelPrompt=createConfirmationPrompt({el,button:(...args)=>button(...args),t,
  append:dialog=>document.body.append(dialog),
  returnFocus:()=>document.querySelector('dialog.job-details button')?.focus({preventScroll:true}),
},'cancel-group',subject=>({title:'groupCancelTitle',help:'groupCancelHelp',confirm:'cancel_group',subject}));
const jobDetails=createJobDetails({el,button:(...args)=>button(...args),t,getItem:id=>items.find(item=>item.id===id),
  getGroupActions:id=>groupActions(items,id),
  runAction:async (key,item)=>{
    if(key.endsWith('_group')){
      const result=await requestGroupControl(item.group,key.slice(0,-6),
        title=>groupCancelPrompt.ask(title),args=>action('control_download_group',args));
      if(!result)return result;
      if(result.failed)return {summary:t('groupControlFailures').replace('{requested}',result.requested).replace('{failed}',result.failed)};
      return {summary:result.requested?t('groupControlSent').replace('{count}',result.requested):t('groupControlNoEligible')};
    }
    if(key==='copyOutputPath')return copyPublishedPath(item.id);
    if(key==='reselectLocalFile'){jobDetails.close();return conversion.choose(item);}
    if(key==='reselectSlideshow'){jobDetails.close();return slideshowView.choose(item);}
    if(key==='hide_history_entry'||key==='show_history_entry'){
      const snapshot=await action('set_history_hidden',{id:item.id,hidden:key==='hide_history_entry'});
      if(snapshot){receiveSnapshot(snapshot);status.textContent=t(key==='hide_history_entry'?'historyEntryHidden':'historyEntryRestored');}
      return snapshot;
    }
    return action(key,{id:item.id});
  },
  append:dialog=>document.body.append(dialog),getStatus:()=>status.textContent,
  returnFocus:id=>(document.getElementById('row-'+id+'-details')??document.querySelector('main'))?.focus({preventScroll:true}),
});
const settingsProfilePrompt=createConfirmationPrompt({el,button:(...args)=>button(...args),t,
  append:dialog=>document.body.append(dialog),returnFocus:()=>{},
},'settings-profile',preview=>describeSettingsProfile(preview,t));
async function copyPublishedPath(id){
  try{
    if(!invoke||typeof ClipboardItem!=='function'||typeof navigator.clipboard?.write!=='function')throw 'clipboardUnavailable';
    return await copyVerifiedOutputPath(()=>invoke('verified_output_path',{id}),path=>{
      const text=path.then(value=>new Blob([value],{type:'text/plain'}));
      return navigator.clipboard.write([new ClipboardItem({'text/plain':text})]);
    });
  }catch(error){
    status.textContent=t(String(error)==='history_output_unavailable'?'history_output_unavailable':'clipboardUnavailable');
    return undefined;
  }
}
async function exportSettingsProfile(controlId){
  if(profileBusy)return;
  profileBusy='export';
  render();
  try{
    const saved=await action('export_settings_profile');
    if(saved===true)status.textContent=t('profileExportSaved');
  }finally{
    finishProfileAction(controlId);
  }
}
function profileVisible(){return page==='settings'&&settingsPage==='backup'&&!query&&!shutdown.active();}
function finishProfileAction(controlId){
  profileBusy=null;
  if(profileVisible()){
    render();
    if(document.activeElement===document.body)document.getElementById(controlId)?.focus({preventScroll:true});
  }
}
async function importSettingsProfile(controlId){
  if(profileBusy)return;
  profileBusy='import';
  render();
  let preview;
  try{
    preview=await action('pick_settings_profile');
    if(!preview||!profileVisible()||!await settingsProfilePrompt.ask(preview)||!profileVisible())return;
    const applied=await action('confirm_settings_profile',{token:preview.token});
    if(applied){
      settings={...defaults,...applied.settings};
      applyPaletteCatalog(applied);
      siteRules=applied.siteRules;
      applyQualityDefaults();
      render();
      status.textContent=t('profileApplied');
    }
  }finally{
    if(preview)await action('clear_settings_profile',{token:preview.token},true);
    finishProfileAction(controlId);
  }
}
function renderSettingsProfile(target,item){
  const controlId='setting-'+item.id;
  target.append(
    el('h2',{class:'section-title',text:t(item.title)}),
    el('p',{id:'profile-export-help',text:t('profileExportHelp')}),
    el('div',{class:'actions profile-actions'},[
      button(t(profileBusy==='export'?'profileExportSaving':'profileExportSettings'),()=>exportSettingsProfile(controlId),{
        id:controlId,disabled:!!profileBusy,'aria-describedby':'profile-export-help',
      }),
      button(t(profileBusy==='import'?'profileImportOpening':'profileImportSettings'),()=>importSettingsProfile('setting-profile_import'),{
        id:'setting-profile_import',disabled:!!profileBusy,'aria-describedby':'profile-export-help',
      }),
    ]),
  );
}
const shutdown=createShutdown({el,button:(...args)=>button(...args),t,
  request:async()=>{if(!invoke)throw Error('unimplemented');await invoke('retry_shutdown');},
  requestRender:()=>{jobDetails.close();duplicatePrompt.cancel();localAddressPrompt.cancel();settingsProfilePrompt.cancel();render();},
});
function el(tag,attributes={},children=[]){const node=document.createElement(tag);for(const [key,value]of Object.entries(attributes)){if(key==='text')node.textContent=value;else if(key.startsWith('on'))node.addEventListener(key.slice(2),value);else if(key==='checked'||key==='disabled')node[key]=Boolean(value);else node.setAttribute(key,value);}for(const child of children)node.append(child);return node;}
const button=(text,onClick,attributes={})=>el('button',{type:'button',text,onclick:onClick,...attributes});
async function action(command,args={},keepStatus=false){try{if(!invoke)throw Error('unimplemented');const result=await invokeWithLocalAddressConsent(command,args);if(!keepStatus)status.textContent='';return result;}catch(error){const raw=String(error);status.textContent=t(raw in languages.en?raw:'unknownError');return undefined;}}
function theme(){const palette=availablePalettes[effectivePalette(settings,matchMedia('(prefers-color-scheme:dark)').matches,availablePalettes)];for(const key of ['bg','surface','accent','text','onAccent'])document.documentElement.style.setProperty(key==='onAccent'?'--on-accent':'--'+key,palette[key]);document.documentElement.style.colorScheme=palette.dark?'dark':'light';document.documentElement.lang=settings.language;}
function applyPaletteCatalog(payload){
  editablePalettes=payload.editablePalettes??[];
  availablePalettes=paletteCatalog(payload.customPalettes??[]);
}
function label(key,control){const id='control-'+key;control.id=id;return el('label',{},[el('span',{text:t(key),class:'muted'}),control]);}
function select(values,current,onChange){const node=el('select',{onchange:event=>onChange(event.target.value)});for(const [value,text]of values){const option=el('option',{value,text});option.selected=value===String(current);node.append(option);}return node;}
async function persist(key,value){const result=await action('save_settings',{values:{[key]:value}});if(result!==undefined){settings[key]=value;render();status.textContent=t('settingsSaved');}}
function render(){
  const active=document.activeElement,id=active?.id;
  const start=active?.selectionStart,end=active?.selectionEnd;
  const scrollRegion='.view-controls,main';
  const scrollTop=active?.closest(scrollRegion)?.scrollTop;
  renderApp();
  updateNotice.refresh();
  const next=id&&document.getElementById(id);
  if(!next)return;
  next.focus({preventScroll:true});
  if(typeof start==='number'&&typeof next.setSelectionRange==='function'){
    try{next.setSelectionRange(start,end);}catch{}
  }
  const region=next.closest(scrollRegion);
  if(region&&scrollTop!==undefined){
    region.scrollTop=scrollTop;
    next.scrollIntoView({block:'nearest',inline:'nearest'});
  }
}
function heightControl(){
  const inspected=currentInspection(inspection,link),heights=inspected?availableVideoHeights(inspected):[...new Set([2160,1440,1080,720,480,...(settings.advanced&&Number(height)>0?[Number(height)]:[])])].sort((a,b)=>b-a);
  height=videoHeightForChoices(height,settings.advanced,heights);
  const values=settings.advanced?[['0',t('best')],...heights.map(h=>[String(h),h+'p'])]:[['0',t('levelHigh')],['720',t('levelMedium')],['480',t('levelLow')]];
  const control=select(values,height,value=>height=value);control.id='control-quality';return control;
}
function applyQualityDefaults(){
  subtitleMode='off';subtitleCodes=[];embedChapters=false;
  const next=qualityForLink(settings,audioMenu,modeMenu,siteRules,link);
  if(!settings.advanced){next.height=videoHeightForMode(next.height,false);next.audioId=simpleAudioId(audioMenu.flatMap(group=>group.options).find(option=>option.id===next.audioId));}
  const processing=processingPreferences(settings,next.kind);
  const changed=next.kind!==kind||next.height!==height||next.audioId!==audioId||processing.cover!==coverEnabled||processing.music!==musicTags;
  ({kind,height,audioId}=next);coverEnabled=processing.cover;musicTags=processing.music;return changed;
}
function chosenAudio(){return audioMenu.flatMap(group=>group.options).find(option=>option.id===audioId);}
function historySearchControls(main){
  const input=el('input',{type:'search',value:historyQuery,maxlength:200,placeholder:t('historySearchHint'),oninput:event=>{historyQuery=event.target.value;main.scrollTop=0;renderDownloads(main);}});
  const count=el('p',{role:'status','aria-live':'polite','aria-atomic':'true'});
  const clear=button(t('clearHistorySearch'),()=>{historyQuery='';input.value='';main.scrollTop=0;renderDownloads(main);input.focus({preventScroll:true});},{id:'clear-history-search',disabled:!historyQuery});
  const hidden=label('showHiddenHistory',el('input',{type:'checkbox',checked:showHiddenHistory,onchange:event=>{showHiddenHistory=event.target.checked;main.scrollTop=0;renderDownloads(main);}}));hidden.className='history-hidden-toggle';
  historySearchView={count,clear};
  return el('section',{class:'history-search','aria-label':t('historySearch')},[label('historySearch',input),hidden,count,clear]);
}
function filenameControls(){
  const controls=el('section',{class:'filename-controls','aria-label':t('filenamePattern')},[
    label('filenameEnabled',el('input',{type:'checkbox',checked:filenameEnabled,onchange:event=>{filenameEnabled=event.target.checked;render();}})),
  ]);
  if(!filenameEnabled)return controls;
  const preview=el('p',{id:'filename-preview','aria-live':'polite'});
  filenamePreview=createFilenamePreview(value=>invoke('prepare_filename',{value}),result=>{
    const examples={title:t('filenameExampleTitle'),channel:t('filenameExampleChannel'),date:'2026-11-03',id:'aBc123xYz',resolution:'1080p'};
    const name=result.pattern?.replace(/\{(title|channel|date|id|resolution)\}/g,(_,key)=>examples[key]);
    preview.textContent=result.error?t(result.error):t('filenamePreview').replace('{name}',name);
  });
  const presets=select([['',t('filenameCustom')],...filenamePresets.map(([id,pattern])=>[pattern,t('filename_'+id)])],filenamePresets.some(([,pattern])=>pattern===filenamePattern)?filenamePattern:'',value=>{if(value){filenamePattern=value;render();}});
  const input=el('input',{type:'text',value:filenamePattern,maxlength:80,'aria-describedby':'filename-help filename-preview',oninput:event=>{filenamePattern=event.target.value;presets.value=filenamePresets.some(([,pattern])=>pattern===filenamePattern)?filenamePattern:'';void filenamePreview.request(filenamePattern);}});
  controls.append(label('filenamePreset',presets),label('filenamePattern',input),el('p',{id:'filename-help',text:t('filenameHelp')}),preview);
  void filenamePreview.request(filenamePattern);
  return controls;
}
function renderFilenameSetting(target,item){
  const id='setting-'+item.id;
  let saving=false;
  const preview=el('p',{id:id+'-preview','aria-live':'polite'});
  const error=el('p',{id:id+'-error',role:'alert'});
  const input=el('input',{id,type:'text',value:settings[item.id],maxlength:80,autocomplete:'off',spellcheck:'false','aria-describedby':id+'-help '+id+'-music '+id+'-preview '+id+'-error'});
  const requests=createFilenamePreview(value=>invoke('prepare_filename',{value}),result=>{
    const examples={title:t('filenameExampleTitle'),channel:t('filenameExampleChannel'),date:'2026-11-03',id:'aBc123xYz',resolution:'1080p'};
    const name=result.pattern?.replace(/\{(title|channel|date|id|resolution)\}/g,(_,key)=>examples[key]);
    preview.textContent=result.error?t(result.error):t('filenamePreview').replace('{name}',name);
  });
  filenamePreview=requests;
  const presets=select([['',t('filenameCustom')],...filenamePresets.map(([name,pattern])=>[pattern,t('filename_'+name)])],'',value=>{if(value){input.value=value;refresh();}});
  const refresh=()=>{error.textContent='';input.removeAttribute('aria-invalid');presets.value=filenamePresets.some(([,pattern])=>pattern===input.value)?input.value:'';void requests.request(input.value);};
  input.oninput=refresh;
  const save=button(t('save'),null,{type:'submit'});
  const form=el('form',{onsubmit:async event=>{
    event.preventDefault();if(saving)return;
    const value=input.value;
    if(value.length>80||/[\u0000-\u001f\u007f-\u009f/\\%]/u.test(value)){
      input.setAttribute('aria-invalid','true');error.textContent=t('globalFilenameInvalid');input.focus();return;
    }
    saving=true;input.disabled=true;presets.disabled=true;save.disabled=true;
    try{const result=await action('save_settings',{values:{[item.id]:value}});
      if(result!==undefined){settings[item.id]=value;render();status.textContent=t('settingsSaved');document.querySelector('#'+id)?.focus({preventScroll:true});}
      else error.textContent=t('globalFilenameSaveFailed');
    }finally{saving=false;input.disabled=false;presets.disabled=false;save.disabled=false;}
  }},[input,label('filenamePreset',presets),preview,error,save]);
  target.append(el('section',{class:'setting filename-setting','aria-label':t(item.title)},[
    el('div',{class:'setting-copy'},[el('label',{for:id,text:t(item.title)}),el('p',{id:id+'-help',text:t(item.help)}),el('p',{id:id+'-music',text:t('globalFilenameMusic')})]),form,
  ]));
  refresh();
}
function audioControl(){
  const control=el('select',{'aria-describedby':'audio-choice-hint',onchange:event=>{audioId=event.target.value;render();}});
  for(const group of audioOptionsForMode(audioMenu,settings.advanced)){
    const choices=group.tier?el('optgroup',{label:t('audioTier_'+group.tier)}):control;
    for(const option of group.options){const node=el('option',{value:option.id,text:t(option.labelKey)});node.selected=option.id===audioId;choices.append(node);}
    if(group.tier)control.append(choices);
  }
  control.disabled=!audioMenu.length;return control;
}
function trimControls(){
    const duration=currentInspection(inspection,link)?.media?.duration;
    const enabled=el('input',{type:'checkbox',checked:trimEnabled,disabled:!duration,onchange:event=>{trimEnabled=event.target.checked;if(trimEnabled){subtitleMode='off';subtitleCodes=[];embedChapters=false;}if(trimEnabled&&!trimEnd)trimEnd=String(duration);render();}});
    const controls=el('section',{class:'trim-controls','aria-label':t('trim')},[label('trimEnabled',enabled),el('p',{id:'trim-help',text:t(duration?'trimHelp':'trim_metadata_required')})]);
    if(trimEnabled){
      controls.append(label('trimStart',el('input',{type:'text',value:trimStart,maxlength:24,'aria-describedby':'trim-help',oninput:event=>trimStart=event.target.value})),
        label('trimEnd',el('input',{type:'text',value:trimEnd,maxlength:24,'aria-describedby':'trim-help',oninput:event=>trimEnd=event.target.value})));
    }
    return controls;
  }

function videoControls(){
  const info=currentInspection(inspection,link),tracks=subtitleTracksView(info),visible=tracks.slice(0,200);
  const controls=el('section',{class:'video-options','aria-label':t('videoOptions')},[
    label('embedChapters',el('input',{type:'checkbox',checked:embedChapters,disabled:trimEnabled,onchange:event=>embedChapters=event.target.checked})),
    el('p',{text:t(trimEnabled?'video_options_with_trim':'chaptersHelp')}),
  ]);
  if(kind!=='video'){controls.hidden=true;return controls;}
  const mode=select([['off',t('subtitlesOff')],['inside',t('subtitlesMp4')],['mkv',t('subtitlesMkv')]],subtitleMode,value=>{subtitleMode=value;render();});
  mode.disabled=trimEnabled||!tracks.length;
  controls.append(label('subtitleMode',mode),el('p',{id:'subtitle-help',text:t(!info?'subtitle_metadata_required':tracks.length?'subtitleHelp':'subtitlesNone')}));
  if(!trimEnabled&&subtitleMode!=='off'&&tracks.length){
    const languages=el('select',{multiple:'',size:Math.min(6,visible.length),'aria-describedby':'subtitle-help',onchange:event=>subtitleCodes=[...event.target.selectedOptions].map(option=>option.value)});
    for(const track of visible){const option=el('option',{value:track.code,text:track.name+' · '+track.code+(track.auto?' · '+t('automaticSubtitles'):'')});option.selected=subtitleCodes.includes(track.code);languages.append(option);}
    controls.append(label('subtitleLanguages',languages));
    if(tracks.length>visible.length)controls.append(el('p',{text:t('subtitleDisplayLimit').replace('{count}',tracks.length)}));
  }
  return controls;
}

function editLink(value){const changedAddress=link.trim()!==value.trim();link=value;if(changedAddress){galleryPreview=null;document.getElementById('gallery-preview')?.remove();}if(changedAddress&&applyQualityDefaults())render();if(!currentInspection(inspection,link)){trimEnabled=false;trimStart='0:00';trimEnd='';inspection=null;subtitleMode='off';subtitleCodes=[];embedChapters=false;document.querySelector('.trim-controls')?.replaceWith(trimControls());document.querySelector('.video-options')?.replaceWith(videoControls());document.querySelector('#inspection')?.remove();document.querySelector('#control-quality')?.replaceWith(heightControl());}const inspect=document.querySelector('#inspect-link');if(inspect)inspect.disabled=probeBusy||galleryBusy||!link.trim();const gallery=document.getElementById('inspect-gallery');if(gallery)gallery.disabled=probeBusy||galleryBusy||!link.trim();for(const id of ['download-link','clear-link']){const control=document.querySelector('#'+id);if(control)control.disabled=submitting||!link.trim()||(id==='download-link'&&kind==='audio'&&!chosenAudio())||(id==='clear-link'&&incomingAcknowledgements>0);}const next=document.querySelector('#next-incoming');if(next)next.disabled=Boolean(link.trim())||incomingAcknowledgements>0||submitting;}
function receiveIncoming(batch){const current={link,pending:incomingPending,error:incomingError,sequence:incomingSequence},next=incomingView(current,batch);if(next===current)return;const previousLink=link;link=next.link;if(link.trim()!==previousLink.trim())applyQualityDefaults();incomingPending=next.pending;incomingError=next.error;incomingSequence=next.sequence;if(!currentInspection(inspection,link)){inspection=null;trimEnabled=false;trimStart='0:00';trimEnd='';}render();}
async function readIncoming(){if(readingIncoming){incomingAgain=true;return;}readingIncoming=true;do{incomingAgain=false;const batch=await action('incoming',{},true);if(batch)receiveIncoming(batch);}while(incomingAgain);readingIncoming=false;}
async function acknowledgeIncoming(url){incomingAcknowledgements++;try{const batch=await action('ack_incoming',{url},true);if(batch)receiveIncoming(batch);}finally{incomingAcknowledgements--;render();if(document.activeElement===document.body)document.querySelector('#control-link')?.focus({preventScroll:true});}}
async function clearCurrentLink(){if(submitting||incomingAcknowledgements)return;const address=link.trim();link='';inspection=null;galleryPreview=null;render();document.querySelector('#control-link')?.focus({preventScroll:true});await acknowledgeIncoming(address||null);}
async function inspectLink(){if(probeBusy||galleryBusy||!link.trim())return;const requested=link.trim();probeBusy=true;render();const result=await action('probe_link',{url:requested,playlist:false});probeBusy=false;if(result&&link.trim()===requested){inspection={url:requested,info:result};}render();if(document.activeElement===document.body)document.querySelector('#inspect-link')?.focus();}
async function inspectGallery(){
  const requested=link.trim();
  if(probeBusy||galleryBusy||!requested)return;
  galleryBusy=true;
  galleryPreview=null;
  render();
  const result=await action('probe_gallery',{url:requested});
  galleryBusy=false;
  if(result&&link.trim()===requested)galleryPreview={...result,url:requested};
  render();
  if(document.activeElement===document.body)document.getElementById('inspect-gallery')?.focus();
}
function galleryControls(){
  const control=button(t(galleryBusy?'galleryInspecting':'galleryInspect'),inspectGallery,{
    id:'inspect-gallery',disabled:probeBusy||galleryBusy||!link.trim(),
  });
  const section=el('section',{class:'processing-controls','aria-label':t('galleryInspect')},[control]);
  if(galleryPreview?.url===link.trim()){
    const key=galleryPreview.count===0?'galleryNoPhotosInPreview':galleryPreview.limited?'galleryCountLimited':galleryPreview.count===1?'galleryCountSingle':'galleryCount';
    const summary=t(key)
      .replace('{count}',galleryPreview.count.toLocaleString(settings.language));
    section.append(el('div',{id:'gallery-preview'},[
      el('p',{role:'status',text:summary}),
      el('ul',{},galleryPreview.examples.map(name=>el('li',{text:name}))),
    ]));
  }
  return section;
}
function renderApp(){feedback.hide();groups.hide();downloadsView?.observer.disconnect();downloadsView=null;historySearchView=null;filenamePreview?.cancel();filenamePreview=null;theme();root.replaceChildren();
  if(page!=='settings'||settingsPage!=='sessions'||query||shutdown.active())sessionEditor.hide();
  if(page!=='following'||shutdown.active())followingView.hide();
  if(shutdown.active()){shutdown.render(root);return;}
  if(!settings.advanced){audioId=simpleAudioId(chosenAudio());trimEnabled=false;filenameEnabled=false;}
  if(startupError){
    root.append(el('main',{class:'startup-error'},[
      el('h1',{text:t('app')}),el('h2',{text:t('startupBlocked')}),
      el('p',{role:'alert',text:t(startupError)}),el('p',{text:t('startupRecovery')}),
      label('language',select([['en','English'],['es','Español']],settings.language,value=>{settings.language=value;render();})),
    ]));
    return;
  }
  const header=el('header',{},[el('div',{class:'brand'},[el('h1',{text:t('app')})]),el('div',{class:'actions'},[button(t(settings.advanced?'advanced':'simple'),()=>persist('advanced',!settings.advanced),{id:'mode-button'}),button(t('settings'),()=>{page='settings';render();},{id:'settings-button','aria-current':page==='settings'?'page':'false'})])]);
  const url=el('input',{type:'url',value:link,placeholder:t('linkHint'),oninput:event=>editLink(event.target.value),onkeydown:event=>{if(event.key==='Enter')download();}});
  const bar=el('section',{class:'inputbar'},[label('link',url),...(kind==='video'?[label('quality',heightControl())]:[]),label('mediaType',select([['video',t('video')],['audio',t('audio')]],kind,value=>{kind=value;const prefs=processingPreferences(settings,kind);coverEnabled=prefs.cover;musicTags=prefs.music;render();})),button(t(probeBusy?'inspecting':'inspectLink'),inspectLink,{id:'inspect-link',disabled:probeBusy||galleryBusy||!link.trim()}),button(t('download'),download,{id:'download-link',class:'primary',disabled:submitting||!link.trim()||(kind==='audio'&&!chosenAudio())}),button(t('clearLink'),clearCurrentLink,{id:'clear-link',disabled:submitting||incomingAcknowledgements>0||!link.trim()})]);
  if(settings.mode==='ask'&&!settings.remember_last)bar.append(el('p',{class:'audio-hint',text:t('askQualityHelp')}));
  if(kind==='audio')bar.append(label('audioFormat',audioControl()),el('p',{id:'audio-choice-hint',class:'audio-hint',text:t(chosenAudio()?.hintKey??'chooseAudioOption')}));
  if(kind==='audio'&&!settings.advanced){
    const applied=processingRequest(false,{kind,audio_format:chosenAudio()?.format},coverEnabled,musicTags);
    const options=[applied.music_tags?t('musicNamesTags'):null,applied.cover?t('coverImage'):null].filter(Boolean).join(' · ');
    bar.append(el('p',{class:'audio-hint',text:options?t('processingSummary').replace('{options}',options):t('processingNone')}));
  }
  const main=el('main',{id:'content',tabindex:'-1'}),nav=el('nav',{},['queue','history','groups',...(settings.advanced?['convert']:[]),'following'].map(key=>button(t(key),()=>{page=key;render();},{id:'nav-'+key,'aria-current':page===key?'page':'false'})));
  const viewControls=el('div',{class:'view-controls'},[bar]);
  root.append(header,viewControls);
  if(settings.advanced){
    const optionsPage=page;
    const advanced=el('details',{class:'advanced-controls',...(downloadOptionsOpen[optionsPage]?{open:''}:{}),ontoggle:event=>downloadOptionsOpen[optionsPage]=event.currentTarget.open},[el('summary',{text:t('downloadOptions')}),trimControls()]);
    const wav=kind==='audio'&&chosenAudio()?.format==='wav';
    const controls=el('section',{class:'processing-controls','aria-label':t('advanced')},[
      label('coverImage',el('input',{type:'checkbox',checked:!wav&&coverEnabled,disabled:wav,onchange:event=>coverEnabled=event.target.checked})),
      el('p',{text:t(wav?'coverWavUnavailable':'coverHelp')}),
    ]);
    if(kind==='audio')controls.append(label('musicNamesTags',el('input',{type:'checkbox',checked:musicTags,onchange:event=>musicTags=event.target.checked})),el('p',{text:t('musicTagsHelp')}));
    advanced.append(galleryControls(),controls,videoControls(),filenameControls());viewControls.append(advanced);
  }
  const inspected=currentInspection(inspection,link);if(inspected?.media){const info=el('section',{id:'inspection',class:'inspection','aria-live':'polite'},[el('h2',{text:inspected.media.title||t('inspectLink')})]);if(inspected.media.duration>0)info.append(el('p',{text:inspected.media.duration+' '+t('seconds')}));if(inspected.warnings)info.append(el('details',{},[el('summary',{text:t('engineWarnings')}),el('pre',{text:inspected.warnings})]));viewControls.append(info);}
  if(incomingPending.length||incomingError){const notice=el('section',{class:'incoming'},[el('p',{text:t('incomingCount').replace('{count}',incomingPending.length)})]);if(incomingPending.length)notice.append(button(t('useNextLink'),()=>{if(!link.trim()){link=incomingPending[0];applyQualityDefaults();render();}},{id:'next-incoming',disabled:Boolean(link.trim())||submitting||incomingAcknowledgements>0}));if(incomingError)notice.append(el('p',{role:'status',text:t(incomingError)}),button(t('close'),()=>acknowledgeIncoming(null),{disabled:incomingAcknowledgements>0}));viewControls.append(notice);}
  if(page==='history')viewControls.append(historySearchControls(main));
  root.append(el('div',{class:'workspace'},[nav,main]));
  updateFollowNavigation();
  if(page==='settings'){renderSettings(main);return;}
  if(page==='groups'){groups.render(main);return;}
  if(page==='convert'){conversion.render(main);slideshowView.render(main);return;}
  if(page==='following'){followingView.render(main);return;}
  renderDownloads(main);
}
function renderDownloads(main){
  const all=visibleRows(items,page,showHiddenHistory),rows=page==='history'?filterHistory(all,historyQuery):queueGroupRows(all,items);
  if(page==='history'&&historySearchView){
    const count=t('historySearchCount').replace('{count}',rows.length.toLocaleString(settings.language)).replace('{total}',all.length.toLocaleString(settings.language));
    if(historySearchView.count.textContent!==count)historySearchView.count.textContent=count;
    historySearchView.clear.disabled=!historyQuery;
  }
  if(downloadsView?.main===main&&downloadsView.page===page&&rows.length){downloadsView.rows=rows;downloadsView.draw();return;}
  const previousFocus=document.activeElement?.closest('article');const scrollTop=main.scrollTop;downloadsView?.observer.disconnect();downloadsView=null;main.replaceChildren();main.onscroll=null;
  if(!rows.length){const noMatch=page==='history'&&all.length&&historyQuery.trim(),hiddenOnly=page==='history'&&!showHiddenHistory&&visibleRows(items,'history',true).length>0&&!all.length;main.append(empty(hiddenOnly?'hiddenHistoryEmpty':noMatch?'noHistoryMatches':page==='queue'?'emptyQueue':'emptyHistory',hiddenOnly?'hiddenHistoryEmptyHelp':noMatch?'noHistoryMatchesHelp':page==='queue'?'emptyQueueHelp':'emptyHistoryHelp'));if(previousFocus)main.focus({preventScroll:true});return;}
  const spacer=el('div',{class:'spacer'}),slice=el('div',{class:'slice'});spacer.append(slice);main.append(spacer);
  const view={main,page,rows,observer:null,draw:null};
  view.draw=()=>{
    if(!main.isConnected)return;
    const active=document.activeElement,focused=active?.closest('article'),focusedId=focused?.dataset.downloadId,focusedAction=active?.dataset.action;
    const window=rowWindow(view.rows.length,main.scrollTop,88,main.clientHeight);spacer.style.height=window.total+'px';slice.style.top=window.top+'px';
    const existing=new Map([...slice.children].map(node=>[node.dataset.downloadId,node]));
    const wanted=view.rows.slice(window.start,window.end).map(item=>{
      const node=existing.get(item.id);
      const before=node&&rowModels.get(node);
      if(item.counts){
        if(!before||before.title!==item.title)return groupQueueRow(item);
        const status=node.querySelector('[data-role="state"]');
        const message=groupQueueState(item.counts);
        if(status.textContent!==message)status.textContent=message;
        return node;
      }
      if(!before||before.state!==item.state||before.title!==item.title||before.message!==item.message||rowActions(before).join()!==rowActions(item).join())return row(item);
      node.querySelector('[data-role="state"]').textContent=rowState(item);
      const progress=node.querySelector('progress');
      if(progress)progress.value=item.progress;
      rowModels.set(node,item);
      return node;
    });
    const keep=new Set(wanted);for(const node of [...slice.children])if(!keep.has(node))node.remove();wanted.forEach((node,index)=>{if(slice.children[index]!==node)slice.insertBefore(node,slice.children[index]??null);});
    if(focusedId&&document.activeElement!==active){const target=wanted.find(node=>node.dataset.downloadId===focusedId);const action=target&&[...target.querySelectorAll('button')].find(node=>node.dataset.action===focusedAction);(action??target?.querySelector('button')??target??main).focus({preventScroll:true});}
  };
  view.observer=new ResizeObserver(view.draw);view.observer.observe(main);downloadsView=view;main.onscroll=view.draw;main.scrollTop=scrollTop;view.draw();
}
function empty(title,help){return el('section',{class:'empty'},[el('h2',{text:t(title)}),el('p',{text:t(help)})]);}
function groupQueueState({active,waiting,done,ended}){
  return [[active,'queueGroupActive'],[waiting,'queueGroupWaiting'],[done,'queueGroupDone'],[ended,'queueGroupEnded']]
    .filter(([count])=>count>0).map(([count,key])=>t(key).replace('{count}',count)).join(' · ');
}
function groupQueueRow(item){
  const title=t('queueGroupTitle').replace('{title}',item.title);
  const article=el('article',{class:'row queue-group-row','data-download-id':item.id,tabindex:'-1'},[
    el('div',{},[el('h2',{class:'title',text:title,title}),el('p',{'data-role':'state',text:groupQueueState(item.counts)})]),
  ]);
  rowModels.set(article,item);
  return article;
}
function rowState(item){return rowStateText(item,t);}
function row(item){
  const title=el('div',{class:'title',text:item.title,title:item.title});
  const text=el('div',{},[title,el('p',{'data-role':'state',text:rowState(item)})]);
  if(['downloading','processing'].includes(item.state))text.append(el('progress',{value:item.progress,max:100,'aria-label':t(item.state)}));
  const details=button(t('jobDetails'),()=>jobDetails.open(item.id),{id:'row-'+item.id+'-details','data-action':'details','aria-label':t('jobDetailsFor').replace('{title}',item.title)});
  const article=el('article',{class:'row','data-download-id':item.id,tabindex:'-1'},[text,el('div',{class:'actions'},[details])]);
  rowModels.set(article,item);return article;
}
function updateQueueView(previous=null,item=null){if(shutdown.active())return;if(page==='queue'||(page==='history'&&historyChangeAffectsView(previous,item)))renderDownloads(document.querySelector('main'));jobDetails.update();}
function receiveSnapshot(snapshot){shutdown.accept(snapshot.following?.shutdown);const current={sequence:queueSequence,items};const next=applyQueueSnapshot(current,snapshot);if(next!==current){queueSequence=next.sequence;items=next.items;updateQueueView();}if(invoke&&!shutdown.active())void followSummary.refresh();}
async function refreshQueue(){if(refreshingQueue)return;refreshingQueue=true;const snapshot=await action('snapshot');refreshingQueue=false;if(snapshot)receiveSnapshot(snapshot);}
function receiveChange(change){const current={sequence:queueSequence,items};const next=applyQueueChange(current,change);if(next.needsRefresh){void refreshQueue();return;}if(next===current)return;const before=items.find(item=>item.id===change.item.id);queueSequence=next.sequence;items=next.items;const note=downloadAnnouncement(before,change.item);if(note){const values={title:note.title,percent:note.percent,state:note.state?t(note.state)+(note.state==='done'?' · 100%':''):''};announcements.textContent=t(note.percent===undefined?'stateAnnouncement':'progressAnnouncement').replace(/\{([a-z]+)\}/g,(_,key)=>values[key]??'');}updateQueueView(before,change.item);if((before?.fresh||change.item.fresh)&&(before?.fresh!==change.item.fresh||before?.follow_id!==change.item.follow_id))void followSummary.refresh();}
async function download(){
  if(!link.trim()||submitting)return;
  let trim;try{trim=trimRequest(settings.advanced,trimEnabled,trimStart,trimEnd,inspection,link);}catch(error){status.textContent=t(error.message);return;}
  const audio=chosenAudio();if(kind==='audio'&&!audio){status.textContent=t('chooseAudioOption');return;}
  const requested=link.trim(),chosen=kind==='audio'?quality(kind,0,audio.format,audio.bitrate):quality(kind,height,'m4a',0);
  let video;try{video=videoProcessingRequest(settings.advanced,kind,inspection,link,{mode:subtitleMode,codes:subtitleCodes,embedChapters},Boolean(trim));}catch(error){status.textContent=t(error.message);return;}
  const request={url:requested,quality:chosen,trim,processing:{...processingRequest(settings.advanced,chosen,coverEnabled,musicTags,filenameEnabled?filenamePattern:null),...video}};
  submitting=true;render();document.querySelector('#control-link')?.focus({preventScroll:true});
  try{
    const result=await enqueueWithDuplicateConfirmation(request,{enqueue:args=>action('enqueue',args),ask:existing=>duplicatePrompt.ask(existing)});
    if(result?.status==='accepted'){
      settings=appliedRememberedQuality(settings,result);
      link=afterSubmittedLink(link,requested);if(!currentInspection(inspection,link))inspection=null;
      page='queue';await acknowledgeIncoming(requested);if(result.warning==='quality_not_remembered')status.textContent=t('quality_not_remembered');
    }
  }finally{submitting=false;render();}
}
function renderSettings(main){
  const tabs=['downloads','network','sites','sessions','backup','appearance','language','updates','features','feedback','about'];
  const tabId=key=>'settings-tab-'+key;
  const panelId=key=>'settings-panel-'+key;
  const panels=tabs.map(key=>el('div',{id:panelId(key),role:'tabpanel',tabindex:0,
    'aria-labelledby':tabId(key),...(settingsPage===key?{}:{hidden:''}),
  }));
  const activePanel=panels[tabs.indexOf(settingsPage)];
  const results=el('div',{role:'region','aria-label':t('searchSettings')});
  const refreshContent=()=>{
    activePanel.hidden=Boolean(query);
    results.hidden=!query;
    if(query){
      activePanel.replaceChildren();
      renderSettingsResults(results);
    }else{
      results.replaceChildren();
      renderSettingsResults(activePanel);
    }
  };
  const activate=key=>{
    settingsPage=key;
    query='';
    renderApp();
    document.getElementById(tabId(key)).focus({preventScroll:true});
  };
  const search=el('input',{
    id:'settings-search',class:'search',type:'search',placeholder:t('searchSettings'),
    'aria-label':t('searchSettings'),value:query,
    oninput:event=>{query=event.target.value;refreshContent();},
    onkeydown:event=>{
      if(event.key!=='Enter'||event.isComposing||event.repeat)return;
      const [first]=searchSettings(query,settings.advanced);
      if(!first)return;
      event.preventDefault();
      openSettingResult(first);
    },
  });
  const tabList=el('div',{class:'tabs',role:'tablist','aria-label':t('settings')},tabs.map(key=>
    button(t(key),()=>activate(key),{
      id:tabId(key),role:'tab',tabindex:settingsPage===key?0:-1,
      'aria-controls':panelId(key),'aria-selected':String(settingsPage===key),
      onkeydown:event=>{
        if(event.altKey||event.ctrlKey||event.metaKey||event.shiftKey||event.isComposing)return;
        const destination=settingsTabDestination(tabs,key,event.key);
        if(!destination)return;
        event.preventDefault();
        activate(destination);
      },
    }),
  ));
  main.append(search,tabList,...panels,results);
  refreshContent();
  const selected=tabList.querySelector('[aria-selected=true]');
  if(selected){
    const visibleRight=tabList.getBoundingClientRect().left+tabList.clientWidth;
    const overflow=selected.getBoundingClientRect().right-visibleRight;
    if(overflow>0)tabList.scrollLeft+=overflow+8;
  }
}
function openSettingResult({id,page:destination}){
  settingsPage=destination;
  query='';
  render();
  const control=document.getElementById('setting-'+id);
  if(!control)return;
  control.focus({preventScroll:true});
  control.scrollIntoView({block:'center',inline:'nearest'});
  control.classList.add('highlight');
  setTimeout(()=>control.classList.remove('highlight'),1800);
}
function renderSetting(target,item){
  if(item.kind==='sessionImport'||item.kind==='profileImport')return;
  if(item.kind==='profileExport'){renderSettingsProfile(target,item);return;}
  if(item.kind==='filename'){renderFilenameSetting(target,item);return;}
  if(item.kind==='siteRules'){rulesEditor.render(target);return;}
  if(item.kind==='paletteEditor'){paletteEditor.render(target);return;}
  const value=settings[item.id];
  const save=next=>persist(item.id,next);
  let control;
  if(item.kind==='boolean'){
    control=el('input',{type:'checkbox',checked:value,onchange:event=>save(event.target.checked)});
  }else if(item.kind==='sponsorMode'){
    control=select(['off','remove','mark'].map(mode=>[mode,t('sponsor_'+mode)]),value,save);
  }else if(item.kind==='sponsorCategories'){
    control=el('select',{multiple:'',size:8,onchange:event=>{
      const codes=[...event.target.selectedOptions].map(option=>option.value);
      if(!codes.length){
        status.textContent=t('sponsorCategoriesRequired');
        const saved=settings[item.id].split(',');
        for(const option of event.target.options)option.selected=saved.includes(option.value);
        return;
      }
      void save(codes.join(','));
    }});
    const selected=value.split(',');
    for(const code of sponsorCategories){
      const option=el('option',{value:code,text:t('sponsorCategory_'+code)});
      option.selected=selected.includes(code);
      control.append(option);
    }
  }else if(item.kind==='proxy'){
    control=el('input',{type:'url',value,maxlength:2048,autocomplete:'off',spellcheck:'false',onchange:event=>save(event.target.value)});
  }else if(item.kind==='number'){
    control=el('input',{type:'number',min:item.min,max:item.max,value,onchange:event=>save(Number(event.target.value))});
  }else{
    const options=item.kind==='downloadMode'?modeMenu.map(mode=>[mode.id,t(mode.labelKey)])
      :item.kind==='language'?[['en','English'],['es','Español']]
      :Object.entries(availablePalettes).filter(([,p])=>item.kind==='darkPalette'?p.dark:item.kind==='lightPalette'?!p.dark:true)
        .map(([id,palette])=>[id,palette.name??id[0].toUpperCase()+id.slice(1)]);
    control=select(options,value,save);
  }
  control.id='setting-'+item.id;
  if(item.help)control.setAttribute('aria-describedby',control.id+'-help');
  const copy=el('div',{class:'setting-copy'},[el('label',{for:control.id,text:t(item.title)})]);
  if(item.help)copy.append(el('p',{id:control.id+'-help',text:t(item.help)}));
  target.append(el('div',{class:'setting'},[copy,control]));
}
function renderSettingsResults(target){
  filenamePreview?.cancel();
  filenamePreview=null;
  if(settingsPage!=='sessions'||query)sessionEditor.hide();
  target.replaceChildren();
  const registry=settingsRegistry(settings.advanced);
  if(!query&&settingsPage==='sessions')sessionEditor.render(target);
  if(query){
    const found=searchSettings(query,settings.advanced);
    if(!found.length)target.append(el('p',{text:t('noResults')}));
    for(const item of found){
      const title=t(item.title),pageTitle=t(item.page);
      const caption=title===pageTitle?title:title+' · '+pageTitle;
      target.append(button(caption,()=>openSettingResult(item)));
    }
    return;
  }
  const groups=settingsGroups(registry,settingsPage);
  for(const [title,items] of groups){
    let section=target;
    if(title){
      const headingId='settings-group-'+title;
      section=el('section',{class:'settings-group','aria-labelledby':headingId},[
        el('h2',{id:headingId,text:t(title)}),
      ]);
      target.append(section);
    }
    for(const item of items)renderSetting(section,item);
  }
  if(settingsPage==='updates'){
    target.append(el('p',{id:'engine-update-status',role:'status',text:engineUpdateMessage(engineUpdate,t)}));
    appUpdate.render(target);
  }
  else if(settingsPage==='features'){
    const entries=FEATURES.map(([title,description])=>el('li',{},[
      el('h2',{text:t(title)}),
      el('p',{text:t(description)}),
    ]));
    target.append(el('ul',{class:'feature-catalog'},entries));
  }
  else if(settingsPage==='about')target.append(el('h2',{text:t('app')+' 0.1.0'}),el('p',{text:t('offline')}),el('p',{text:t('sourceUnavailable')}));
  else if(settingsPage==='feedback')feedback.render(target);
  else if(!groups.size)target.append(el('p',{text:t('unimplemented')}));
}
matchMedia('(prefers-color-scheme:dark)').addEventListener('change',theme);
document.addEventListener('visibilitychange',()=>updateNotice.refresh());
document.addEventListener('dragover',event=>event.preventDefault());document.addEventListener('drop',event=>{event.preventDefault();editLink(event.dataTransfer.getData('text/uri-list')||event.dataTransfer.getData('text/plain'));render();});
if(invoke)await window.__TAURI__.event.listen('exit-state-changed',event=>shutdown.accept(event.payload));
render();
if(invoke){
  await window.__TAURI__.event.listen('follow-store-changed',()=>{if(!shutdown.active())void followSummary.refresh();});
  await window.__TAURI__.event.listen('queue-item-changed',event=>receiveChange(event.payload));
  await window.__TAURI__.event.listen('queue-reset',event=>receiveSnapshot(event.payload));
  await window.__TAURI__.event.listen('launch-links-available',()=>void readIncoming());
  await window.__TAURI__.event.listen('desktop-work-warning',event=>{
    if(['keepAwakeUnavailable','trayUnavailable','settings_save_failed'].includes(event.payload))status.textContent=t(event.payload);
  });
  await window.__TAURI__.event.listen('engine-update-status',event=>{
    engineUpdate=event.payload;
    engineUpdateEvents++;
    const region=document.querySelector('#engine-update-status');
    const message=engineUpdateMessage(engineUpdate,t);
    if(region&&region.textContent!==message)region.textContent=message;
  });
  const initialSequence=engineUpdateEvents;
  const initial=await action('snapshot');
  if(initial){
    startupError=startupFailure(initial);
    if(startupError){render();}
    else{
      if(engineUpdateEvents===initialSequence)engineUpdate=initial.engineUpdate;
      isolated=initial.isolated===true;
      settings={...defaults,...initial.settings};
      applyPaletteCatalog(initial);
      audioMenu=audioOptionsView(initial.audioChoices);
      filenamePresets=initial.filenamePresets??[];
      modeMenu=downloadModesView(initial.downloadModes);
      siteRules=initial.siteRules??[];
      sessionInfo=initial.sessions??{cookie_count:0,domains:[]};
      applyQualityDefaults();
      receiveSnapshot(initial);
      render();
      status.textContent=[initial.recoveredBackup?'backup_recovered':null,initial.cleanupPending?'probe_cleanup_failed':null,initial.quarantinedScratch?'scratch_quarantined':null].filter(Boolean).map(t).join(' ');
      void appUpdate.checkOnStartup();
      await readIncoming();
    }
  }
}
