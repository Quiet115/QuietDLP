import test from 'node:test';
import assert from 'node:assert/strict';
import {createAppUpdate,createUpdateNotice} from '../../ui/js/app-update.js';
import {languages} from '../../ui/js/model.js';

const el=(tag,attributes={},children=[])=>({
  tag,attributes,children,append(...nodes){children.push(...nodes);},
  setAttribute(name,value){attributes[name]=value;},
});
const walk=node=>[node,...node.children.flatMap(walk)];

test('an explicit check runs once and displays typed release notes as text and formatting',async()=>{
  let resolve,checks=0,view;
  const controller=createAppUpdate({el,t:key=>key,check:()=>{
    checks++;
    return new Promise(done=>{resolve=done;});
  },requestRender:()=>{
    view=el('main');
    controller.render(view);
  }});
  view=el('main');
  controller.render(view);
  const findButton=()=>walk(view).find(node=>node.tag==='button');
  assert.equal(checks,0);
  const pending=findButton().attributes.onclick();
  await findButton().attributes.onclick();
  assert.equal(checks,1);
  assert.equal(findButton().attributes['aria-disabled'],'true');
  resolve({version:'0.2.0',notes:[
    {type:'heading',level:1,spans:[{text:'Changes',style:'plain'}]},
    {type:'item',marker:'•',depth:1,spans:[{text:'Read this',style:'bold',url:'https://example.test/'}]},
    {type:'code',text:'<video autoplay>'},
  ]});
  await pending;
  const nodes=walk(view);
  assert.ok(nodes.some(node=>node.tag==='h3'&&node.children[0].attributes.text==='Changes'));
  assert.ok(nodes.some(node=>node.tag==='strong'&&node.attributes.text==='Read this'));
  assert.ok(nodes.some(node=>node.tag==='code'&&node.attributes.text==='<video autoplay>'));
  assert.ok(!nodes.some(node=>['a','video','img','script'].includes(node.tag)));
});

test('a failed explicit check shows the failure and clears stale release notes',async()=>{
  let count=0,view;
  const show=()=>{view=el('main');controller.render(view);};
  const controller=createAppUpdate({el,t:key=>key,requestRender:show,check:async()=>{
    if(count++!==0)throw 'waiting_unmetered';
    return {version:'0.2.0',notes:[{type:'code',text:'Previous notes'}]};
  }});
  show();
  await walk(view).find(node=>node.tag==='button').attributes.onclick();
  await walk(view).find(node=>node.tag==='button').attributes.onclick();
  assert.ok(walk(view).some(node=>node.attributes.text==='waiting_unmetered'));
  assert.ok(!walk(view).some(node=>node.attributes.text==='Previous notes'));
});

test('startup checks once, honors the live preference, and leaves manual checks available',async()=>{
  let view,allowed=false,checks=0,resolve;
  const notices=[];
  const show=()=>{view=el('main');controller.render(view);};
  const controller=createAppUpdate({el,t:key=>key,requestRender:show,
    check:automatic=>{
      checks++;
      return automatic?new Promise(done=>{resolve=done;}):Promise.resolve(null);
    },
    allowStartupCheck:()=>allowed,onStartupUpdate:result=>notices.push(result.version)});
  show();
  await controller.checkOnStartup();
  assert.equal(checks,0);
  allowed=true;
  const pending=controller.checkOnStartup();
  await controller.checkOnStartup();
  assert.equal(checks,1);
  allowed=false;
  resolve({version:'0.2.0',notes:[]});
  await pending;
  assert.deepEqual(notices,[]);
  assert.ok(!walk(view).some(node=>node.attributes.text?.includes('0.2.0')));
  await walk(view).find(node=>node.attributes.id==='check-app-update').attributes.onclick();
  assert.equal(checks,2);
  assert.ok(walk(view).some(node=>node.attributes.text==='appUpdateCurrent'));
});

test('a background candidate makes its notes available but a later explicit check wins',async()=>{
  let view,resolveStartup;
  const notices=[];
  const show=()=>{view=el('main');controller.render(view);};
  const controller=createAppUpdate({el,t:key=>key,requestRender:show,
    check:automatic=>automatic?new Promise(done=>{resolveStartup=done;}):Promise.resolve(null),
    allowStartupCheck:()=>true,onStartupUpdate:result=>notices.push(result.version)});
  show();
  const pending=controller.checkOnStartup();
  await walk(view).find(node=>node.attributes.id==='check-app-update').attributes.onclick();
  resolveStartup({version:'0.2.0',notes:[{type:'code',text:'New version notes'}]});
  await pending;
  assert.deepEqual(notices,[]);
  assert.ok(walk(view).some(node=>node.attributes.text==='appUpdateCurrent'));
  assert.ok(!walk(view).some(node=>node.attributes.text==='New version notes'));

  const ready=createAppUpdate({el,t:key=>key,requestRender:()=>{},
    check:async()=>({version:'0.2.0',notes:[{type:'code',text:'New version notes'}]}),
    allowStartupCheck:()=>true,onStartupUpdate:result=>notices.push(result.version)});
  await ready.checkOnStartup();
  const startupView=el('main');
  ready.render(startupView);
  assert.deepEqual(notices,['0.2.0']);
  assert.ok(walk(startupView).some(node=>node.attributes.text==='New version notes'));
});

