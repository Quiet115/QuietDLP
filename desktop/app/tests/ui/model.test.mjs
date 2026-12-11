import test from 'node:test';import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {normalize,searchEntries} from '../../ui/js/model.js';
import {incomingView,afterSubmittedLink} from '../../ui/js/model.js';
import {startupFailure} from '../../ui/js/model.js';
import {STACKED_LAYOUT_QUERY,showsLinkTools,downloadOptionsStartOpen} from '../../ui/js/model.js';
import {audioOptionsView} from '../../ui/js/model.js';
import {audioOptionsForMode,simpleAudioId,videoHeightForMode} from '../../ui/js/model.js';
import {videoHeightForChoices} from '../../ui/js/model.js';
import {trimRequest} from '../../ui/js/model.js';
import {processingRequest} from '../../ui/js/model.js';
import {rememberedSubtitleSelection,videoProcessingRequest} from '../../ui/js/model.js';
import {rowActions,rowStateText,createFollowSummary} from '../../ui/js/model.js';

test('history offers recycling only for a verified output and keeps unresolved moves visible',()=>{
  const saved={state:'done',progress:100,output:{created_by_app:true}};
  assert.ok(rowActions(saved).includes('recycle_output_file'));
  assert.ok(!rowActions({...saved,pending_publication:true}).includes('recycle_output_file'));
  assert.ok(!rowActions({...saved,job:{kind:'imported'}}).includes('recycle_output_file'));
  assert.deepEqual(rowActions({...saved,output:null,recycled_output:'recycled'}),['verify_restored_output','hide_history_entry']);
  assert.deepEqual(rowActions({...saved,recycled_output:'review'}),['hide_history_entry']);
  for(const strings of Object.values(languages)){
    const t=key=>strings[key];
    assert.match(rowStateText({...saved,recycled_output:'review'},t),new RegExp(strings.outputRecycleReviewStatus+'$'));
  }
});
import {paletteCatalog} from '../../ui/js/model.js';
import * as model from '../../ui/js/model.js';

test('a Windows drop only offers one complete web link to the media field', () => {
  const transfer = (values, types = Object.keys(values)) => ({
    types,
    getData(type) { return values[type] ?? ''; },
  });
  const original = 'https://example.invalid/video?name=A%2FB&start=15';
  assert.equal(model.droppedMediaLink(transfer({
    'text/uri-list': '# title\r\n' + original + '\r\n',
    'text/plain': 'Ignored display text',
  })), original);
  assert.equal(model.droppedMediaLink(transfer({'text/plain': '  ' + original + '  '})), original);
  for (const text of ['', 'file:///C:/fixture.mp4', 'https://name@example.invalid/watch',
    'javascript:alert(1)', 'https:example.invalid', 'https://example.invalid/a b',
    original + '\nhttps://example.invalid/other', 'https://example.invalid/' + 'x'.repeat(8192)]) {
    assert.equal(model.droppedMediaLink(transfer({'text/plain': text})), null, text.slice(0, 70));
  }
  assert.equal(model.droppedMediaLink(transfer({'text/plain': original}, ['Files', 'text/plain'])), null);
});

test('Windows allows the WebView to receive link drops in HTML', () => {
  const config = JSON.parse(readFileSync(new URL('../../src-tauri/tauri.conf.json', import.meta.url), 'utf8'));
  assert.equal(config.app.windows.find(window => window.label === 'main').dragDropEnabled, false);
});

test('pasting a link outside a text field offers it to the queue without intercepting text edits', () => {
  const url = 'https://example.invalid/video?start=15';
  const clipboardData = text => ({types:['text/plain'], getData:type=>type==='text/plain'?text:''});
  const paste = {target:{closest:()=>null},clipboardData:clipboardData(`  ${url}  `)};
  assert.equal(model.pastedMediaLink(paste),url);
  assert.equal(model.pastedMediaLink({...paste,defaultPrevented:true}),null);
  assert.equal(model.pastedMediaLink({...paste,target:{closest:()=>({tagName:'TEXTAREA'})}}),null);
  assert.equal(model.pastedMediaLink({...paste,clipboardData:clipboardData('ordinary text')}),null);
  assert.equal(model.pastedMediaLink({...paste,clipboardData:clipboardData(`${url}\n${url}/another`)}),null);
});

