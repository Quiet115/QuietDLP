import test from 'node:test';
import assert from 'node:assert/strict';
import {copyVerifiedOutputPath,createJobDetails} from '../../ui/js/job-details.js';
import {groupActions,languages} from '../../ui/js/model.js';

// Structural controller tests. This is not a browser, layout or native focus test.
class Node {
  constructor(tag,attributes={},children=[]){this.tag=tag;this.attributes=attributes;this.children=children;this.handlers={};this.textContent=attributes.text??'';this.disabled=false;}
  setAttribute(key,value){this.attributes[key]=value;}
  replaceChildren(...nodes){this.children=nodes;}
  contains(node){return this.children.includes(node);}
  addEventListener(name,handler){this.handlers[name]=handler;}
  showModal(){this.open=true;}
  close(){this.open=false;this.handlers.close?.();}
  focus(){this.focused=true;}
  remove(){this.removed=true;}
}
function fixture(language='en',perform=null){
  let item={id:'one',title:'Synthetic title',state:'processing',progress:20,job:{kind:'conversion'},message:null};
  const dialogs=[],calls=[],focus=[];
  const el=(...args)=>new Node(...args);
  const button=(text,click,attrs={})=>{const node=el('button',{text,...attrs});node.click=click;return node;};
  const controller=createJobDetails({el,button,t:key=>languages[language][key],getItem:id=>id===item.id?item:null,getGroupActions:id=>groupActions([item],id),
    runAction:async(key,current)=>{calls.push([key,current.id]);return perform?await perform():null;},append:node=>dialogs.push(node),returnFocus:id=>focus.push(id)});
  return {controller,dialogs,calls,focus,set:value=>{item=value;},get:()=>item};
}

test('an open details dialog announces progress only for its own task',()=>{
  const f=fixture('es');
  assert.equal(f.controller.announce('one','Descarga de prueba: 25%'),false);
  f.controller.open('one');
  const dialog=f.dialogs[0];
  const live=dialog.children.find(node=>node.attributes.role==='status'&&node.attributes.class==='sr-only');
  assert.ok(live);
  assert.equal(live.attributes['aria-atomic'],'true');
  assert.equal(f.controller.announce('other','Otra descarga: 75%'),false);
  assert.equal(live.textContent,'');
  assert.equal(f.controller.announce('one','Descarga de prueba: 25%'),true);
  assert.equal(live.textContent,'Descarga de prueba: 25%');
  f.controller.close();
  assert.equal(f.controller.announce('one','Descarga de prueba: 50%'),false);
});

test('details keep a followed new marker until a confirmed queue update clears it',()=>{
  const f=fixture('es');f.set({...f.get(),state:'done',progress:0,fresh:true,follow_id:'former-page'});f.controller.open('one');
  assert.equal(f.dialogs[0].children[2].textContent,languages.es.done+' · '+languages.es.followNew);
  f.set({...f.get(),fresh:false});f.controller.update();assert.equal(f.dialogs[0].children[2].textContent,languages.es.done);
});
test('details identify requested embedded languages and chapters in both languages',()=>{
  for(const language of ['en','es']){
    const f=fixture(language);f.set({...f.get(),processing:{proxy:'http://proxy.example:8080/',speed_kib:64,embed_chapters:true,subtitles:{codes:['es-419','en'],mode:'mkv',include_auto:false}}});
    f.controller.open('one');
    assert.equal(f.dialogs[0].children[8].textContent,languages[language].jobProxy+' · '+languages[language].jobSpeedLimit.replace('{limit}',64)+' · '+languages[language].embedChapters+' · '+languages[language].subtitleSummary.replace('{codes}','es-419, en').replace('{container}','MKV'));
    assert.ok(!f.dialogs[0].children[8].textContent.includes('proxy.example'));
  }
});
test('group membership shows its full descriptive name and original position',()=>{
  const f=fixture('es');f.set({...f.get(),group:{id:'synthetic',title:'Música y vídeo',index:2}});f.controller.open('one');
  assert.equal(f.dialogs[0].children[10].textContent,languages.es.groupSummary.replace('{title}','Música y vídeo').replace('{index}',3));
});

test('only Advanced offers a slideshow from a completely saved photo gallery',()=>{
  const group={id:'gallery'};
  const photo={state:'done',job:{kind:'photo'},output:{created_by_app:true},group};
  const gallery=[photo,{...photo}];
  assert.deepEqual(groupActions(gallery,group.id,true),['slideshowFromGallery']);
  assert.deepEqual(groupActions(gallery,group.id,false),[]);
  assert.deepEqual(groupActions([photo,{...photo,job:{kind:'imported'}}],group.id,true),[]);
  assert.equal(groupActions([photo,{...photo,state:'failed',output:null}],group.id,true).includes('slideshowFromGallery'),false);
});

