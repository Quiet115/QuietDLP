import test from 'node:test';
import assert from 'node:assert/strict';
import {createShutdown} from '../../ui/js/shutdown.js';
import {languages} from '../../ui/js/model.js';
class Node{
  constructor(tag,attributes={},children=[]){this.tag=tag;this.attributes=attributes;this.children=children;this.textContent=attributes.text??'';this.disabled=Boolean(attributes.disabled);}
  append(...nodes){this.children.push(...nodes);}
  focus(){this.focused=true;}
}
const all=(node,tag)=>[...(node.tag===tag?[node]:[]),...node.children.flatMap(child=>all(child,tag))];
function fixture(language='en',request=async()=>{}){
  let controller,current;const calls=[];
  const render=()=>{current=new Node('div');controller.render(current);};
  controller=createShutdown({el:(...args)=>new Node(...args),button:(text,click,attributes)=>Object.assign(new Node('button',{text,...attributes}),{click}),t:key=>languages[language][key],request:()=>{calls.push(true);return request();},requestRender:render});
  return{controller,calls,get current(){return current;}};
}
test('failed exit stays visible with a focused translated retry and no automatic extra request',async()=>{
  for(const language of ['en','es']){
    for(const key of ['shutdownSaving','shutdownSavingHelp','shutdownFailed','shutdownRecovery','shutdownRetry','featureSafeExit'])assert.equal(typeof languages[language][key],'string',key);
    const f=fixture(language);
    assert.equal(f.controller.active(),false);
    f.controller.accept({phase:'saving',error:null});
    assert.equal(f.controller.active(),true);
    assert.equal(all(f.current,'h1')[0].textContent,languages[language].shutdownSaving);
    assert.equal(all(f.current,'button').length,0);
    f.controller.accept({phase:'failed',error:'history_save_failed'});
    assert.equal(all(f.current,'h1')[0].textContent,languages[language].shutdownFailed);
    const retry=all(f.current,'button')[0];
    assert.equal(retry.textContent,languages[language].shutdownRetry);
    assert.equal(retry.focused,true);
    assert.equal(all(f.current,'p')[0].attributes.role,'alert');
    assert.deepEqual(f.calls,[]);
    await retry.click();
    assert.equal(f.calls.length,1);
    assert.equal(all(f.current,'button').length,0);
    assert.equal(f.controller.active(),true);
  }
});
test('repeated retry clicks and stale open state cannot submit twice or resume normal controls',async()=>{
  let resolve;const f=fixture('en',()=>new Promise(done=>resolve=done));
  f.controller.accept({phase:'failed',error:'history_save_failed'});
  const retry=all(f.current,'button')[0],pending=retry.click();
  await retry.click();f.controller.accept({phase:'open'});
  assert.equal(f.calls.length,1);
  assert.equal(f.controller.active(),true);
  assert.equal(all(f.current,'button').length,0);
  resolve();await pending;
  f.controller.accept({phase:'failed',error:'history_save_failed'});
  assert.equal(all(f.current,'button')[0].disabled,false);
});
test('rejected requests keep recovery available without exposing raw errors',async()=>{
  const f=fixture('en',async()=>{throw Error('C:/private/synthetic secret');});
  f.controller.accept({phase:'untrusted',error:'C:/private/synthetic secret'});
  assert.equal(f.controller.active(),false);
  f.controller.accept({phase:'failed',error:'C:/private/synthetic secret'});
  await all(f.current,'button')[0].click();
  assert.equal(all(f.current,'h1')[0].textContent,languages.en.shutdownFailed);
  assert.equal(all(f.current,'p')[0].textContent,languages.en.shutdownRecovery);
  assert.equal(JSON.stringify(f.current).includes('private'),false);
  assert.equal(all(f.current,'button')[0].disabled,false);
});