test('remembered subtitle choices require opt-in and keep only languages in the current inspection',()=>{
  const info={media:{subtitles:[{code:'es-419',auto:true},{code:'fr',auto:false}]}};
  const saved={mode:'mkv',codes:['es-419','en'],include_auto:false};
  const settings={remember_subtitles:true,last_subtitles:saved};
  assert.deepEqual(rememberedSubtitleSelection(info,{...settings,remember_subtitles:false}),{mode:'off',codes:[]});
  assert.deepEqual(rememberedSubtitleSelection({media:{subtitles:[]}},settings),{mode:'off',codes:[]});
  const overflow={media:{subtitles:[...Array.from({length:200},(_,index)=>({code:'q-'+index})),{code:'es-419'}]}};
  assert.deepEqual(rememberedSubtitleSelection(overflow,settings),{mode:'off',codes:[]});
  const selected=rememberedSubtitleSelection(info,settings);
  assert.deepEqual(selected,{mode:'mkv',codes:['es-419']});
  const inspected={url:'https://example.test/post',info};
  assert.deepEqual(videoProcessingRequest(true,'video',inspected,inspected.url,selected).subtitles,
    {mode:'mkv',codes:['es-419'],include_auto:true});
  const savedFile={...settings,last_subtitles:{...saved,mode:'file'}};
  const chosenFile=rememberedSubtitleSelection(info,savedFile);
  assert.deepEqual(videoProcessingRequest(true,'video',inspected,inspected.url,chosenFile).subtitles,
    {mode:'file',codes:['es-419'],include_auto:true});
});

test('imported history can be hidden or shown without exposing local file or retry actions',()=>{
  for(const state of ['done','failed','canceled']){
    const item={state,job:{kind:'imported'}};
    assert.deepEqual(rowActions(item),['hide_history_entry']);
    assert.deepEqual(rowActions({...item,history_hidden:true}),['show_history_entry']);
  }
});

test('followed new markers remain visible in queue and history status without losing progress or hidden state',()=>{
  for(const strings of Object.values(languages)){
    const t=key=>strings[key];
    assert.equal(rowStateText({state:'done',fresh:true,follow_id:'former',history_hidden:true},t),strings.done+' · '+strings.followNew+' · '+strings.historyEntryHidden);
    assert.equal(rowStateText({state:'queued',fresh:true,follow_id:'page',message:'waiting_connection'},t),strings.waitingConnectionShort+' · '+strings.followNew);
    assert.equal(rowStateText({state:'downloading',progress:42,fresh:true,follow_id:'page'},t),strings.downloading+' · 42% · '+strings.followNew);
    assert.equal(rowStateText({state:'done'},t),strings.done);
  }
});

test('a finished video with missing subtitles shows its warning in either language', () => {
  const warnings = {en: 'Missing subtitles', es: 'Faltan subtítulos'};
  for (const [language, strings] of Object.entries(languages)) {
    const t = key => strings[key];
    const item = {state: 'done', progress: 100, subtitles_missing: true};
    assert.equal(rowStateText(item, t), strings.done + ' · 100% · ' + warnings[language]);
    assert.equal(rowStateText({...item, subtitles_missing: false}, t), strings.done + ' · 100%');
    assert.equal(rowStateText({...item, state: 'failed', progress: 0}, t), strings.failed);
  }
});

test('follow navigation coalesces invalidations, keeps latest counts and exposes unavailable counts',async()=>{
  const waiting=[],values=[],errors=[];
  const tracker=createFollowSummary(()=>new Promise(resolve=>waiting.push(resolve)),value=>values.push(value),()=>errors.push(true));
  const first=tracker.refresh();tracker.refresh();tracker.refresh();assert.equal(waiting.length,1);
  waiting.shift()({value:{pages_with_new:2}});for(let n=0;n<6;n++)await Promise.resolve();assert.equal(waiting.length,1);
  waiting.shift()({value:{pages_with_new:1}});await first;assert.deepEqual(values,[2,1]);
  const failing=tracker.refresh();waiting.shift()({error:'follow_action_failed'});await failing;assert.equal(errors.length,1);
  const invalid=tracker.refresh();waiting.shift()({value:{pages_with_new:-1}});await invalid;assert.equal(errors.length,2);assert.deepEqual(values,[2,1]);
});
test('transfer limit is discoverable with its units, scope and disabled default',()=>{
  assert.equal(defaults.win_speed_kib,0);
  const item=REGISTRY.find(item=>item.id==='win_speed_kib');
  assert.equal(item.min,0);assert.equal(item.max,1048576);
  for(const strings of Object.values(languages)){
    assert.ok(strings[item.title]);assert.match(strings[item.help],/KiB\/s/);
    assert.ok(strings.featureSpeedLimit);assert.ok(strings.invalid_speed_limit);
  }
});
test('proxy settings disclose supported protocols, credentials and empty behavior',()=>{
  assert.equal(defaults.win_proxy,'');
  const item=REGISTRY.find(item=>item.id==='win_proxy');assert.equal(item.kind,'proxy');
  for(const strings of Object.values(languages)){
    assert.ok(strings[item.title]);assert.match(strings[item.help],/HTTP\/HTTPS/);
    assert.ok(strings.invalid_proxy);assert.ok(strings.featureProxy);assert.ok(strings.jobProxy);
  }
});
test('music preferences apply in both modes and unavailable cover or tags stay off',()=>{
  const audio={kind:'audio',audio_format:'mp3'},video={kind:'video',audio_format:'m4a'};
  assert.deepEqual(processingRequest(false,audio,true,true),{cover:true,music_tags:true});
  assert.deepEqual(processingRequest(true,audio,true,true),{cover:true,music_tags:true});
  assert.deepEqual(processingRequest(true,video,true,true),{cover:true,music_tags:false});
  assert.deepEqual(processingRequest(true,{...audio,audio_format:'wav'},true,true),{cover:false,music_tags:true});
  for(const key of ['musicNamesTags','musicTagsHelp','coverImage','coverHelp','coverWavUnavailable','featureMusic','featureCover','invalid_processing_options'])for(const strings of Object.values(languages))assert.ok(strings[key]);
});
test('trim requires an enabled Advanced choice and metadata for the unchanged link',()=>{
  const inspected={url:'https://example.test/one',info:{media:{duration:200}}};
  assert.deepEqual(trimRequest(true,true,'0:30','0:40',inspected,inspected.url),{start:'0:30',end:'0:40',duration:200});
  assert.equal(trimRequest(false,true,'1','2',inspected,inspected.url),null);
  assert.equal(trimRequest(true,false,'1','2',inspected,inspected.url),null);
  for(const metadata of [null,{...inspected,info:{media:{duration:0}}}])assert.throws(()=>trimRequest(true,true,'1','2',metadata,inspected.url),/trim_metadata_required/);
  assert.throws(()=>trimRequest(true,true,'1','2',inspected,'https://example.test/two'),/trim_metadata_required/);
  for(const key of ['trimEnabled','trimStart','trimEnd','trimHelp','invalid_trim_range','trim_metadata_required','featureTrim'])for(const strings of Object.values(languages))assert.ok(strings[key]);
});

