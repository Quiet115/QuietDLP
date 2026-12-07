import test from 'node:test';
import assert from 'node:assert/strict';
import {createFollowing} from '../../ui/js/following.js';
import {languages} from '../../ui/js/model.js';
class Node{
  constructor(tag,attrs={},children=[]){this.tag=tag;this.attributes=attrs;this.children=children;this.textContent=attrs.text??'';this.value=attrs.value??'';this.disabled=Boolean(attrs.disabled);this.checked=Boolean(attrs.checked);}
  append(...nodes){this.children.push(...nodes);}
  setAttribute(key,value){this.attributes[key]=value;}
  focus(){this.focused=true;}
}
const all=(node,tag)=>[...(node.tag===tag?[node]:[]),...node.children.flatMap(child=>all(child,tag))];
const page={id:'native-page',url:'https://example.invalid/list',title:'Synthetic page',quality:{kind:'video',height:720},automatic:false,days:1,last_check:1000,last_error:null,counter:4,pending_count:0,overflow:false};
function fixture(request,language='en'){
  let controller,current;const calls=[],timers=[],announcements=[];
  const render=()=>{current=new Node('main');controller.render(current);};
  controller=createFollowing({el:(...args)=>new Node(...args),button:(text,click,attrs={})=>Object.assign(new Node('button',{text,...attrs}),{click}),label:(key,control)=>new Node('label',{text:languages[language][key]},[control]),select:(values,value,onchange)=>new Node('select',{value,onchange:event=>onchange(event.target.value)}),t:key=>languages[language][key],getModes:()=>[{id:'video_720',labelKey:'mode_video_720',quality:page.quality}],request:async(command,args)=>{calls.push({command,args});return request(command,args);},requestRender:render,announce:text=>announcements.push(text),schedule:fn=>{timers.push(fn);return timers.length;},unschedule:()=>{}});
  return{controller,calls,timers,announcements,render,get current(){return current;},click:key=>all(current,'button').find(button=>button.textContent===languages[language][key]).click()};
}
const settle=async()=>{for(let i=0;i<6;i++)await Promise.resolve();};
test('following starts a manual subscription only after explicit form submission and reloads its saved view',async()=>{
  for(const language of ['en','es']){
    let saved=false;
    const f=fixture(async command=>command==='followed_pages'?{value:{pages:saved?[page]:[],service:{},network_wait:null}}:(saved=true,{value:page}),language);
    f.render();await settle();
    assert.deepEqual(f.calls.map(call=>call.command),['followed_pages']);
    const url=all(f.current,'input').find(node=>node.attributes.type==='url');url.attributes.oninput({target:{value:page.url}});
    const form=all(f.current,'form')[0];await form.attributes.onsubmit({preventDefault(){}});await settle();
    assert.deepEqual(f.calls[1],{command:'follow_page',args:{url:page.url,mode:'video_720',media:'both',days:1}});
    assert.ok(all(f.current,'h2').some(node=>node.textContent===page.title));
    assert.equal(all(f.current,'input').find(node=>node.attributes.type==='url').value,'');
    f.controller.hide();
  }
});
test('large pending collections show their exact count and warning and release uses only the native page id',async()=>{
  let current={...page,pending_count:501,overflow:true};
  const f=fixture(async command=>command==='followed_pages'?{value:{pages:[current],service:{},network_wait:'waiting_connection'}}:(current={...current,pending_count:1,overflow:false,counter:504},{value:{accepted:500,remaining:1,warning:'follow_ack_pending'}}));
  f.render();await settle();
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followPendingCount.replace('{count}',501)));
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followOverflow));
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.waiting_connection));
  await f.click('followRelease');
  assert.deepEqual(f.calls[1],{command:'release_follow_pending',args:{id:'native-page'}});
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.follow_ack_pending));
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followPendingCount.replace('{count}',1)));
  f.controller.hide();
});
test('an automatic page shows a localized notice for photos that need manual delivery',async()=>{
  for(const [language,text] of [
    ['en','Some pending photos need to be added to the queue manually.'],
    ['es','Algunas fotos pendientes deben añadirse a la cola manualmente.'],
  ]){
    const f=fixture(async()=>({value:{pages:[
      {...page,media:'both',automatic:true,pending_count:1,pending_manual_photos:true},
      {...page,id:'another',media:'both',automatic:true,pending_count:1,pending_manual_photos:false},
    ],service:{}}}),language);
    f.render();await settle();
    const [affected,other]=all(f.current,'article');
    assert.ok(all(affected,'p').some(node=>node.textContent===text));
    assert.ok(!all(other,'p').some(node=>node.textContent===text));
    f.controller.hide();
  }
});
test('failed option saves preserve saved automatic state and interval draft for retry',async()=>{
  const f=fixture(async command=>command==='followed_pages'?{value:{pages:[page],service:{}}}:{error:'follow_action_failed'});
  f.render();await settle();
  const input=all(f.current,'input').find(node=>node.id==='follow-days-native-page');input.attributes.oninput({target:{value:'0.5'}});
  await all(f.current,'form')[1].attributes.onsubmit({preventDefault(){}});
  assert.deepEqual(f.calls[1],{command:'set_follow_interval',args:{id:'native-page',days:0.5}});
  assert.equal(all(f.current,'input').find(node=>node.id==='follow-days-native-page').value,'0.5');
  const automatic=all(f.current,'input').find(node=>node.attributes.type==='checkbox');
  await automatic.attributes.onchange({target:{checked:true}});
  assert.deepEqual(f.calls.at(-2),{command:'set_follow_automatic',args:{id:'native-page',enabled:true}});
  assert.equal(all(f.current,'input').find(node=>node.attributes.type==='checkbox').checked,false);
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.follow_action_failed));f.controller.hide();
});
test('a pending action rejects double submissions and detached controls and hides late responses',async()=>{
  let resolve;
  const f=fixture(command=>command==='followed_pages'?{value:{pages:[page],service:{}}}:new Promise(done=>resolve=done));
  f.render();await settle();
  const old=all(f.current,'button').find(node=>node.textContent===languages.en.followCheck);
  const checking=old.click();await old.click();
  assert.equal(f.calls.filter(call=>call.command==='check_followed_page').length,1);
  f.controller.hide();resolve({error:'synthetic private path'});await checking;
  await old.click();assert.equal(f.calls.filter(call=>call.command==='check_followed_page').length,1);
  assert.equal(JSON.stringify(f.current).includes('synthetic private'),false);
});
test('only one visible-view timer polls and a hidden view cannot poll or show stale data',async()=>{
  let resolve;
  const f=fixture(()=>new Promise(done=>resolve=done));
  f.render();await Promise.resolve();f.controller.hide();
  resolve({value:{pages:[page],service:{}}});await settle();
  assert.equal(f.timers.length,0);
  assert.equal(all(f.current,'article').length,0);
  const many=fixture(async()=>({value:{pages:Array.from({length:51},(_,index)=>({...page,id:'page-'+index})),service:{}}}));
  many.render();await settle();assert.equal(many.timers.length,1);assert.equal(all(many.current,'article').length,50);
  await all(many.current,'button').find(node=>node.textContent===languages.en.followShowMore.replace('{count}',1)).click();
  assert.equal(all(many.current,'article').length,51);assert.equal(many.timers.length,1);many.controller.hide();
});
test('a successful list refresh clears a temporary error without losing an action error',async()=>{
  const snapshot={pages:[page],service:{}};
  let unavailable=false;
  const f=fixture(async command=>{
    if(command!=='followed_pages')return {error:'history_save_failed'};
    return unavailable?{error:'follow_action_failed'}:{value:snapshot};
  });
  const shows=key=>all(f.current,'p').some(node=>node.textContent===languages.en[key]);
  f.render();await settle();
  unavailable=true;
  await f.click('followRefresh');
  assert.ok(shows('follow_action_failed'));
  unavailable=false;
  await f.click('followRefresh');
  assert.equal(shows('follow_action_failed'),false);
  assert.ok(all(f.current,'h2').some(node=>node.textContent===page.title));

  await f.click('followCheck');
  assert.ok(shows('history_save_failed'));
  await f.click('followRefresh');
  assert.ok(shows('history_save_failed'));
  f.controller.hide();
});
test('returning to the list while a check finishes enables the current controls without restoring old focus',async()=>{
  let resolve;
  const snapshot={pages:[page],service:{}};
  const f=fixture(command=>command==='followed_pages'?{value:snapshot}:new Promise(done=>resolve=done));
  const checkButton=()=>all(f.current,'button').find(node=>node.textContent===languages.en.followCheck);
  f.render();await settle();
  const checking=checkButton().click();
  f.controller.hide();
  f.render();await settle();
  assert.equal(checkButton().disabled,true);

  resolve({error:'history_save_failed'});
  await checking;await settle();
  assert.equal(checkButton().disabled,false);
  assert.equal(checkButton().focused,undefined);
  assert.deepEqual(f.announcements,[]);
  assert.equal(all(f.current,'p').some(node=>node.textContent===languages.en.history_save_failed),false);
  f.controller.hide();
});
test('quality edits require explicit save, retain the failed draft and send only page id and preset',async()=>{
  const f=fixture(async command=>command==='followed_pages'?{value:{pages:[page],service:{}}}:{error:'follow_action_failed'});
  f.render();await settle();
  const choice=all(f.current,'select').find(node=>node.id==='follow-quality-native-page');
  assert.ok(choice,'existing pages have an editable quality');
  choice.attributes.onchange({target:{value:'video_720'}});
  assert.equal(f.calls.length,1);
  await all(f.current,'form').find(node=>node.attributes.id==='follow-quality-form-native-page').attributes.onsubmit({preventDefault(){}});
  assert.deepEqual(f.calls[1],{command:'set_follow_quality',args:{id:'native-page',mode:'video_720'}});
  assert.equal(all(f.current,'select').find(node=>node.id==='follow-quality-native-page').value,'video_720');
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.follow_action_failed));
  assert.equal(all(f.current,'select').find(node=>node.id==='follow-quality-native-page').focused,true);
  f.controller.hide();
});
test('new markers distinguish pending from unreviewed admissions and change only after native confirmation',async()=>{
  let attempts=0,seen=false;
  const f=fixture(async command=>command==='followed_pages'?{value:{pages:[{...page,pending_count:2,new_downloads:seen?0:2,new_count:seen?2:3}],service:{}}}:++attempts===1?{error:'history_save_failed'}:(seen=true,{value:2}));
  f.render();await settle();
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followNewCount?.replace('{count}',3)));
  await f.click('followMarkSeen');
  assert.deepEqual(f.calls[1],{command:'mark_follow_seen',args:{id:'native-page'}});
  assert.equal(f.announcements.at(-1),languages.en.history_save_failed);
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followNewCount.replace('{count}',3)));
  await f.click('followMarkSeen');
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followNewCount.replace('{count}',2)));
  assert.equal(all(f.current,'button').find(node=>node.textContent===languages.en.followMarkSeen).disabled,true);f.controller.hide();
});

