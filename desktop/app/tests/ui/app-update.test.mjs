import test from 'node:test';
import assert from 'node:assert/strict';
import {createAppUpdate} from '../../ui/js/app-update.js';

const el=(tag,attributes={},children=[])=>({tag,attributes,children,append(...nodes){children.push(...nodes);}});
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