test('inspection preserves a Simple level and Advanced never submits a hidden height',()=>{
  assert.equal(videoHeightForChoices('720',false,[480]),'720');
  assert.equal(videoHeightForChoices('480',false,[]),'480');
  assert.equal(videoHeightForChoices('720',true,[480]),'0');
  assert.equal(videoHeightForChoices('1080',true,[1080,720]),'1080');
  assert.equal(videoHeightForChoices('4320',true,[2160,1440,1080,720,480]),'0');
  assert.equal(videoHeightForChoices('0',true,[]),'0');
});

test('Simple quality offers three coherent levels and Advanced retains every explicit choice',()=>{
  const cases=JSON.parse(readFileSync(new URL('../../../spec/vectors/audio-options.json',import.meta.url),'utf8'));
  const tiers=[...new Set(cases.map(row=>row[2]))];
  const groups=audioOptionsView(tiers.map(tier=>[tier,cases.filter(row=>row[2]===tier).map(([format,bitrate,tier])=>({format,bitrate,tier}))]));
  assert.equal(audioOptionsForMode(groups,true),groups);
  const simple=audioOptionsForMode(groups,false).flatMap(group=>group.options);
  assert.deepEqual(simple.map(option=>option.id),['m4a:0','mp3:192','mp3:128']);
  assert.deepEqual(simple.map(option=>languages.en[option.labelKey]),['High','Medium','Low']);
  for(const option of simple)for(const strings of Object.values(languages)){assert.ok(strings[option.labelKey]);assert.ok(strings[option.hintKey]);}
  for(const group of groups)for(const option of group.options){
    assert.equal(simpleAudioId(option),group.tier==='small'?'mp3:128':group.tier==='standard'?'mp3:192':'m4a:0');
  }
  assert.equal(simpleAudioId(null),'m4a:0');
  const levels=JSON.parse(readFileSync(new URL('../../../spec/vectors/selection.json',import.meta.url),'utf8')).levels;
  const expected={high:'0',medium:'720',low:'480'};
  for(const [height,level]of levels){assert.equal(videoHeightForMode(String(height),false),expected[level]);assert.equal(videoHeightForMode(String(height),true),String(height));}
});

