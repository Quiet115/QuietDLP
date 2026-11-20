import test from 'node:test';
import assert from 'node:assert/strict';
import {parseGroupLinks,filterHistory,languages} from '../../ui/js/model.js';
import {createGroups,requestGroupControl} from '../../ui/js/groups.js';

test('a group accepts whole web addresses in order and rejects partial or oversized input',()=>{
  assert.deepEqual(parseGroupLinks(' https://one.example/a\n\nhttps://two.example/b '),['https://one.example/a','https://two.example/b']);
  assert.equal(parseGroupLinks(Array.from({length:1000},(_,i)=>`https://one.example/${i}`).join('\n')).length,1000);
  for(const text of ['', 'https://one.example/a\nfile:///synthetic','https://user:secret@one.example','some text https://one.example/a','https://one.example\nhttps://one.example/','https://one.example/'+ 'a'.repeat(8193),Array.from({length:1001},(_,i)=>`https://one.example/${i}`).join('\n')])assert.throws(()=>parseGroupLinks(text),/invalid_group|duplicate_group_link/);
});
test('canceling a group requires confirmation for that group, while pause sends the same id directly',async()=>{
  const group={id:'test-group',title:'Two clips'};
  const calls=[];
  const invoke=async request=>{calls.push(request);return {requested:2};};
  assert.equal(await requestGroupControl(group,'cancel',async title=>{
    assert.equal(title,'Two clips');
    return false;
  },invoke),null);
  assert.deepEqual(calls,[]);
  assert.deepEqual(await requestGroupControl(group,'cancel',async()=>true,invoke),{requested:2});
  await requestGroupControl(group,'pause',()=>assert.fail('pause must not prompt'),invoke);
  assert.deepEqual(calls,[{groupId:'test-group',operation:'cancel'},{groupId:'test-group',operation:'pause'}]);
});
class Node{
  constructor(tag,attributes={},children=[]){this.tag=tag;this.attributes=attributes;this.children=children;this.handlers={};this.textContent=attributes.text??'';this.disabled=Boolean(attributes.disabled);for(const[key,value]of Object.entries(attributes))if(key.startsWith('on'))this.handlers[key.slice(2)]=value;}
  append(...nodes){this.children.push(...nodes);}
  setAttribute(key,value){this.attributes[key]=value;}
}
const all=(node,tag)=>[...(node.tag===tag?[node]:[]),...node.children.flatMap(child=>all(child,tag))];
function fixture(request){
  const calls=[],accepted=[],views=[];let controller;
  const render=()=>{const target=new Node('main');views.push(target);controller.render(target);return target;};
  controller=createGroups({el:(...args)=>new Node(...args),button:(text,click,attributes)=>new Node('button',{text,onclick:click,...attributes}),label:(key,control)=>new Node('label',{text:languages.en[key]},[control]),select:(_values,value,change)=>new Node('select',{value,onchange:event=>change(event.target.value)}),t:key=>languages.en[key],getModes:()=>[],request:args=>{calls.push(args);return request(args);},requestRender:render,onQueued:value=>accepted.push(value)});
  return{controller,render,calls,accepted,get current(){return views.at(-1);}};
}
const submit=node=>all(node,'form')[0].handlers.submit({preventDefault(){}});
const enter=(node,text)=>all(node,'textarea')[0].handlers.input({target:{value:text}});
test('group submit is captured once, keeps the draft on failure and requires explicit duplicate consent',async()=>{
  let resolve;const f=fixture(()=>new Promise(done=>resolve=done));const first=f.render();
  enter(first,'https://one.example/a\nhttps://two.example/b');
  const pending=submit(first);await submit(first);assert.equal(f.calls.length,1);
  assert.equal(f.calls[0].allowDuplicates,false);assert.equal(all(first,'textarea')[0].disabled,true);
  resolve({error:'group_duplicates'});await pending;
  assert.equal(all(f.current,'textarea')[0].value,'https://one.example/a\nhttps://two.example/b');
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.group_duplicates));
  all(f.current,'input').find(node=>node.attributes.type==='checkbox').handlers.change({target:{checked:true}});
  const second=submit(f.current);assert.equal(f.calls[1].allowDuplicates,true);
  assert.deepEqual(f.calls[1].urls,['https://one.example/a','https://two.example/b']);
  resolve({value:{ids:['one','two'],warning:null}});await second;
  assert.equal(f.accepted.length,1);assert.equal(all(f.current,'textarea')[0].value,'');
  await submit(first);assert.equal(f.calls.length,2);
});
test('leaving the group screen revokes old submit controls and group names remain searchable',async()=>{
  const f=fixture(()=>{throw Error('Stale form must not submit');}),view=f.render();enter(view,'https://one.example/a');f.controller.hide();await submit(view);assert.equal(f.calls.length,0);
  assert.equal(filterHistory([{id:'one',title:'First',group:{title:'Música sintética'},quality:{kind:'video'}}],'musica sintetica').length,1);
});
