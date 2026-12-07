import test from 'node:test';
import assert from 'node:assert/strict';
import {createFollowPending} from '../../ui/js/follow-pending.js';
import {languages} from '../../ui/js/model.js';
class Node{
  constructor(tag,attrs={},children=[]){this.tag=tag;this.attributes=attrs;this.children=children;this.textContent=attrs.text??'';this.checked=Boolean(attrs.checked);this.disabled=Boolean(attrs.disabled);}
  append(...nodes){this.children.push(...nodes);}
  focus(){this.focused=true;}
}
const all=(node,tag)=>[...(node.tag===tag?[node]:[]),...node.children.flatMap(child=>all(child,tag))];
const entries=(offset,count)=>Array.from({length:count},(_,i)=>({url:`https://example.invalid/item/${offset+i}`,title:`Synthetic item ${offset+i}`}));
function fixture(request,language='en'){
  let controller,current;const calls=[];
  const render=()=>{current=new Node('main');controller.render(current);};
  controller=createFollowPending({el:(...args)=>new Node(...args),button:(text,click,attrs={})=>Object.assign(new Node('button',{text,...attrs}),{click}),t:key=>languages[language][key],request:async(command,args)=>{calls.push({command,args});return request(command,args);},requestRender:render,onBack:()=>{}});
  return{controller,calls,get current(){return current;},click:key=>all(current,'button').find(node=>node.textContent===languages[language][key]).click()};
}
test('review starts unselected and downloads only explicitly chosen entries across bounded pages',async()=>{
  for(const language of ['en','es']){
    const f=fixture(async(command,args)=>command==='follow_pending_page'?{value:{offset:args.offset,total:101,entries:entries(args.offset,args.offset===0?100:1)}}:{value:{accepted:2,remaining:99,warning:null}},language);
    await f.controller.open({id:'native-page',title:'Synthetic page'});
    assert.deepEqual(f.calls[0],{command:'follow_pending_page',args:{id:'native-page',offset:0}});
    assert.equal(all(f.current,'input').length,100);assert.ok(all(f.current,'input').every(input=>!input.checked));
    all(f.current,'input')[2].attributes.onchange({target:{checked:true}});
    await f.click('followPendingNext');assert.equal(all(f.current,'input').length,1);
    all(f.current,'input')[0].attributes.onchange({target:{checked:true}});
    await f.click('followDownloadSelected');
    assert.deepEqual(f.calls.find(call=>call.command==='release_follow_selection'),{command:'release_follow_selection',args:{id:'native-page',selectionKeys:['https://example.invalid/item/2','https://example.invalid/item/100']}});
    f.controller.hide();
  }
});
test('photo rows name the followed page and keep their temporary URL out of visible text',async()=>{
  const photo='https://cdn.example.invalid/file.gif?sig=temporary';
  const source='https://example.invalid/followed-page';
  const video='https://example.invalid/video';
  const f=fixture(async(command,args)=>command==='follow_pending_page'
    ?{value:{offset:args.offset,total:2,entries:[{url:photo,title:'Test photo',thumbnail:photo},{url:video,title:'Test video'}]}}
    :{value:{accepted:1,remaining:1,warning:null}});
  await f.controller.open({id:'page',title:'Test page',url:source,media:'both'});
  const labels=all(f.current,'span').map(node=>node.textContent);
  assert.ok(labels.includes(source));
  assert.ok(labels.includes(video));
  assert.ok(!labels.includes(photo));
  all(f.current,'input')[0].attributes.onchange({target:{checked:true}});
  await f.click('followDownloadSelected');
  assert.deepEqual(f.calls.find(call=>call.command==='release_follow_selection').args.selectionKeys,[photo]);
});
test('a replacement photo at the same address does not inherit a stale selection',async()=>{
  const address='https://example.invalid/cover.gif';
  const original='gallery:fixture:1111111111111111111111111111111111111111';
  const replacement='gallery:fixture:2222222222222222222222222222222222222222';
  let identity=original;
  const f=fixture(async (command,args)=>{
    if(command==='follow_pending_page')return{value:{offset:0,total:1,entries:[{url:address,title:'Cover',thumbnail:address}],photo_identities:[identity]}};
    assert.deepEqual(args.selectionKeys,[original]);
    identity=replacement;
    return{error:'follow_selection_expired'};
  });
  await f.controller.open({id:'page',title:'Test page',url:'https://example.invalid/gallery',media:'photos'});
  all(f.current,'input')[0].attributes.onchange({target:{checked:true}});
  await f.click('followDownloadSelected');
  assert.equal(all(f.current,'input')[0].checked,false);
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.follow_selection_expired));
});
test('failed confirmation keeps the selection for retry and an acknowledged save clears it',async()=>{
  let attempts=0,done=false;
  const f=fixture(async command=>command==='follow_pending_page'?{value:{offset:0,total:done?0:1,entries:done?[]:entries(0,1)}}:(++attempts===1?{value:{accepted:1,remaining:1,warning:'follow_ack_pending'}}:(done=true,{value:{accepted:1,remaining:0,warning:null}})));
  await f.controller.open({id:'page',title:'Synthetic'});all(f.current,'input')[0].attributes.onchange({target:{checked:true}});
  await f.click('followDownloadSelected');assert.equal(all(f.current,'input')[0].checked,true);
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.follow_ack_pending));
  await f.click('followDownloadSelected');
  assert.deepEqual(f.calls.filter(call=>call.command==='release_follow_selection').map(call=>call.args.selectionKeys),[['https://example.invalid/item/0'],['https://example.invalid/item/0']]);
  assert.equal(all(f.current,'input').length,0);
  assert.equal(all(f.current,'button').find(node=>node.textContent===languages.en.followDownloadSelected).disabled,true);f.controller.hide();
});
test('selecting a shown page and clearing stay read-only; stale selections are refreshed without submission twice',async()=>{
  let pending=true;
  const f=fixture(async command=>command==='follow_pending_page'?{value:{offset:0,total:pending?2:0,entries:pending?entries(0,2):[]}}:(pending=false,{error:'follow_selection_expired'}));
  await f.controller.open({id:'page',title:'Synthetic'});
  await f.click('followPendingSelectPage');assert.ok(all(f.current,'input').every(node=>node.checked));
  await f.click('followPendingClear');assert.ok(all(f.current,'input').every(node=>!node.checked));assert.equal(f.calls.length,1);
  all(f.current,'input')[0].attributes.onchange({target:{checked:true}});await f.click('followDownloadSelected');
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.follow_selection_expired));
  assert.equal(all(f.current,'input').length,0);f.controller.hide();
});
test('double submission, detached selection controls and late reads cannot affect a new review',async()=>{
  let resolve;
  const f=fixture(command=>command==='follow_pending_page'?{value:{offset:0,total:1,entries:entries(0,1)}}:new Promise(done=>resolve=done));
  await f.controller.open({id:'page',title:'Synthetic'});
  const old=all(f.current,'input')[0];old.attributes.onchange({target:{checked:true}});
  const submit=all(f.current,'button').find(node=>node.textContent===languages.en.followDownloadSelected),saving=submit.click();
  await submit.click();assert.equal(f.calls.filter(call=>call.command==='release_follow_selection').length,1);
  f.controller.hide();resolve({error:'synthetic private value'});await saving;old.attributes.onchange({target:{checked:false}});await submit.click();
  assert.equal(f.calls.filter(call=>call.command==='release_follow_selection').length,1);assert.equal(JSON.stringify(f.current).includes('private'),false);
  let first;
  const late=fixture((command,args)=>args.id==='old'?new Promise(done=>first=done):{value:{offset:0,total:1,entries:entries(100,1)}});
  const reading=late.controller.open({id:'old',title:'Old'});late.controller.hide();await late.controller.open({id:'new',title:'New'});
  const newHeading=all(late.current,'h1')[0];
  newHeading.focused=false;
  first({value:{offset:0,total:1,entries:entries(0,1)}});await reading;
  assert.ok(JSON.stringify(late.current).includes('item/100'));assert.equal(JSON.stringify(late.current).includes('item/0'),false);
  assert.equal(newHeading.focused,false);
  late.controller.hide();
});
test('a reloaded selection cannot move focus after the user opens another review',async()=>{
  for(const expired of [false,true]){
    let reads=0,resolveReload,signalReload;
    const reloadStarted=new Promise(done=>signalReload=done);
    const f=fixture((command,args)=>{
      if(command==='release_follow_selection'){
        return expired?{error:'follow_selection_expired'}:{value:{accepted:1,remaining:0}};
      }
      if(args.id==='old'&&++reads===2){
        return new Promise(done=>{resolveReload=done;signalReload();});
      }
      return {value:{offset:0,total:1,entries:entries(args.id==='old'?0:100,1)}};
    });
    await f.controller.open({id:'old',title:'Old'});
    all(f.current,'input')[0].attributes.onchange({target:{checked:true}});
    const download=f.click('followDownloadSelected');
    await reloadStarted;
    f.controller.hide();
    await f.controller.open({id:'new',title:'New'});
    const newHeading=all(f.current,'h1')[0];
    newHeading.focused=false;
    resolveReload({value:{offset:0,total:0,entries:[]}});
    await download;
    assert.equal(newHeading.focused,false);
    assert.equal(all(f.current,'input').length,1);
    f.controller.hide();
  }
});
test('the selection limit is explicit and selecting an extra page never silently submits a partial batch',async()=>{
  const f=fixture(async(command,args)=>({value:{offset:args.offset,total:1100,entries:entries(args.offset,100)}}));
  await f.controller.open({id:'page',title:'Synthetic'});
  for(let i=0;i<11;i++){await f.click('followPendingSelectPage');if(i<10)await f.click('followPendingNext');}
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followPendingSelected.replace('{count}',1000)));
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followPendingLimit));
  assert.ok(all(f.current,'input').every(node=>node.disabled&&!node.checked));
  assert.equal(f.calls.some(call=>call.command==='release_follow_selection'),false);f.controller.hide();
});
test('review warns about automatic downloads and page navigation returns focus to an enabled control',async()=>{
  const f=fixture(async(command,args)=>({value:{offset:args.offset,total:101,entries:entries(args.offset,args.offset?1:100)}}));
  await f.controller.open({id:'page',title:'Synthetic',automatic:true});
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.followPendingAutomatic));
  await f.click('followPendingNext');
  assert.equal(all(f.current,'button').find(node=>node.textContent===languages.en.followPendingPrevious).focused,true);
  await f.click('followPendingPrevious');
  assert.equal(all(f.current,'button').find(node=>node.textContent===languages.en.followPendingNext).focused,true);f.controller.hide();
});
