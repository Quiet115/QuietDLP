import en from './strings-en.js';
import es from './strings-es.js';
export const languages={en,es};
export function rowStateText(item,t){
  const recycled={in_progress:'history_output_recycle_pending',recycled:'outputRecycled',review:'outputRecycleReviewStatus'}[item.recycled_output];
  return t(rowStatusKey(item))
    +(item.progress?' · '+Math.round(item.progress)+'%':'')
    +(item.state==='done'&&item.subtitles_missing===true?' · '+t('subtitlesMissing'):'')
    +(item.fresh===true&&item.follow_id?' · '+t('followNew'):'')
    +(item.history_hidden?' · '+t('historyEntryHidden'):'')
    +(typeof recycled==='string'?' · '+t(recycled):'');
}
// Invalidations share one request, with at most one pending refresh; no idle polling.
export function createFollowSummary(request,onCount,onError){
  let running=null,again=false;
  function refresh(){
    again=true;if(running)return running;
    running=(async()=>{
      do{
        again=false;
        try{const result=await request(),count=result.value?.pages_with_new;if(!result.error&&Number.isSafeInteger(count)&&count>=0)onCount(count);else onError();}
        catch{onError();}
      }while(again);
    })().finally(()=>running=null);
    return running;
  }
  return {refresh};
}
export function historyChangeAffectsView(previous,item){
  return !item||[previous,item].some(row=>row&&['done','failed','canceled'].includes(row.state));
}
export function filterHistory(items,query){
  const words=normalize(String(query).trim().slice(0,200)).split(/\s+/).filter(Boolean);
  if(!words.length)return items;
  return items.filter(item=>{
    let host='';try{const url=new URL(item?.url);if(['http:','https:'].includes(url.protocol))host=url.hostname.replace(/^www\./,'').replace(/^m\./,'');}catch{}
    const kind=item?.quality?.kind;
    const type=kind==='video'?'video vídeo':kind==='audio'?'audio':kind==='photo'?'photos fotos':'';
    const text=[item?.title,item?.group?.title,item?.details?.group_title,host,type,item?.quality?.audio_format,item?.quality?.height].filter(value=>typeof value==='string'||typeof value==='number').join(' ');
    const searchable=normalize(text);return words.every(word=>searchable.includes(word));
  });
}
export function rowStatusKey(item){
  if(item.state==='processing'&&item.message==='waiting_group_order')return 'waitingGroupOrderShort';
  const waiting={waiting_retry:'waitingRetryShort',waiting_connection:'waitingConnectionShort',waiting_unmetered:'waitingUnmeteredShort',network_cost_unknown:'unknownCostShort',network_status_unknown:'unknownConnectionShort'};
  if(item.state==='queued'&&Object.hasOwn(waiting,item.message))return waiting[item.message];
  return item.state;
}
export function downloadModesView(rows){
  if(!Array.isArray(rows))return [];
  return rows.filter(row=>Array.isArray(row)&&Object.hasOwn(en,'mode_'+row[0])&&(row[0]==='ask'?row[1]===null:row[1]&&['video','audio'].includes(row[1].kind)&&Number.isSafeInteger(row[1].height)&&row[1].height>=0&&row[1].height<=16384)).map(([id,quality])=>({id,quality,labelKey:'mode_'+id}));
}
export function initialQuality(settings,groups,modes=[],override=null){
  const fallback={kind:'video',height:'0',audioId:'m4a:0'};
  const preset=override??modes.find(mode=>mode.id===settings.mode)?.quality;
  if(settings.remember_last!==true&&!preset)return fallback;
  const remembered=!override&&settings.remember_last===true;
  const format=remembered?settings.last_audio_format:preset.audio_format,bitrate=remembered?settings.last_audio_bitrate:preset.audio_bitrate;
  const kind=remembered?(settings.last_kind==='AUDIO'?'audio':'video'):preset.kind;
  const height=remembered?settings.last_height:preset.height;
  const all=groups.flatMap(group=>group.options);
  const audio=all.find(option=>option.format===format&&option.bitrate===bitrate)??all.find(option=>option.format===format);
  return {kind,
    height:Number.isSafeInteger(height)&&height>=0&&height<=16384?String(height):'0',
    audioId:audio?.id??'m4a:0'};
}
export function qualityForLink(settings,groups,modes,rules,address){
  let host='';try{const url=new URL(address);if(['https:','http:'].includes(url.protocol)&&!url.username&&!url.password)host=url.hostname.toLowerCase().replace(/^(?:(?:www|m)\.)+/,'');}catch{}
  const rule=Array.isArray(rules)?rules.filter(rule=>typeof rule.host==='string'&&rule.quality&&host&&(host===rule.host||host.endsWith('.'+rule.host))).sort((a,b)=>b.host.length-a.host.length)[0]:null;
  return initialQuality(settings,groups,modes,rule?.quality);
}
export function appliedRememberedQuality(settings,result){
  const quality=result?.remembered;
  if(!quality||!['audio','video'].includes(quality.kind)||!Number.isSafeInteger(quality.height)||!Number.isSafeInteger(quality.audio_bitrate)||typeof quality.audio_format!=='string')return settings;
  return {...settings,last_kind:quality.kind.toUpperCase(),last_height:quality.height,last_audio_format:quality.audio_format,last_audio_bitrate:quality.audio_bitrate};
}
export function createFilenamePreview(prepare,show){
  let generation=0;
  return {cancel(){generation++;},async request(value){
    const request=++generation;
    try{const pattern=await prepare(value);if(request===generation)show({pattern});}
    catch{if(request===generation)show({error:'invalid_filename_template'});}
  }};
}
export function processingPreferences(settings,kind){
  return {cover:kind==='audio'?settings.cover_audio===true:kind==='video'&&settings.cover_video===true,music:kind==='audio'&&settings.music_names===true};
}
export const MAX_VISIBLE_SUBTITLE_TRACKS=200;
export function subtitleTracksView(info){
  const tracks=info?.media?.subtitles;if(!Array.isArray(tracks))return [];
  const seen=new Set();
  return tracks.filter(track=>{
    if(!track||typeof track.code!=='string'||!/^[a-z0-9][a-z0-9_-]{0,63}$/i.test(track.code)||['all','live_chat'].includes(track.code)||seen.has(track.code))return false;
    seen.add(track.code);return true;
  }).map(track=>({code:track.code,name:typeof track.name==='string'?track.name:track.code,auto:track.auto===true}));
}
export function rememberedSubtitleSelection(info,settings){
  const saved=settings.last_subtitles;
  if(settings.remember_subtitles!==true||!['inside','mkv','file'].includes(saved?.mode)||!Array.isArray(saved.codes)){
    return {mode:'off',codes:[]};
  }
  const available=new Set(subtitleTracksView(info).slice(0,MAX_VISIBLE_SUBTITLE_TRACKS).map(track=>track.code));
  const codes=saved.codes.filter(code=>available.has(code));
  return {mode:codes.length?saved.mode:'off',codes};
}
export function parseGroupLinks(text){
  if(typeof text!=='string'||text.length>262144)throw Error('invalid_group');
  const lines=text.split(/\r?\n/).map(line=>line.trim()).filter(Boolean);
  if(lines.length<1||lines.length>1000)throw Error('invalid_group');
  const seen=new Set();
  return lines.map(line=>{
    let url;try{url=new URL(line);}catch{throw Error('invalid_group');}
    if(!['https:','http:'].includes(url.protocol)||!url.hostname||url.username||url.password||line.length>8192||/\s/.test(line))throw Error('invalid_group');
    if(seen.has(url.href))throw Error('duplicate_group_link');seen.add(url.href);return url.href;
  });
}
export function droppedMediaLink(transfer){
  if(!transfer||Array.from(transfer.types??[]).includes('Files'))return null;
  const list=transfer.getData('text/uri-list');
  if(list.length>32768)return null;
  const links=list
    ?list.split(/\r?\n/).map(line=>line.trim()).filter(line=>line&&!line.startsWith('#'))
    :[transfer.getData('text/plain').trim()];
  if(links.length!==1||!/^https?:\/\//i.test(links[0])||/[\x00-\x1f\x7f]/.test(links[0]))return null;
  try{return parseGroupLinks(links[0])[0];}
  catch{return null;}
}
export function pastedMediaLink(event){
  const editable=event.target?.closest?.('input, textarea, [contenteditable]:not([contenteditable="false"])');
  return event.defaultPrevented||editable?null:droppedMediaLink(event.clipboardData);
}
export function playlistSelection(list,indexes){
  if(!list||!Array.isArray(list.entries)||list.entries.length>1000||!Array.isArray(indexes)||!indexes.length||new Set(indexes).size!==indexes.length||indexes.some(index=>!Number.isSafeInteger(index)||index<0||index>=list.entries.length))throw Error('invalid_playlist_selection');
  const selected=new Set(indexes),rows=list.entries.filter((_,index)=>selected.has(index));
  const urls=parseGroupLinks(rows.map(row=>row.url).join('\n'));
  return {urls,title:typeof list.title==='string'?list.title.replace(/[\x00-\x1f\x7f]/g,' ').slice(0,200):'',overflow:list.overflow===true};
}
export function videoProcessingRequest(advanced,kind,inspection,address,{mode,codes,embedChapters,splitChapters},trimming=false){
  if(!advanced||kind!=='video'||trimming)return {};
  if(splitChapters){
    if(embedChapters||mode!=='off')throw Error('chapter_split_conflict');
    return {split_chapters:true};
  }
  const result={embed_chapters:embedChapters===true};
  if(mode==='off')return result;
  const info=currentInspection(inspection,address);if(!info)throw Error('subtitle_metadata_required');
  const tracks=subtitleTracksView(info);
  if(!['inside','mkv','file'].includes(mode)||!Array.isArray(codes)||codes.length<1||codes.length>8||new Set(codes).size!==codes.length||codes.some(code=>!tracks.some(track=>track.code===code)))throw Error('invalid_subtitle_choice');
  if(mode==='file'&&new Set(codes.map(code=>code.toLowerCase())).size!==codes.length)throw Error('invalid_subtitle_choice');
  result.subtitles={codes:[...codes],mode,include_auto:codes.some(code=>tracks.some(track=>track.code===code&&track.auto))};return result;
}
export function processingRequest(advanced,quality,cover,music,filename=null){
  return {cover:Boolean(cover&&quality.kind!=='photo'&&!(quality.kind==='audio'&&quality.audio_format==='wav')),
    music_tags:Boolean(music&&quality.kind==='audio'),
    ...(advanced&&typeof filename==='string'?{filename}:{})};
}
export function trimRequest(advanced,enabled,start,end,inspection,address){
  if(!advanced||!enabled)return null;
  const duration=currentInspection(inspection,address)?.media?.duration;
  if(!Number.isSafeInteger(duration)||duration<=0)throw Error('trim_metadata_required');
  return {start,end,duration};
}
export function simpleAudioId(option){return option?.tier==='small'?'mp3:128':option?.tier==='standard'?'mp3:192':'m4a:0';}
export function videoHeightForMode(height,advanced){
  if(advanced)return String(height);
  const value=Number(height);return value>0&&value<=480?'480':value>480&&value<=720?'720':'0';
}
export function videoHeightForChoices(height,advanced,heights){
  const choice=videoHeightForMode(height,advanced);
  return !advanced||choice==='0'||heights.includes(Number(choice))?choice:'0';
}
export function audioOptionsForMode(groups,advanced){
  if(advanced)return groups;
  const all=groups.flatMap(group=>group.options);
  const options=[['m4a:0','levelHigh'],['mp3:192','levelMedium'],['mp3:128','levelLow']].map(([id,labelKey])=>{
    const option=all.find(option=>option.id===id);return option?{...option,labelKey}:null;
  }).filter(Boolean);
  return options.length?[{tier:null,options}]:[];
}
export function audioOptionsView(groups){
  if(!Array.isArray(groups))return [];
  return groups.filter(group=>Array.isArray(group)&&Array.isArray(group[1])&&Object.hasOwn(en,'audioTier_'+group[0])).map(([tier,rows])=>({tier,options:rows.filter(option=>
    option&&option.tier===tier&&typeof option.format==='string'&&Number.isSafeInteger(option.bitrate)&&option.bitrate>=0&&
    Object.hasOwn(en,`audio_${option.format}_${option.bitrate}`)
  ).map(option=>({...option,id:`${option.format}:${option.bitrate}`,labelKey:`audio_${option.format}_${option.bitrate}`,hintKey:`audio_${option.format}_${option.bitrate}_hint`}))})).filter(group=>group.options.length);
}
export function startupFailure(snapshot){
  if(!snapshot||!Object.hasOwn(snapshot,'startupError'))return null;
  return snapshot.startupError==='startup_data_newer'?'startup_data_newer':'startup_data_unavailable';
}
export function incomingView(current,batch){if(!Number.isSafeInteger(batch?.sequence)||batch.sequence<current.sequence||!Array.isArray(batch.urls))return current;const pending=batch.urls.slice();return {link:current.link.trim()?current.link:(pending[0]??''),pending,error:batch.error??null,sequence:batch.sequence};}
export const afterSubmittedLink=(current,submitted)=>current.trim()===submitted.trim()?'':current;
export function signInSite(address){
  if(typeof address!=='string')return null;
  let url;try{url=new URL(address);}catch{return null;}
  if(url.protocol!=='https:'||url.username||url.password||url.port)return null;
  const host=url.hostname;
  if(!host.split('.').every(Boolean)||!host.includes('.')||/^[\d.]+$/.test(host)
    ||host.endsWith('.localhost')||host.endsWith('.local')||host==='home.arpa'||host.endsWith('.home.arpa'))return null;
  const path=host==='www.instagram.com'||host==='instagram.com'?'/accounts/login/'
    :host==='www.facebook.com'||host==='facebook.com'?'/login/':'/';
  return url.origin+path;
}
export function failedSignInSite(item){
  return item?.state==='failed'&&item.message==='errLogin'?signInSite(item.url):null;
}
export function rowActions(item){
  if(item.job?.kind==='imported')return [item.history_hidden?'show_history_entry':'hide_history_entry'];
  if(['downloading','processing','queued'].includes(item.state))return ['pause','cancel'];
  const actions=[];
  if(failedSignInSite(item))actions.push('sessionOpenLogin');
  if(['paused','failed','canceled'].includes(item.state)&&item.message!=='follow_photo_missing'){
    const localAction={conversion:'reselectLocalFile',slideshow:'reselectSlideshow'}[item.job?.kind];
    actions.push(!item.pending_publication&&typeof localAction==='string'?localAction:'resume');
    if(!item.pending_publication&&item.state!=='canceled')actions.push('cancel');
  }
  if(!item.pending_publication){
    if(item.state==='done'){
      if(item.chapter_files?.length>1)actions.push('open_chapter_folder');
      if(item.recycled_output==='recycled')actions.push('verify_restored_output');
      if(!item.recycled_output&&item.output?.created_by_app===true)actions.push('open_output_file','copyOutputPath','reveal_output_file','recycle_output_file');
    }
    if(['done','failed','canceled'].includes(item.state))actions.push(item.history_hidden?'show_history_entry':'hide_history_entry');
  }
  return actions;
}
export function groupActions(items,id,allowSlideshow=false){
  const available=new Set();
  let galleryCount=0;
  let galleryReady=allowSlideshow;
  let firstMember;
  for(const item of items){
    if(item.group?.id!==id)continue;
    firstMember??=item;
    const photo=item.job?.kind==='photo';
    const originalAudio=item.job?.kind==='download'&&item.quality?.kind==='audio'
      &&item.quality.audio_format==='best'&&item.quality.audio_bitrate===0&&!item.trim;
    if(photo)galleryCount++;
    galleryReady=galleryReady&&item.url===firstMember.url&&
      (photo?item.state==='done'&&!item.pending_publication&&item.output?.created_by_app===true:originalAudio);
    if(item.pending_publication||['conversion','slideshow'].includes(item.job?.kind))continue;
    const keys=rowActions(item);
    if(keys.includes('pause'))available.add('pause_group');
    if(item.state==='paused')available.add('resume_group');
    if(keys.includes('cancel'))available.add('cancel_group');
    if(available.size===3)break;
  }
  if(galleryReady&&galleryCount>0)available.add('slideshowFromGallery');
  return ['pause_group','resume_group','cancel_group','slideshowFromGallery'].filter(key=>available.has(key));
}
export function applyQueueSnapshot(current,snapshot){const sequence=snapshot?.sequence??snapshot?.queueSequence;return Number.isSafeInteger(sequence)&&sequence>=current.sequence&&Array.isArray(snapshot.items)?{sequence,items:snapshot.items,needsRefresh:false}:current;}
export function applyQueueChange(current,event){if(!Number.isSafeInteger(event?.sequence)||event.sequence<=current.sequence||!event.item)return current;if(current.sequence<0||event.sequence!==current.sequence+1)return {...current,needsRefresh:true};return {sequence:event.sequence,items:mergeDownloadChange(current.items,event.item),needsRefresh:false};}
export function mergeDownloadChange(items,change){if(!change||typeof change.id!=='string'||!change.id)return items;const index=items.findIndex(item=>item.id===change.id);if(index<0)return [change,...items];const next=items.slice();next[index]=change;return next;}
export function downloadAnnouncement(previous,item){if(!item)return null;if(item.state==='queued'&&previous?.message!==item.message&&['waiting_retry','waiting_connection','waiting_unmetered','network_cost_unknown','network_status_unknown'].includes(item.message))return {title:item.title,state:item.message};if(previous?.state!==item.state&&['queued','paused','done','failed','canceled'].includes(item.state))return {title:item.title,state:item.state};if(!['downloading','processing'].includes(item.state))return null;const bucket=value=>Number.isFinite(value)?Math.max(0,Math.min(75,Math.floor(value/25)*25)):0;const after=bucket(item.progress);return after>bucket(previous?.progress)?{title:item.title,percent:after}:null;}
export function availableVideoHeights(info){const heights=info?.media?.heights;return Array.isArray(heights)?[...new Set(heights.filter(n=>Number.isSafeInteger(n)&&n>=144&&n<=16384))].sort((a,b)=>b-a):[];}
export function currentInspection(inspected,address){return inspected?.url===address.trim()?inspected.info:null;}
export const defaults={sponsor_mode:'off',sponsor_cats:'sponsor,selfpromo,interaction',name_template:'{title}',win_proxy:'',win_speed_kib:0,cover_audio:true,cover_video:false,music_names:true,site_rules:'[]',mode:'best_video',language:'en',palette:'obsidian',follow_system_mode:false,palette_dark:'obsidian',palette_light:'paper',win_close_action:'tray',win_tray:false,win_tray_confirmed:false,win_taskbar_progress:false,win_keep_awake:true,max_parallel:3,win_metered:true,app_update_check:true,auto_update:true,advanced:false,remember_last:false,last_kind:'VIDEO',last_height:0,last_audio_format:'m4a',last_audio_bitrate:0,remember_subtitles:false,last_subtitles:null};

export function engineUpdateMessage(update, translate){
  switch(update?.phase){
    case 'waiting_for_network':
      return ['waiting_connection','waiting_unmetered','network_cost_unknown','network_status_unknown'].includes(update.detail)
        ? translate(update.detail) : translate('waiting_connection');
    case 'checking': return translate('engineUpdateChecking');
    case 'up_to_date': return translate('engineUpdateCurrent');
    case 'waiting_for_engine': return translate('engineUpdateWaiting');
    case 'installing': return translate('engineUpdateInstalling');
    case 'updated': {
      const version=typeof update.detail==='string'&&/^\d{4}\.\d{1,2}\.\d{1,2}$/.test(update.detail)?update.detail:'';
      return [translate('engineUpdateDone'),version].filter(Boolean).join(' ');
    }
    case 'failed': return translate('engineUpdateFailed');
    default: return '';
  }
}
export const palettes={
  midnight:{dark:true,bg:'#0B0F14',surface:'#141A22',accent:'#4FD1C5',text:'#E7EBF1',onAccent:'#000000'},
  obsidian:{dark:true,bg:'#0D0D0F',surface:'#18181C',accent:'#E2B857',text:'#E7EBF1',onAccent:'#000000'},
  sunset:{dark:true,bg:'#150B20',surface:'#22122F',accent:'#FF6B9D',text:'#E7EBF1',onAccent:'#000000'},
  neon:{dark:true,bg:'#0A0B1F',surface:'#14173B',accent:'#B06CFF',text:'#E7EBF1',onAccent:'#000000'},
  paper:{dark:false,bg:'#F4F6F8',surface:'#FFFFFF',accent:'#0B7A71',text:'#14181F',onAccent:'#FFFFFF'},
  sky:{dark:false,bg:'#F0F5FF',surface:'#FFFFFF',accent:'#2A5FE0',text:'#14181F',onAccent:'#FFFFFF'},
};
export const REGISTRY=[
  {id:'session_import',page:'sessions',title:'importCookies',kind:'sessionImport',keywords:'cookies session import login account sesiones importar cuenta acceso'},
  {id:'site_credentials',page:'sessions',title:'sessionSiteKeys',kind:'sessionImport',keywords:'site api keys credential clave sitio credencial'},
  {id:'browser_session',page:'sessions',title:'sessionLogin',kind:'sessionImport',keywords:'window sign in browser sesión iniciar acceso ventana navegador'},
  {id:'profile_export',page:'backup',title:'backup',kind:'profileExport',keywords:'export exportar save guardar preferences preferencias json copia'},
  {id:'profile_import',page:'backup',title:'profileImportSettings',kind:'profileImport',keywords:'import importar restore restaurar json'},
  {id:'sponsor_mode',page:'downloads',group:'settingsSponsorGroup',title:'sponsorMode',help:'sponsorHelp',kind:'sponsorMode',advanced:true,keywords:'SponsorBlock sponsor remove mark segments patrocinio publicidad segmentos capitulos'},
  {id:'sponsor_cats',page:'downloads',group:'settingsSponsorGroup',title:'sponsorCategories',help:'sponsorCategoriesHelp',kind:'sponsorCategories',advanced:true,keywords:'SponsorBlock categories segments categorias segmentos intro outro'},
  {id:'name_template',page:'downloads',group:'settingsMediaFilesGroup',title:'globalFilename',help:'globalFilenameHelp',kind:'filename',advanced:true,keywords:'file names filename pattern template nombres archivos plantilla'},
  {id:'win_proxy',page:'network',group:'settingsConnectionGroup',title:'proxyAddress',help:'proxyHelp',kind:'proxy',keywords:'proxy network server red servidor conexion'},
  {id:'win_speed_kib',page:'network',group:'settingsConnectionGroup',title:'speedLimit',help:'speedLimitHelp',kind:'number',min:0,max:1048576,keywords:'speed limit bandwidth rate velocidad limite ancho banda transferencia'},
  {id:'music_names',page:'downloads',group:'settingsMediaFilesGroup',title:'musicNamesDefault',help:'musicDefaultsHelp',kind:'boolean',keywords:'music artist tags naming musica artista etiquetas nombre'},
  {id:'cover_audio',page:'downloads',group:'settingsMediaFilesGroup',title:'coverAudioDefault',help:'coverDefaultsHelp',kind:'boolean',keywords:'audio cover artwork music portada musica caratula'},
  {id:'cover_video',page:'downloads',group:'settingsMediaFilesGroup',title:'coverVideoDefault',help:'coverDefaultsHelp',kind:'boolean',keywords:'video cover thumbnail portada miniatura'},
  {id:'site_rules',page:'sites',title:'siteRules',kind:'siteRules',keywords:'site domain rules quality sitio dominio reglas calidad'},
  {id:'mode',page:'downloads',group:'settingsQualityGroup',title:'defaultDownload',help:'defaultDownloadHelp',kind:'downloadMode',keywords:'default quality mode predeterminada calidad video audio'},
  {id:'remember_last',page:'downloads',group:'settingsQualityGroup',title:'rememberLast',help:'rememberLastHelp',kind:'boolean',keywords:'remember last quality recordar ultima calidad predeterminada'},
  {id:'remember_subtitles',page:'downloads',group:'settingsMediaFilesGroup',title:'rememberSubtitles',help:'rememberSubtitlesHelp',kind:'boolean',advanced:true,keywords:'remember subtitle languages captions recordar subtítulos subtitulos idiomas pistas formato'},
  {id:'max_parallel',page:'network',group:'settingsQueueGroup',title:'maxParallel',kind:'number',min:1,max:8,keywords:'parallel simultaneous simultaneas cola'},
  {id:'win_metered',page:'network',group:'settingsConnectionGroup',title:'metered',help:'meteredHelp',kind:'boolean',keywords:'wifi data datos tarifa network'},
  {id:'win_keep_awake',page:'network',group:'settingsQueueGroup',title:'keepAwake',help:'keepAwakeHelp',kind:'boolean',keywords:'sleep awake power suspensión suspender energia descarga'},
  {id:'phone_receiver',page:'network',group:'settingsConnectionGroup',title:'phoneReceiver',kind:'phoneReceiver',keywords:'phone mobile smartphone receiver pair share android teléfono telefono móvil movil celular vincular compartir android'},
  {id:'palette',page:'appearance',group:'settingsColoursGroup',title:'palette',kind:'palette',keywords:'theme colors tema colores'},
  {id:'follow_system_mode',page:'appearance',group:'settingsColoursGroup',title:'followSystem',kind:'boolean',keywords:'dark light oscuro claro sistema'},
  {id:'win_taskbar_progress',page:'appearance',group:'settingsDesktopGroup',title:'taskbarProgress',help:'taskbarProgressHelp',kind:'boolean',keywords:'taskbar windows progress barra tareas progreso'},
  {id:'win_tray',page:'appearance',group:'settingsDesktopGroup',title:'windowsTray',help:'windowsTrayHelp',kind:'boolean',keywords:'tray notification area background bandeja segundo plano'},
  {id:'win_close_action',page:'appearance',group:'settingsDesktopGroup',title:'windowCloseAction',help:'windowCloseActionHelp',kind:'closeAction',keywords:'x close minimize cerrar minimizar bandeja barra tareas'},
  {id:'palette_dark',page:'appearance',group:'settingsColoursGroup',title:'darkPalette',kind:'darkPalette',keywords:'dark oscuro noche'},
  {id:'palette_light',page:'appearance',group:'settingsColoursGroup',title:'lightPalette',kind:'lightPalette',keywords:'light claro dia'},
  {id:'custom_palettes',page:'appearance',group:'settingsColoursGroup',title:'paletteLibrary',kind:'paletteEditor',keywords:'edit create customize own colors contrast editar crear propias personalizadas colores contraste'},
  {id:'language',page:'language',title:'language',kind:'language',keywords:'english spanish ingles espanol'},
  {id:'app_update_check',page:'updates',title:'notifyUpdates',help:'notifyUpdatesHelp',kind:'boolean',keywords:'avisos update actualizar'},
  {id:'auto_update',page:'updates',title:'engineAutoUpdate',help:'engineAutoUpdateHelp',kind:'boolean',keywords:'motor engine descarga download actualizar update'},
  {id:'donation',page:'about',title:'donation',kind:'donation',keywords:'support donate donation apoyar donar donación kebab buñuelo'},
];
export const sponsorCategories=['sponsor','selfpromo','interaction','intro','outro','preview','filler','music_offtopic'];
export const normalize=value=>value.toLocaleLowerCase('en').normalize('NFD').replace(/\p{Mn}/gu,'');
export function searchEntries(query,entries){const words=normalize(query).trim().split(/\s+/).filter(Boolean);if(!words.length)return [];return entries.map(entry=>{const title=normalize(entry.titles.join(' ')),all=title+' '+normalize(entry.keywords.join(' '));return {entry,matches:words.every(word=>all.includes(word)),score:words.every(word=>title.includes(word))?0:1};}).filter(item=>item.matches).sort((a,b)=>a.score-b.score).map(item=>item.entry);}
export function settingsRegistry(advanced=false){return REGISTRY.filter(item=>!item.advanced||advanced===true);}
export function settingsTabDestination(tabs,current,key){
  const index=tabs.indexOf(current);
  if(index===-1)return null;
  switch(key){
    case 'ArrowLeft':return tabs[(index+tabs.length-1)%tabs.length];
    case 'ArrowRight':return tabs[(index+1)%tabs.length];
    case 'Home':return tabs[0];
    case 'End':return tabs.at(-1);
    default:return null;
  }
}
export function settingsGroups(registry,page){
  const groups=new Map();
  for(const item of registry){
    if(item.page!==page)continue;
    if(!groups.has(item.group))groups.set(item.group,[]);
    groups.get(item.group).push(item);
  }
  return groups;
}
export function searchSettings(query,advanced=false){const registry=settingsRegistry(advanced);const entries=registry.map(item=>({id:item.id,titles:[en[item.title],es[item.title],en[item.page],es[item.page]],keywords:[item.keywords]}));return searchEntries(query,entries).map(entry=>registry.find(item=>item.id===entry.id));}
export const FEATURES=[
  ['downloads','featureDownload'],
  ['featureGalleryTitle','featureGallery'],
  ['featureProfilePhotosTitle','featureProfilePhotos'],
  ['featureZoomTitle','featureZoom'],
  ['following','featureFollowing'],
  ['sessions','featureCookieImport'],
  ['featureSafeExitTitle','featureSafeExit'],
  ['featureHistoryVisibilityTitle','featureHistoryVisibility'],
  ['featureHistoryFilesTitle','featureHistoryPath'],
  ['backup','featureProfiles'],
  ['paletteLibrary','featurePaletteEditor'],
  ['sponsorMode','featureSponsor'],
  ['globalFilename','featureGlobalFilename'],
  ['proxy','featureProxy'],
  ['speedLimit','featureSpeedLimit'],
  ['feedback','featureFeedback'],
  ['donation','featureDonation'],
  ['playlist','featurePlaylists'],
  ['groups','featureGroups'],
  ['subtitles','featureSubtitles'],
  ['featureChaptersTitle','featureChapters'],
  ['siteRules','featureSiteRules'],
  ['defaultDownload','featureDefaultQuality'],
  ['historySearch','featureHistorySearch'],
  ['featureNetworkRetryTitle','featureNetworkRetry'],
  ['metered','featureConnectionPolicy'],
  ['featureDuplicatesTitle','featureDuplicates'],
  ['rememberLast','featureRememberQuality'],
  ['filename','featureFilename'],
  ['featureMusicTitle','featureMusic'],
  ['coverImage','featureCover'],
  ['trim','featureTrim'],
  ['featureAudioTitle','featureAudioQuality'],
  ['convert','featureConversion'],
  ['phoneReceiver','featurePhoneReceiver'],
  ['slideshow','featureSlideshow'],
  ['featureIncomingTitle','featureIncoming'],
  ['featurePrivacyTitle','featurePrivacy'],
  ['engineAutoUpdate','featureEngineUpdates'],
  ['featureLocalAddressTitle','featureLocalAddressConsent'],
  ['taskbarProgress','featureTaskbarProgress'],
  ['windowsTray','featureWindowsTray'],
  ['keepAwake','featureKeepAwake'],
];
export function describeSettingsProfile(preview,t){
  const labels={downloads:'downloads',queue:'network',sites:'sites',advanced:'profileGroupAdvanced',appearance:'appearance',language:'language',updates:'updates',about:'about'};
  const details=[];
  for(const [group,label] of Object.entries(labels)){
    const count=preview.groups[group];
    if(count)details.push(t('profileChanges').replace('{section}',t(label)).replace('{count}',count));
  }
  const hasChanges=details.length>0;
  const hasRecords=preview.history>0||preview.follows>0;
  if(preview.palette_fallbacks)details.push(t('profilePaletteFallback'));
  if(preview.history||preview.follows||preview.history_omitted){
    details.push(t('profileOtherData').replace('{history}',preview.history).replace('{follows}',preview.follows).replace('{omitted}',preview.history_omitted));
  }
  if(preview.follow_items_omitted)details.push(t('profileImportOmittedFollows').replace('{count}',preview.follow_items_omitted));
  if(hasRecords)details.push(t('profileRestoreNextStart'));
  return {title:'profileReview',help:hasChanges?'profileReviewHelp':'profileNoChanges',details,
    confirm:hasChanges?'profileImportSettings':null,...(hasRecords?{alternate:'profileImportWithRecords'}:{})};
}
export function paletteCatalog(custom=[]){
  return {...palettes,...Object.fromEntries(custom.map(palette=>[palette.id,palette]))};
}
export function effectivePalette(settings,systemDark,catalog=palettes){
  const fallback=systemDark?'obsidian':'paper';
  if(!settings.follow_system_mode)return Object.hasOwn(catalog,settings.palette)?settings.palette:'obsidian';
  const id=systemDark?settings.palette_dark:settings.palette_light;
  return Object.hasOwn(catalog,id)&&catalog[id].dark===systemDark?id:fallback;
}
export function quality(kind,height,audioFormat,audioBitrate=audioFormat==='mp3'?192:0){return {kind,height:Number(height)||0,audio_format:audioFormat,audio_bitrate:audioBitrate};}
export function visibleRows(items,page,includeHidden=false){return items.filter(item=>page==='queue'?['queued','downloading','processing','paused'].includes(item.state):['done','failed','canceled'].includes(item.state)&&(includeHidden||item.history_hidden!==true));}
export function queueGroupRows(rows,items){
  const groups=new Map();
  for(const {group} of rows){
    if(group&&!groups.has(group.id))groups.set(group.id,{
      id:'group:'+group.id,title:group.title,counts:{active:0,waiting:0,done:0,ended:0},
    });
  }
  if(!groups.size)return rows;
  for(const item of items){
    const summary=groups.get(item.group?.id);
    if(!summary)continue;
    switch(item.state){
      case 'downloading':case 'processing':summary.counts.active++;break;
      case 'queued':case 'paused':summary.counts.waiting++;break;
      case 'done':summary.counts.done++;break;
      case 'canceled':case 'failed':summary.counts.ended++;break;
    }
  }
  const display=[];
  const emitted=new Set();
  for(const row of rows){
    const id=row.group?.id;
    if(id&&!emitted.has(id)){
      display.push(groups.get(id));
      emitted.add(id);
    }
    display.push(row);
  }
  return display;
}
export function rowWindow(length,scrollTop,rowHeight=88,viewport=600){const start=Math.max(0,Math.floor(scrollTop/rowHeight)-4);return {start,end:Math.min(length,start+Math.ceil(viewport/rowHeight)+8),top:start*rowHeight,total:length*rowHeight};}
export function remainingNotice(start,now){return Math.max(0,Math.min(20000,20000-(now-start)));}

// One column for tall windows (half a screen, a rotated monitor) and for narrow ones with height to spare.
export const STACKED_LAYOUT_QUERY='(orientation: portrait) and (max-width: 1200px), (max-width: 640px) and (min-height: 600px)';
// In one column the link field belongs to the queue. Elsewhere it stays only while it holds a link or is being edited.
// The download form belongs to the queue: no other section carries it.
export function showsLinkTools({page}){return page==='queue';}
// Open options would push the queue off a one-column window.
export function downloadOptionsStartOpen({stacked,page}){return !stacked&&page==='queue';}