test('stopping a follow requires confirmation, keeps the failed review and supports retry in both languages',async()=>{
  for(const language of ['en','es']){
    let removed=false,attempts=0;
    const f=fixture(async command=>command==='followed_pages'?{value:{pages:removed?[]:[page],service:{}}}:++attempts===1?{error:'follow_action_failed'}:(removed=true,{value:null}),language);
    f.render();await settle();
    const old=all(f.current,'button').find(node=>node.textContent===languages[language].followRemove);
    assert.ok(old,'stop following action available');
    await old.click();assert.equal(f.calls.length,1);
    assert.ok(all(f.current,'p').some(node=>node.textContent===languages[language].followRemoveHelp.replace('{count}',page.pending_count)));
    const cancel=all(f.current,'button').find(node=>node.textContent===languages[language].cancel);
    assert.equal(cancel.focused,true);await cancel.click();assert.equal(f.calls.length,1);
    await old.click();assert.equal(all(f.current,'button').some(node=>node.textContent===languages[language].followRemoveConfirm),false);
    await f.click('followRemove');const confirm=all(f.current,'button').find(node=>node.textContent===languages[language].followRemoveConfirm);
    await confirm.click();assert.deepEqual(f.calls[1],{command:'remove_followed_page',args:{id:'native-page'}});
    assert.ok(all(f.current,'p').some(node=>node.textContent===languages[language].follow_action_failed));
    assert.ok(all(f.current,'button').some(node=>node.textContent===languages[language].followRemoveConfirm));
    await f.click('followRemoveConfirm');assert.equal(all(f.current,'article').length,0);
    assert.equal(f.announcements.at(-1),languages[language].followRemoved);
    assert.equal(all(f.current,'button').find(node=>node.textContent===languages[language].followRefresh).focused,true);
    await confirm.click();assert.equal(f.calls.filter(call=>call.command==='remove_followed_page').length,2);f.controller.hide();
  }
});

test('marking all followed downloads also works when no page remains and never clears pending entries',async()=>{
  let marked=false;
  const f=fixture(async command=>command==='followed_pages'?{value:{pages:[],new_downloads:marked?0:3,pages_with_new:0,service:{}}}:(marked=true,{value:3}));
  f.render();await settle();
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followUnseenDownloads.replace('{count}',3)));
  const mark=all(f.current,'button').find(node=>node.textContent===languages.en.followMarkAllSeen);assert.ok(mark,'global explicit mark control');assert.equal(mark.disabled,false);
  await mark.click();assert.deepEqual(f.calls[1],{command:'mark_all_follow_seen',args:{}});
  assert.equal(all(f.current,'button').find(node=>node.textContent===languages.en.followMarkAllSeen).disabled,true);
  f.controller.hide();
});
test('a page followed for photos only offers no quality and says what it receives',async()=>{
  const f=fixture(async()=>({value:{pages:[{...page,media:'photos'}],service:{}}}));
  f.render();await settle();
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followMediaPhotos));
  assert.equal(all(f.current,'form').some(node=>String(node.attributes.id??'').startsWith('follow-quality-form-')),false);
  f.controller.hide();
});
