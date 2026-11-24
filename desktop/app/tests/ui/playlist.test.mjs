import test from 'node:test';
import assert from 'node:assert/strict';
import {playlistSelection,languages} from '../../ui/js/model.js';
import {createPlaylistSelection} from '../../ui/js/groups.js';

test('playlist selection preserves advertised order, rejects unadvertised rows and exposes overflow',()=>{
  const list={title:'Synthetic list',overflow:true,entries:[{url:'https://one.example/a',title:'First'},{url:'https://two.example/b',title:'Second'},{url:'https://three.example/c',title:'Third'}]};
  assert.deepEqual(playlistSelection(list,[2,0]),{urls:['https://one.example/a','https://three.example/c'],title:'Synthetic list',overflow:true});
  for(const indexes of [[],[3],[-1],[1,1],['1']])assert.throws(()=>playlistSelection(list,indexes),/invalid_playlist_selection/);
  assert.throws(()=>playlistSelection({...list,entries:[{url:'file:///synthetic',title:'Bad'}]},[0]),/invalid_group/);
  assert.throws(()=>playlistSelection({...list,entries:Array(1001).fill(list.entries[0])},[0]),/invalid_playlist_selection/);
});
class Node{
  constructor(tag,attributes={},children=[]){this.tag=tag;this.attributes=attributes;this.children=children;this.handlers={};this.textContent=attributes.text??'';this.value=attributes.value??'';this.disabled=Boolean(attributes.disabled);for(const[key,value]of Object.entries(attributes))if(key.startsWith('on'))this.handlers[key.slice(2)]=value;}
  append(...nodes){this.children.push(...nodes);}
  replaceChildren(...nodes){this.children=nodes;}
  setAttribute(key,value){this.attributes[key]=value;}
}
const all=(node,tag)=>[...(node.tag===tag?[node]:[]),...node.children.flatMap(child=>all(child,tag))];
function fixture(inspect){
  const calls=[],used=[],views=[];let controller;
  const render=()=>{const target=new Node('main');views.push(target);controller.render(target);return target;};
  controller=createPlaylistSelection({el:(...args)=>new Node(...args),button:(text,click,attributes)=>new Node('button',{text,onclick:click,...attributes}),label:(key,control)=>new Node('label',{text:languages.en[key]},[control]),t:key=>languages.en[key],inspect:url=>{calls.push(url);return inspect(url);},requestRender:render,onSelection:result=>used.push(result)});
  return{controller,render,calls,used,get current(){return views.at(-1);}};
}
const click=(node,key)=>all(node,'button').find(button=>button.textContent===languages.en[key]).handlers.click();
const enter=(node,text)=>all(node,'input')[0].handlers.input({target:{value:text}});
const list={title:'Synthetic playlist',overflow:true,entries:[{url:'https://one.example/a',title:'First'},{url:'https://two.example/b',title:'Second'},{url:'https://three.example/c',title:'Third'}]};
test('inspection blocks duplicate requests, announces overflow and only selected rows enter the group',async()=>{
  let resolve;const f=fixture(()=>new Promise(done=>resolve=done)),first=f.render();enter(first,'https://lists.example/page');
  const pending=click(first,'inspectPlaylist');await click(first,'inspectPlaylist');assert.equal(f.calls.length,1);assert.equal(all(first,'input')[0].disabled,true);
  resolve({value:{playlist:list}});await pending;
  const view=f.current;assert.ok(all(view,'p').some(node=>node.textContent===languages.en.playlistOverflow));
  const chooser=all(view,'select')[0];chooser.handlers.change({target:{selectedOptions:[{value:'2'},{value:'0'}]}});
  await click(view,'usePlaylistSelection');assert.deepEqual(f.used[0].urls,['https://one.example/a','https://three.example/c']);
  await click(view,'usePlaylistSelection');assert.equal(f.used.length,1);
});
test('leaving the screen discards an old inspection and revokes its controls',async()=>{
  let resolve;const f=fixture(()=>new Promise(done=>resolve=done)),first=f.render();enter(first,'https://lists.example/page');
  const pending=click(first,'inspectPlaylist');f.controller.hide();resolve({value:{playlist:list}});await pending;
  const next=f.render();assert.equal(all(next,'select').length,0);await click(first,'inspectPlaylist');assert.equal(f.calls.length,1);assert.equal(f.used.length,0);
});
test('redrawing the playlist editor keeps the inspection in progress',async()=>{
  let resolve;
  const f=fixture(()=>new Promise(done=>resolve=done)),first=f.render();
  enter(first,'https://lists.example/page');
  const pending=click(first,'inspectPlaylist');
  const refreshed=f.render();
  assert.equal(all(refreshed,'input')[0].disabled,true);
  resolve({value:{playlist:list}});
  await pending;
  assert.equal(all(f.current,'select')[0]?.children.length,3);
  await click(first,'inspectPlaylist');
  assert.equal(f.calls.length,1);
});
test('a canceled inspection cannot unlock or overwrite a new inspection',async()=>{
  const resolve=[];
  const f=fixture(()=>new Promise(done=>resolve.push(done))),first=f.render();
  enter(first,'https://lists.example/old');
  const previous=click(first,'inspectPlaylist');
  f.controller.hide();
  const next=f.render();
  enter(next,'https://lists.example/new');
  const current=click(next,'inspectPlaylist');
  resolve[0]({error:'errNetwork'});
  await previous;
  assert.equal(all(f.current,'input')[0].disabled,true);
  resolve[1]({value:{playlist:list}});
  await current;
  assert.equal(all(f.current,'input')[0].disabled,false);
  assert.equal(all(f.current,'select')[0]?.children.length,3);
});
test('selection all and clearing keep submission explicit',async()=>{
  const f=fixture(async()=>({value:{playlist:list}})),first=f.render();enter(first,'https://lists.example/page');await click(first,'inspectPlaylist');
  const view=f.current;await click(view,'selectAll');assert.equal(all(view,'select')[0].children.filter(option=>option.selected).length,3);
  await click(view,'selectNone');assert.equal(all(view,'select')[0].children.filter(option=>option.selected).length,0);
  assert.equal(all(view,'button').find(button=>button.textContent===languages.en.usePlaylistSelection).disabled,true);
  enter(view,'https://lists.example/other');assert.equal(all(view,'select').length,0);
  assert.equal(f.used.length,0);
});
test('a failed or non-playlist response never moves links into the group',async()=>{
  for(const response of [{error:'errNetwork'},{value:{playlist:null}},{value:{playlist:{title:'single',entries:[list.entries[0]]}}}]){
    const f=fixture(async()=>response),view=f.render();enter(view,'https://lists.example/page');await click(view,'inspectPlaylist');
    assert.equal(all(f.current,'select').length,0);assert.equal(f.used.length,0);
    assert.ok(all(f.current,'p').some(node=>node.attributes.role==='alert'&&node.textContent));
  }
});