test('all eleven native audio choices keep rates groups and translated descriptions',()=>{
  const cases=JSON.parse(readFileSync(new URL('../../../spec/vectors/audio-options.json',import.meta.url),'utf8'));
  const tiers=[...new Set(cases.map(row=>row[2]))];
  const native=tiers.map(tier=>[tier,cases.filter(row=>row[2]===tier).map(([format,bitrate,tier])=>({format,bitrate,tier}))]);
  const view=audioOptionsView(native),choices=view.flatMap(group=>group.options);
  assert.deepEqual(view.map(group=>group.tier),tiers);
  assert.equal(choices.length,11);
  assert.equal(new Set(choices.map(option=>option.id)).size,11);
  for(const strings of Object.values(languages))assert.equal(new Set(choices.map(option=>strings[option.labelKey])).size,11);
  for(const [index,choice]of choices.entries()){
    const [format,bitrate,,label,hint]=cases[index];
    assert.equal(languages.en[choice.labelKey],label);assert.equal(languages.en[choice.hintKey],hint);
    assert.equal(languages.en['audioTier_'+cases[index][2]].length>0,true);
    for(const strings of Object.values(languages)){assert.ok(strings[choice.labelKey]);assert.ok(strings[choice.hintKey]);}
    assert.deepEqual(quality('audio',0,choice.format,choice.bitrate),{kind:'audio',height:0,audio_format:format,audio_bitrate:bitrate});
  }
  assert.deepEqual(audioOptionsView(null),[]);
  assert.deepEqual(audioOptionsView([['unknown',[]],['high',[{format:'invalid',bitrate:1,tier:'high'}]]]),[]);
});

test('startup failure accepts only known keys and never exposes stored content',()=>{
  assert.equal(startupFailure({startupError:'startup_data_newer'}),'startup_data_newer');
  assert.equal(startupFailure({startupError:'startup_data_unavailable'}),'startup_data_unavailable');
  for(const value of ['synthetic private content',{},null,3])assert.equal(startupFailure({startupError:value}),'startup_data_unavailable');
  for(const value of [{items:[]},null,undefined])assert.equal(startupFailure(value),null);
  for(const key of ['startup_data_newer','startup_data_unavailable','startupBlocked','startupRecovery'])for(const strings of Object.values(languages))assert.ok(strings[key]);
});
test('conversions stay in the active queue and announce processing progress',()=>{const before={id:'convert',title:'Synthetic',state:'processing',progress:1},after={...before,progress:26};assert.deepEqual(visibleRows([before],'queue'),[before]);assert.deepEqual(visibleRows([before],'history'),[]);assert.deepEqual(downloadAnnouncement(before,after),{title:'Synthetic',percent:25});});
test('incoming snapshots preserve a typed draft and pending links until a successful submission',()=>{const current={link:'',pending:[],sequence:-1,error:null},batch={urls:['https://example.test/a','https://example.test/b'],error:null,sequence:1};const initial=incomingView(current,batch);assert.equal(initial.link,batch.urls[0]);assert.deepEqual(initial.pending,batch.urls);assert.equal(incomingView({...initial,link:'https://typed.test/'},batch).link,'https://typed.test/');assert.equal(afterSubmittedLink('https://typed.test/','https://example.test/a'),'https://typed.test/');assert.equal(afterSubmittedLink(' https://example.test/a ','https://example.test/a'),'');assert.equal(incomingView(current,{urls:[],error:'incoming_links_limit',sequence:2}).error,'incoming_links_limit');assert.deepEqual(batch.urls,['https://example.test/a','https://example.test/b']);});
test('an older incoming response cannot restore an acknowledged link',()=>{const current={link:'https://example.test/b',pending:['https://example.test/b'],error:null,sequence:3};assert.equal(incomingView(current,{urls:['https://example.test/a','https://example.test/b'],sequence:2}),current);});
test('native and interface search share Kotlin vectors and preserve spacing marks',()=>{const fixture=JSON.parse(readFileSync(new URL('../../../spec/vectors/settings-search.json',import.meta.url),'utf8'));for(const [query,expected]of fixture.queries)assert.deepEqual(searchEntries(query,fixture.entries).map(entry=>entry.id),expected);assert.deepEqual(searchEntries('battery',fixture.ranking).map(entry=>entry.id),['b','a']);assert.deepEqual(searchEntries('wi-fi',fixture.tabs).map(entry=>entry.id),['queue-wifi','follow-wifi']);for(const [input,expected]of fixture.normalize)assert.equal(normalize(input),expected);});
import {availableVideoHeights,currentInspection} from '../../ui/js/model.js';
import {mergeDownloadChange,downloadAnnouncement} from '../../ui/js/model.js';
import {applyQueueSnapshot,applyQueueChange} from '../../ui/js/model.js';
test('a stale snapshot cannot replace a newer terminal state',()=>{const current={sequence:5,items:[{id:'a',state:'done'}]};assert.equal(applyQueueSnapshot(current,{sequence:3,items:[{id:'a',state:'downloading'}]}),current);const next=applyQueueSnapshot(current,{queueSequence:7,items:[{id:'a',state:'paused'}]});assert.equal(next.sequence,7);assert.equal(next.items[0].state,'paused');});
test('missing queue events request a snapshot and duplicates cannot regress rows',()=>{const current={sequence:5,items:[{id:'a',state:'paused'}]};const gap=applyQueueChange(current,{sequence:7,item:{id:'a',state:'done'}});assert.ok(gap.needsRefresh);assert.equal(gap.items,current.items);const next=applyQueueChange(current,{sequence:6,item:{id:'a',state:'done'}});assert.equal(next.sequence,6);assert.equal(next.items[0].state,'done');assert.equal(applyQueueChange(next,{sequence:5,item:{id:'a',state:'downloading'}}),next);});