test('optional original audio does not block a completed gallery slideshow',()=>{
  const group={id:'gallery'};
  const url='https://example.test/post';
  const photo={url,state:'done',job:{kind:'photo'},output:{created_by_app:true},group};
  const audio={url,state:'failed',job:{kind:'download'},quality:{kind:'audio',audio_format:'best',audio_bitrate:0},group};
  assert.ok(groupActions([photo,audio],group.id,true).includes('slideshowFromGallery'));
  assert.ok(!groupActions([photo,{...audio,url:'https://example.test/another'}],group.id,true).includes('slideshowFromGallery'));
  assert.ok(!groupActions([audio],group.id,true).includes('slideshowFromGallery'));
});

test('details offer group actions only for eligible members and revoke a stale group button',async()=>{
  const f=fixture('es');
  f.set({...f.get(),state:'paused',job:{kind:'download'},group:{id:'group-a',title:'Original',index:0}});
  f.controller.open('one');
  const actions=f.dialogs[0].children[5];
  const old=actions.children.find(node=>node.attributes['data-action']==='resume_group');
  assert.equal(old.textContent,languages.es.resume_group);
  assert.ok(actions.children.some(node=>node.attributes['data-action']==='cancel_group'));
  f.set({...f.get(),group:{id:'group-b',title:'Different',index:0}});
  f.controller.update();
  await old.click();
  assert.deepEqual(f.calls,[]);
  await actions.children.find(node=>node.attributes['data-action']==='resume_group').click();
  assert.deepEqual(f.calls,[['resume_group','one']]);
  f.set({...f.get(),state:'canceled'});
  f.controller.update();
  assert.ok(!actions.children.some(node=>node.attributes['data-action'].endsWith('_group')));
});

test('finished history details support hiding and restoring while preserving the row and files',async()=>{
  let f;f=fixture('es',async()=>{f.set({...f.get(),history_hidden:!f.get().history_hidden});return null;});
  f.set({...f.get(),state:'done',job:{kind:'download'},output:{path:'synthetic-output'}});
  f.controller.open('one');const dialog=f.dialogs[0];
  assert.equal(dialog.children[11].textContent,languages.es.historyVisibilityHelp);
  assert.equal(dialog.children[11].hidden,false);
  assert.deepEqual(dialog.children[5].children.map(node=>node.attributes['data-action']),['hide_history_entry']);
  await dialog.children[5].children[0].click();assert.equal(f.get().history_hidden,true);
  assert.deepEqual(dialog.children[5].children.map(node=>node.attributes['data-action']),['show_history_entry']);
  await dialog.children[5].children[0].click();assert.equal(f.get().history_hidden,false);
  assert.equal(f.get().output.path,'synthetic-output');assert.equal(dialog.removed,undefined);
});

test('file actions are offered for an app-owned completed output in both languages',async()=>{
  for(const language of ['en','es']){
    const f=fixture(language,async()=>({notice:'outputPathCopied'}));
    f.set({...f.get(),state:'done',output:{created_by_app:true,path:'synthetic-output'}});
    f.controller.open('one');
    const dialog=f.dialogs[0];
    const copy=dialog.children[5].children.find(control=>control.attributes['data-action']==='copyOutputPath');
    assert.ok(copy?.textContent);
    const open=dialog.children[5].children.find(control=>control.attributes['data-action']==='open_output_file');
    assert.equal(open?.textContent,languages[language].open_output_file);
    const reveal=dialog.children[5].children.find(control=>control.attributes['data-action']==='reveal_output_file');
    assert.equal(reveal?.textContent,languages[language].reveal_output_file);
    await open.click();
    await copy.click();
    assert.deepEqual(f.calls,[['open_output_file','one'],['copyOutputPath','one']]);
    assert.equal(dialog.children.at(-1).textContent,languages[language].outputPathCopied);
    f.set({...f.get(),output:null});f.controller.update();
    assert.ok(!dialog.children[5].children.includes(open));
    assert.ok(!dialog.children[5].children.includes(copy));
    assert.ok(!dialog.children[5].children.includes(reveal));
  }
});

test('a failed verification cannot supply any text to the clipboard',async()=>{
  const written=[];
  const write=async pending=>written.push(await pending);
  const path='C:\\fixture\\vídeo.mp4';
  assert.deepEqual(await copyVerifiedOutputPath(async()=>path,write),{notice:'outputPathCopied'});
  await assert.rejects(copyVerifiedOutputPath(async()=>{throw 'history_output_unavailable';},write),
    error=>error==='history_output_unavailable');
  assert.deepEqual(written,[path]);
});