function noticeFixture(){
  let clock=100,language='es',pending=null;
  const host=el('div');
  host.replaceChildren=(...nodes)=>host.children.splice(0,host.children.length,...nodes);
  const announcements=[];
  let restoreCount=0,installCount=0,focus=el('button');
  const installCountAtRestore=[];
  const notice=createUpdateNotice({
    el,t:key=>languages[language][key],host,announce:text=>announcements.push(text),
    hasFocus:()=>walk(host).includes(focus),restoreFocus:()=>{restoreCount++;installCountAtRestore.push(installCount);},
    now:()=>clock,schedule:(fn,ms)=>{pending={fn,ms};return pending;},
    cancel:handle=>{if(pending===handle)pending=null;},
  });
  return {host,notice,announcements,installCountAtRestore,get restoreCount(){return restoreCount;},get installCount(){return installCount;},
    setFocus:node=>{focus=node;},updateLanguage:value=>{language=value;notice.refresh();},
    open:()=>notice.show(()=>installCount++),get pending(){return pending;},
    advance:(now,fire=false)=>{clock=now;if(fire)pending.fn();}};
}

test('a single root notice changes language and expires twenty seconds from its first appearance',()=>{
  const f=noticeFixture();
  assert.equal(f.open(),true);
  assert.deepEqual(f.announcements,['¡Hay una actualización disponible!']);
  assert.equal(f.pending.ms,20000);
  const root=f.host.children[0],ring=walk(root).find(node=>node.attributes.role==='img');
  assert.match(ring.attributes['aria-label'],/20/);
  f.advance(6000);
  f.updateLanguage('en');
  assert.equal(f.host.children[0],root);
  assert.ok(walk(root).some(node=>node.textContent==='An update is available!'));
  assert.equal(f.open(),false);
  f.advance(20099,true);
  assert.equal(f.pending.ms,1);
  f.advance(20100,true);
  assert.deepEqual(f.host.children,[]);
  assert.equal(f.pending,null);
  assert.equal(f.restoreCount,0);
  assert.equal(f.announcements.at(-1),'');
  assert.equal(f.open(),false);
});

test('closing a focused notice restores focus and a simulated install fires at most once',()=>{
  const close=noticeFixture();
  close.open();
  const closeButton=walk(close.host).find(node=>node.attributes.id==='close-app-update-notice');
  close.setFocus(closeButton);
  closeButton.attributes.onclick();
  assert.equal(close.restoreCount,1);
  assert.equal(close.pending,null);
  assert.deepEqual(close.host.children,[]);

  const install=noticeFixture();
  install.open();
  const installButton=walk(install.host).find(node=>node.attributes.id==='install-from-app-update-notice');
  install.setFocus(installButton);
  installButton.attributes.onclick();
  installButton.attributes.onclick();
  assert.equal(install.installCount,1);
  assert.deepEqual(install.installCountAtRestore,[1]);
  assert.deepEqual(install.host.children,[]);
});

test('an overdue install click dismisses the notice when its timer has not run yet',()=>{
  const f=noticeFixture();
  f.open();
  const button=walk(f.host).find(node=>node.attributes.id==='install-from-app-update-notice');
  f.advance(20100);
  button.attributes.onclick();
  assert.equal(f.installCount,0);
  assert.deepEqual(f.host.children,[]);
});

test('an informational update notice uses its own action label in both languages',()=>{
  const f=noticeFixture();
  let opened=0;
  f.notice.show(()=>opened++,'appUpdateNoticeDetails');
  const action=walk(f.host).find(node=>node.attributes.id==='install-from-app-update-notice');
  assert.equal(action.textContent,'Ver actualización');
  f.updateLanguage('en');
  assert.equal(action.textContent,'View update');
  action.attributes.onclick();
  assert.equal(opened,1);
});

test('the settings simulation is unavailable unless the snapshot permits it',()=>{
  const enabled={value:false};
  let simulations=0;
  const controller=createAppUpdate({el,t:key=>key,check:()=>{throw Error('Unexpected check');},
    requestRender:()=>{},allowSimulation:()=>enabled.value,onSimulate:()=>simulations++});
  const target=el('main');
  controller.render(target);
  assert.equal(walk(target).some(node=>node.attributes.id==='simulate-app-update'),false);
  enabled.value=true;
  const isolated=el('main');
  controller.render(isolated);
  const simulation=walk(isolated).find(node=>node.attributes.id==='simulate-app-update');
  simulation.attributes.onclick();
  assert.equal(simulations,1);
  enabled.value=false;
  simulation.attributes.onclick();
  assert.equal(simulations,1);
});