test('queue and history converge after repeated missed and delayed events',()=>{
  const source=new Map();
  let view={sequence:0,items:[],needsRefresh:false};
  let seed=0x51444c50;
  let previousEvent;
  let missed=0;
  const states=['queued','downloading','paused','canceled','done','failed'];
  for(let sequence=1;sequence<=120;sequence++){
    seed^=seed<<13;
    seed^=seed>>>17;
    seed^=seed<<5;
    const id=String((seed>>>0)%12);
    const state=states[(seed>>>16)%states.length];
    const item={id,state,history_hidden:state==='done'&&Boolean(seed&1)};
    const change={sequence,item};
    source.set(id,item);
    if(sequence%5===0){
      missed++;
      continue;
    }
    const oldView=view;
    view=applyQueueChange(view,change);
    if(previousEvent){
      assert.equal(applyQueueChange(view,previousEvent),view, 'a delayed event changed the visible rows');
    }
    if(view.needsRefresh){
      assert.equal(view.items,oldView.items);
      view=applyQueueSnapshot(view,{sequence,items:[...source.values()]});
    }
    assert.equal(view.sequence,sequence);
    assert.equal(view.needsRefresh,false);
    for(const page of ['queue','history']){
      const expected=visibleRows([...source.values()],page).map(row=>row.id).sort();
      const actual=visibleRows(view.items,page).map(row=>row.id).sort();
      assert.deepEqual(actual,expected);
    }
    assert.equal(new Set(view.items.map(row=>row.id)).size,view.items.length);
    previousEvent=change;
  }
  assert.equal(missed,24);
  view=applyQueueSnapshot(view,{sequence:120,items:[...source.values()]});
  assert.deepEqual(view,{sequence:120,items:[...source.values()],needsRefresh:false});
});
test('one item event preserves history order without mutating the previous snapshot',()=>{const old=[{id:'a',progress:1},{id:'b',progress:2}];const next=mergeDownloadChange(old,{id:'b',progress:25});assert.deepEqual(next,[old[0],{id:'b',progress:25}]);assert.equal(old[1].progress,2);assert.deepEqual(mergeDownloadChange(next,{id:'c',progress:0}).map(x=>x.id),['c','a','b']);assert.equal(mergeDownloadChange(old,null),old);});
test('progress announcements occur only at new milestones and wait for completion at one hundred',()=>{const item=n=>({id:'a',title:'A',state:'downloading',progress:n});assert.deepEqual(downloadAnnouncement(item(1),item(26)),{title:'A',percent:25});assert.equal(downloadAnnouncement(item(26),item(49)),null);assert.deepEqual(downloadAnnouncement(item(49),item(51)),{title:'A',percent:50});assert.equal(downloadAnnouncement(item(90),item(100)),null);assert.equal(downloadAnnouncement(item(25),item(NaN)),null);});
test('terminal and pause announcements are emitted once per transition',()=>{const before={id:'a',title:'A',state:'downloading',progress:90};for(const state of ['done','failed','canceled','paused']){const after={...before,state};assert.deepEqual(downloadAnnouncement(before,after),{title:'A',state});assert.equal(downloadAnnouncement(after,after),null);}assert.deepEqual(downloadAnnouncement(null,{id:'a',title:'A',state:'queued'}),{title:'A',state:'queued'});});
test('inspected heights are bounded unique and descending',()=>{assert.deepEqual(availableVideoHeights({media:{heights:[720,1080,720,0,-1,Infinity,'2160',999999]}}),[1080,720]);assert.deepEqual(availableVideoHeights(null),[]);});
test('editing the link cannot reuse an old inspection result',()=>{const inspected={url:'https://example.test/one',info:{media:{title:'One'}}};assert.equal(currentInspection(inspected,' https://example.test/one '),inspected.info);assert.equal(currentInspection(inspected,'https://example.test/two'),null);assert.equal(currentInspection(null,''),null);});
test('backend error keys are understandable in both languages',()=>{const {friendlyKeys}=JSON.parse(readFileSync(new URL('../../../spec/vectors/errors.json',import.meta.url),'utf8'));for(const key of friendlyKeys){assert.ok(languages.en[key]);assert.ok(languages.es[key]);}});
import {languages,REGISTRY,FEATURES,defaults,searchSettings,settingsGroups,settingsRegistry,settingsTabDestination,effectivePalette,quality,rowWindow,remainingNotice,visibleRows,queueGroupRows,palettes,describeSettingsProfile} from '../../ui/js/model.js';
test('every visible resource key exists in both languages',()=>{assert.deepEqual(Object.keys(languages.en).sort(),Object.keys(languages.es).sort());});
test('each feature has a unique title and a brief description in both languages',()=>{
  for(const resources of Object.values(languages)){
    const titles=new Set();
    for(const [titleKey,descriptionKey] of FEATURES){
      const title=resources[titleKey];
      const description=resources[descriptionKey];
      assert.ok(title?.trim(),titleKey);
      assert.ok(description?.trim(),descriptionKey);
      assert.ok(description.length<=210,descriptionKey);
      assert.notEqual(title,description);
      assert.ok(!titles.has(title),title);
      titles.add(title);
    }
  }
});
test('translated messages retain the same substitution fields',()=>{const fields=text=>[...text.matchAll(/\{([a-zA-Z][a-zA-Z0-9_]*)\}/g)].map(match=>match[1]).sort();for(const key of Object.keys(languages.en))assert.deepEqual(fields(languages.en[key]),fields(languages.es[key]),key);});
test('one registry has unique ids, valid tabs and translated labels',()=>{assert.equal(new Set(REGISTRY.map(x=>x.id)).size,REGISTRY.length);for(const x of REGISTRY){assert.ok(languages.en[x.title]);assert.ok(languages.es[x.page]);}});
test('the donation action is searchable in About in both languages and modes',()=>{
  assert.equal(languages.es.donation,'Invítame un buñuelo');
  assert.equal(languages.en.donation,'Buy me a kebab');
  for(const advanced of [false,true]){
    for(const query of ['buy me a kebab','invitame un buñuelo','kebab','buñuelo','donacion']){
      const [result]=searchSettings(query,advanced);
      assert.equal(result?.id,'donation');
      assert.equal(result?.page,'about');
      assert.equal(result?.kind,'donation');
    }
  }
  assert.ok(FEATURES.some(([title])=>title==='donation'));
});
test('horizontal settings tab navigation moves, wraps and leaves unrelated keys alone',()=>{
  const tabs=['downloads','network','appearance','about'];
  assert.equal(settingsTabDestination(tabs,'network','ArrowRight'),'appearance');
  assert.equal(settingsTabDestination(tabs,'network','ArrowLeft'),'downloads');
  assert.equal(settingsTabDestination(tabs,'about','ArrowRight'),'downloads');
  assert.equal(settingsTabDestination(tabs,'downloads','ArrowLeft'),'about');
  assert.equal(settingsTabDestination(tabs,'appearance','Home'),'downloads');
  assert.equal(settingsTabDestination(tabs,'network','End'),'about');
  for(const key of ['ArrowDown','Tab','Enter','Escape'])assert.equal(settingsTabDestination(tabs,'network',key),null);
  assert.equal(settingsTabDestination(tabs,'missing','ArrowRight'),null);
});
test('settings groups keep every visible setting exactly once in each mode',()=>{
  for(const advanced of [false,true]){
    const registry=settingsRegistry(advanced);
    for(const page of new Set(REGISTRY.map(item=>item.page))){
      const groups=settingsGroups(registry,page);
      const actual=[...groups.values()].flat().map(item=>item.id);
      const expected=registry.filter(item=>item.page===page).map(item=>item.id);
      assert.deepEqual(actual.sort(),expected.sort(),page);
      for(const title of groups.keys()){
        if(title===undefined)continue;
        assert.ok(languages.en[title]?.trim(),title);
        assert.ok(languages.es[title]?.trim(),title);
      }
      if(['downloads','network','appearance'].includes(page)){
        assert.ok(groups.size>=2,page);
        assert.ok(!groups.has(undefined),page);
      }
    }
    const downloads=settingsGroups(registry,'downloads');
    assert.deepEqual(downloads.get('settingsQualityGroup').map(item=>item.id),['mode','remember_last']);
    assert.equal(downloads.has('settingsSponsorGroup'),advanced);
  }
});
test('real registry searches English, Spanish and accents',()=>{assert.ok(searchSettings('IDIOMA').some(x=>x.id==='language'));assert.ok(searchSettings('simultáneas').some(x=>x.id==='max_parallel'));assert.ok(searchSettings('theme').some(x=>x.id==='palette'));assert.equal(searchSettings('unfindable-fixture').length,0);});
test('the update notification setting describes the startup notice in both languages',()=>{
  const groups=settingsGroups(settingsRegistry(false),'updates');
  const notice=[...groups.values()].flat().find(item=>item.id==='app_update_check');
  assert.equal(languages.en[notice?.help],'Shows a notice at startup when a new version is available.');
  assert.equal(languages.es[notice?.help],'Muestra un aviso al iniciar QuietDLP si hay una versión nueva.');
});
test('settings profile is discoverable by its visible title in English and Spanish',()=>{
  for(const advanced of [false,true]){
    for(const query of ['perfil','profile','EXPORTAR','export']){
      const selected=searchSettings(query,advanced).find(item=>item.id==='profile_export');
      assert.equal(selected?.page,'backup');
      assert.equal(selected?.kind,'profileExport');
      for(const language of ['en','es'])assert.equal(languages[language][selected.title],languages[language].backup);
    }
  }
});
test('profile import search targets its own action in either language and mode',()=>{
  for(const advanced of [false,true]){
    for(const query of ['import settings','importar ajustes','restaurar']){
      const [selected]=searchSettings(query,advanced);
      assert.equal(selected?.id,'profile_import');
      assert.equal(selected?.page,'backup');
      assert.equal(selected?.title,'profileImportSettings');
    }
  }
});
test('taskbar progress is optional and searchable in both languages',()=>{
  assert.equal(defaults.win_taskbar_progress,false);
  for(const query of [' taskbar ','barra de tareas']){
    const entry=searchSettings(query).find(item=>item.id==='win_taskbar_progress');
    assert.equal(entry?.page,'appearance');
    assert.equal(entry?.kind,'boolean');
    for(const strings of Object.values(languages)){
      assert.ok(strings[entry.title]);
      assert.ok(strings[entry.help]);
    }
  }
});
test('the X action keeps the tray default and can be found in either mode',()=>{
  assert.equal(defaults.win_close_action,'tray');
  for(const advanced of [false,true]){
    for(const query of ['when you click x','al pulsar la x','minimizar']){
      const entry=searchSettings(query,advanced).find(item=>item.id==='win_close_action');
      assert.equal(entry?.page,'appearance');
      assert.equal(entry?.kind,'closeAction');
    }
  }
  for(const strings of Object.values(languages)){
    for(const key of ['windowCloseExit','windowCloseMinimize','windowCloseTray'])assert.ok(strings[key]);
  }
});
test('sleep prevention is enabled by default and searchable in both languages',()=>{
  assert.equal(defaults.win_keep_awake,true);
  for(const query of ['sleep','suspension']){
    const entry=searchSettings(query).find(item=>item.id==='win_keep_awake');
    assert.equal(entry?.page,'network');
    assert.equal(entry?.kind,'boolean');
  }
});
test('profile review describes changed settings and counts other content without applying it',()=>{
  for(const strings of Object.values(languages)){
    const translate=key=>strings[key];
    const profile={groups:{appearance:2},history:31,follows:47,history_omitted:59};
    const changes=describeSettingsProfile(profile,translate);
    assert.equal(changes.confirm,'profileImportSettings');
    assert.match(changes.details[0],new RegExp(strings.appearance+'.*2'));
    assert.match(changes.details[1],/31.*47.*59/);
    const unchanged=describeSettingsProfile({...profile,groups:{}},translate);
    assert.equal(unchanged.confirm,null);
    assert.equal(unchanged.details.length,2);
    assert.equal(unchanged.alternate,'profileImportWithRecords');
    assert.ok(unchanged.details.includes(strings.profileRestoreNextStart));
    const settingsOnly=describeSettingsProfile({...profile,history:0,follows:0},translate);
    assert.equal(settingsOnly.alternate,undefined);
    const withFallback=describeSettingsProfile({...profile,palette_fallbacks:2},translate);
    assert.ok(withFallback.details.includes(strings.profilePaletteFallback));
    const withFollowOmissions=describeSettingsProfile({...profile,follow_items_omitted:71},translate);
    assert.ok(withFollowOmissions.details.some(line=>line.includes('71')));
    assert.equal(withFollowOmissions.alternate,'profileImportWithRecords');
  }
});
test('theme follows validated system pair',()=>{assert.equal(effectivePalette({...defaults,follow_system_mode:true},true),'obsidian');assert.equal(effectivePalette({...defaults,follow_system_mode:true},false),'paper');assert.equal(effectivePalette({...defaults,follow_system_mode:true,palette_dark:'paper'},true),'obsidian');});
test('personal palettes apply manually or with matching system mode',()=>{
  const catalog=paletteCatalog([{id:'night',name:'My night',dark:true},{id:'day',name:'My day',dark:false}]);
  assert.equal(effectivePalette({...defaults,palette:'night'},false,catalog),'night');
  const following={...defaults,follow_system_mode:true,palette_dark:'night',palette_light:'day'};
  assert.equal(effectivePalette(following,true,catalog),'night');
  assert.equal(effectivePalette(following,false,catalog),'day');
  assert.equal(effectivePalette({...following,palette_light:'night'},false,catalog),'paper');
  assert.equal(effectivePalette({...defaults,palette:'toString'},false,catalog),'obsidian');
});
test('frontend fallback defaults match the persisted settings contract',()=>{const fixture=JSON.parse(readFileSync(new URL('../../../spec/vectors/settings.json',import.meta.url),'utf8'));assert.deepEqual(defaults,fixture.defaults);});
test('root notice never restarts from a render or passes twenty seconds',()=>{assert.equal(remainingNotice(100,7100),13000);assert.equal(remainingNotice(100,30000),0);});
test('large histories render only the visible window',()=>{const view=rowWindow(5000,88000);assert.equal(view.start,996);assert.ok(view.end-view.start<30);assert.equal(view.total,440000);});
test('a queue group summary counts its members once without reordering any tasks',()=>{
  const group={id:'trip',title:'Synthetic trip'};
  const other={id:'finished',title:'Already finished'};
  const paused={id:'one',state:'paused',group},loose={id:'loose',state:'queued'};
  const downloading={id:'two',state:'downloading',group};
  const items=[paused,loose,downloading,{id:'three',state:'done',group},{id:'four',state:'canceled',group},{id:'five',state:'done',group:other}];
  const rows=queueGroupRows(visibleRows(items,'queue'),items);
  assert.deepEqual(rows.map(row=>row.id),['group:trip','one','loose','two']);
  assert.deepEqual(rows[0].counts,{active:1,waiting:1,done:1,ended:1});
  assert.equal(rows[0].title,'Synthetic trip');
  assert.equal(rows[1],paused);
  assert.deepEqual(queueGroupRows([loose],items),[loose]);
});
test('typed quality retains audio format and chosen height',()=>{assert.deepEqual(quality('audio',720,'mp3'),{kind:'audio',height:720,audio_format:'mp3',audio_bitrate:192});});
test('queue and history presentation are separate',()=>{const items=[{state:'queued'},{state:'done'},{state:'paused'},{state:'failed'}];assert.equal(visibleRows(items,'queue').length,2);assert.equal(visibleRows(items,'history').length,2);});
test('all theme body colors exceed seven to one contrast',()=>{const lum=hex=>{const c=hex.slice(1).match(/../g).map(x=>parseInt(x,16)/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);return c[0]*.2126+c[1]*.7152+c[2]*.0722;};for(const p of Object.values(palettes)){const a=lum(p.text),b=lum(p.surface);assert.ok((Math.max(a,b)+.05)/(Math.min(a,b)+.05)>=7);}});
test('field outlines and focus contrast against both backgrounds in every built-in palette',()=>{
  const css=readFileSync(new URL('../../ui/css/app.css',import.meta.url),'utf8');
  const outline=/--field-line:\s*color-mix\(in srgb,\s*var\(--text\) (\d+)%,\s*var\(--surface\)\)/.exec(css);
  assert.ok(outline,'Separate field outlines from decorative separators');
  assert.match(css,/:is\(input:not\(\[type=checkbox\]\),\s*select,\s*textarea\)\s*\{\s*border-color:\s*var\(--field-line\)/);
  const textWeight=Number(outline[1])/100;
  const rgb=hex=>hex.slice(1).match(/../g).map(channel=>parseInt(channel,16)/255);
  const luminance=channels=>{
    const [r,g,b]=channels.map(channel=>channel<=.04045?channel/12.92:((channel+.055)/1.055)**2.4);
    return r*.2126+g*.7152+b*.0722;
  };
  const contrast=(a,b)=>(Math.max(a,b)+.05)/(Math.min(a,b)+.05);
  for(const [name,palette] of Object.entries(palettes)){
    const surface=rgb(palette.surface);
    const outlineColor=rgb(palette.text).map((channel,i)=>channel*textWeight+surface[i]*(1-textWeight));
    for(const background of [surface,rgb(palette.bg)]){
      assert.ok(contrast(luminance(outlineColor),luminance(background))>=3,`${name} field outline`);
      assert.ok(contrast(luminance(rgb(palette.accent)),luminance(background))>=4.5,`${name} accent text and focus`);
    }
  }
});
test('only the queue carries the download form, in both layouts',()=>{
  assert.equal(showsLinkTools({page:'queue'}),true);
  for(const page of ['history','groups','convert','following','settings'])assert.equal(showsLinkTools({page}),false);
  assert.equal(downloadOptionsStartOpen({stacked:false,page:'queue'}),true);
  assert.equal(downloadOptionsStartOpen({stacked:true,page:'queue'}),false);
  assert.equal(downloadOptionsStartOpen({stacked:false,page:'history'}),false);
});
test('the window can be narrowed to the width where the one column starts',()=>{
  const config=JSON.parse(readFileSync(new URL('../../src-tauri/tauri.conf.json',import.meta.url),'utf8'));
  const [main]=config.app.windows;
  assert.ok(main.minWidth<=640);
  assert.ok(STACKED_LAYOUT_QUERY.includes('(orientation: portrait)'));
  assert.ok(STACKED_LAYOUT_QUERY.includes('(max-width: 640px)'));
});

