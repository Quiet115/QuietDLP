import test from 'node:test';
import assert from 'node:assert/strict';
import {createDuplicatePrompt,enqueueWithDuplicateConfirmation} from '../../ui/js/duplicate.js';
import {languages} from '../../ui/js/model.js';
class Node{
  constructor(tag,attributes={},children=[]){this.tag=tag;this.attributes=attributes;this.textContent=attributes.text??'';this.children=children;this.handlers={};}
  addEventListener(name,fn){this.handlers[name]=fn;}
  showModal(){this.open=true;}
  close(){this.open=false;this.handlers.close?.();}
  remove(){this.removed=true;}
  focus(){this.focused=true;}
}
function fixture(language='en'){
  const dialogs=[],focus=[],errors=[];
  const el=(...args)=>new Node(...args),button=(text,click,attrs={})=>Object.assign(el('button',{text,...attrs}),{click});
  const prompt=createDuplicatePrompt({el,button,t:key=>languages[language][key],append:node=>dialogs.push(node),returnFocus:()=>focus.push(true),reportError:()=>errors.push(true)});
  return {prompt,dialogs,focus,errors};
}
test('duplicate confirmation preserves full text and defaults to cancel in both languages',async()=>{
  for(const language of ['en','es']){
    const f=fixture(language),title='<untrusted>雪'.repeat(500),answer=f.prompt.ask({id:'old',title});
    const dialog=f.dialogs[0];assert.equal(dialog.children[1].textContent,title);
    assert.equal(dialog.children[0].textContent,languages[language].duplicateTitle);
    assert.equal(dialog.children[3].children[0].focused,true);
    dialog.children[3].children[1].click();assert.equal(await answer,true);
    assert.ok(dialog.removed);assert.equal(f.focus.length,1);
  }
});
test('cancel, close and a replacement prompt cannot confirm stale downloads',async()=>{
  const f=fixture(),first=f.prompt.ask({title:'Old'}),old=f.dialogs[0];
  const second=f.prompt.ask({title:'New'}),current=f.dialogs[1];
  assert.equal(await first,false);old.children[3].children[1].click();
  current.close();assert.equal(await second,false);
  const third=f.prompt.ask({title:'Cancel'});f.dialogs[2].children[3].children[0].click();
  assert.equal(await third,false);assert.equal(f.focus.length,3);
});
test('an active duplicate describes queued work instead of claiming a completed file',async()=>{
  for(const language of ['en','es']){
    const f=fixture(language),answer=f.prompt.ask({id:'active',title:'Synthetic queued work',active:true}),dialog=f.dialogs[0];
    assert.equal(dialog.children[0].textContent,languages[language].duplicateActiveTitle);
    assert.equal(dialog.children[2].textContent,languages[language].duplicateActiveHelp);
    assert.notEqual(dialog.children[0].textContent,languages[language].duplicateTitle);
    dialog.children[3].children[0].click();assert.equal(await answer,false);
  }
});
test('duplicate confirmation retains the captured request and cancel never submits another job',async()=>{
  const request={url:'https://example.test/old',quality:{kind:'audio',audio_format:'mp3',audio_bitrate:192},trim:{start:'2',end:'5',duration:8},processing:{filename:'{title}'}};
  const calls=[];let confirm,started;
  const ready=new Promise(resolve=>started=resolve);
  const pending=enqueueWithDuplicateConfirmation(request,{enqueue:async args=>{calls.push(args);return calls.length===1?{status:'duplicate',existing:{id:'old',title:'Old'}}:{status:'accepted',id:'new'};},ask:async existing=>{assert.equal(existing.id,'old');started();return new Promise(resolve=>confirm=resolve);}});
  await ready;assert.equal(calls.length,1);confirm(true);
  assert.deepEqual(await pending,{status:'accepted',id:'new'});
  assert.deepEqual(calls[1],{...request,allowDuplicate:true});
  let submissions=0;
  assert.equal(await enqueueWithDuplicateConfirmation(request,{enqueue:async()=>{submissions++;return {status:'duplicate',existing:{title:'Old'}};},ask:async()=>false}),undefined);
  assert.equal(submissions,1);
  const accepted={status:'accepted',id:'accepted'};
  assert.equal(await enqueueWithDuplicateConfirmation(request,{enqueue:async()=>accepted,ask:()=>assert.fail('Unexpected prompt')}),accepted);
  assert.equal(await enqueueWithDuplicateConfirmation(request,{enqueue:async()=>undefined,ask:()=>assert.fail('Prompt after failure')}),undefined);
});