test('copy file path preserves the verified UNC path',async()=>{
  const path=String.raw`\\?\UNC\localhost\test-fixtures\vídeos de prueba\Synthetic.mp4`;
  let copied;
  const result=await copyVerifiedOutputPath(async()=>path,async pending=>{copied=await pending;});
  assert.equal(copied,path);
  assert.deepEqual(result,{notice:'outputPathCopied'});
});

test('segment details show the captured action and categories and clear when no longer present',()=>{
  for(const language of ['en','es']){
    const f=fixture(language),strings=languages[language];
    f.set({...f.get(),processing:{sponsor:{mode:'mark',categories:['sponsor','intro']}}});
    f.controller.open('one');const text=f.dialogs[0].children[8];
    assert.equal(text.textContent,strings.sponsorSummary.replace('{mode}',strings.sponsor_mark).replace('{categories}',strings.sponsorCategory_sponsor+', '+strings.sponsorCategory_intro));
    f.set({...f.get(),processing:{sponsor:null}});f.controller.update();
    assert.equal(text.textContent,'');assert.equal(text.hidden,true);
  }
});
test('details preserve complete titles and translated errors outside the fixed list row',()=>{
  for(const language of ['en','es']){
    const f=fixture(language);f.set({...f.get(),title:'雪'.repeat(5000),message:'local_input_reselect',trim:{start:2,end:5},processing:{music_tags:true,cover:true,filename:'{title}'}});
    f.controller.open('one');const dialog=f.dialogs[0];
    assert.equal(dialog.children[1].textContent,'雪'.repeat(5000));
    assert.equal(dialog.children[3].textContent,languages[language].local_input_reselect);
    assert.equal(dialog.attributes['aria-labelledby'],'job-detail-title');
    assert.equal(dialog.children[7].textContent,languages[language].trimRangeSummary.replace('{start}',2).replace('{end}',5));
    assert.equal(dialog.children[8].textContent,languages[language].musicNamesTags+' · '+languages[language].coverImage);
    assert.equal(dialog.children[9].textContent,languages[language].filenamePattern+': {title}');
    assert.equal(dialog.children[0].focused,true);
    f.set({...f.get(),message:'synthetic private engine content'});f.controller.update();
    assert.equal(dialog.children[3].textContent,languages[language].download_failed);
    dialog.close();assert.equal(dialog.removed,true);assert.deepEqual(f.focus,['one']);
  }
});
test('progress keeps action nodes and stale actions cannot restart a pending publication',async()=>{
  const f=fixture();f.controller.open('one');const dialog=f.dialogs[0],actions=dialog.children[5],pause=actions.children[0];
  f.set({...f.get(),progress:30});f.controller.update();assert.equal(actions.children[0],pause);
  dialog.ownerDocument={activeElement:pause};dialog.children[0].focused=false;
  f.set({...f.get(),state:'failed',pending_publication:{},message:'publication_pending'});f.controller.update();
  assert.equal(dialog.children[0].focused,true);
  await pause.click();assert.deepEqual(f.calls,[]);
  assert.deepEqual(actions.children.map(node=>node.attributes['data-action']),['resume']);
  await actions.children[0].click();assert.deepEqual(f.calls,[['resume','one']]);
  f.controller.close();f.controller.close();assert.deepEqual(f.focus,['one']);
});
test('closing details or removing a row revokes its old action controls',async()=>{
  const f=fixture();f.controller.open('one');const old=f.dialogs[0],pause=old.children[5].children[0];
  f.controller.open('one');await pause.click();assert.deepEqual(f.calls,[]);assert.equal(old.removed,true);
  f.set({id:'other'});f.controller.update();assert.equal(f.dialogs[1].removed,true);
  assert.deepEqual(f.focus,['one','one']);
});
test('an outstanding action cannot be submitted twice and failures stay in the dialog',async()=>{
  let complete;const f=fixture('en',()=>new Promise(resolve=>{complete=resolve;}));
  f.controller.open('one');const dialog=f.dialogs[0],actions=dialog.children[5],pause=actions.children[0];
  const pending=pause.click();assert.ok(actions.children.every(node=>node.disabled));
  await pause.click();assert.deepEqual(f.calls,[['pause','one']]);
  complete(undefined);await pending;
  assert.equal(dialog.children[6].textContent,languages.en.unknownError);
  assert.ok(actions.children.every(node=>!node.disabled));
});
