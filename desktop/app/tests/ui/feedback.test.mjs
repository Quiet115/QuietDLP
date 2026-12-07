import test from 'node:test';
import assert from 'node:assert/strict';
import {createFeedback} from '../../ui/js/feedback.js';
import {languages} from '../../ui/js/model.js';
class Node{
  constructor(tag,attributes={},children=[]){this.tag=tag;this.attributes=attributes;this.children=children;this.handlers={};this.textContent=attributes.text??'';this.disabled=Boolean(attributes.disabled);for(const[key,value]of Object.entries(attributes))if(key.startsWith('on'))this.handlers[key.slice(2)]=value;}
  append(...nodes){this.children.push(...nodes);}
  setAttribute(key,value){this.attributes[key]=value;}
}
const all=(node,tag)=>[...(node.tag===tag?[node]:[]),...node.children.flatMap(child=>all(child,tag))];
const report={diagnostic:'App version: 0.1.0\nWindows: 10.0.22631.3155\nArchitecture: x86_64\nLanguage: en',body:'Synthetic empty report template',url:'https://github.com/Quiet115/QuietDLP/issues/new?labels=bug',windows_version_available:true};
function fixture(prepare=async()=>({value:report}),copy=async()=>{},open=async()=>{}){
  const calls=[],copied=[],opened=[],views=[];let controller,language='en';
  const render=()=>{const target=new Node('main');views.push(target);controller.render(target);return target;};
  controller=createFeedback({el:(...args)=>new Node(...args),button:(text,click,attributes)=>new Node('button',{text,onclick:click,...attributes}),label:(key,control)=>new Node('label',{text:languages[language][key]},[control]),t:key=>languages[language][key],getLanguage:()=>language,prepare:kind=>{calls.push(kind);return prepare(kind);},copy:text=>{copied.push(text);return copy(text);},open:(kind,url)=>{opened.push([kind,url]);return open(kind,url);},requestRender:render});
  return{controller,render,calls,copied,opened,setLanguage:value=>language=value,get current(){return views.at(-1);}};
}
const button=(node,key)=>all(node,'button').find(button=>button.textContent===languages.en[key]);
const click=(node,key)=>button(node,key).handlers.click();
test('feedback offers the standard actions in both languages before opening a draft',()=>{
  const f=fixture();
  assert.deepEqual(all(f.render(),'button').map(node=>node.textContent),['Report an error','Send a suggestion']);
  f.setLanguage('es');
  assert.deepEqual(all(f.render(),'button').map(node=>node.textContent),['Reportar un error','Enviar una sugerencia']);
  assert.deepEqual(f.opened,[]);
});
test('report preparation exposes reviewable text and only explicit copy writes the chosen content',async()=>{
  const f=fixture(),first=f.render();await click(first,'feedbackBug');assert.deepEqual(f.calls,['bug']);assert.deepEqual(f.copied,[]);
  assert.ok(all(f.current,'textarea').some(node=>node.value===report.diagnostic));
  await click(f.current,'copyDiagnostic');assert.deepEqual(f.copied,[report.diagnostic]);
  assert.ok(all(f.current,'p').some(node=>node.textContent==='Copied.'));
  await click(f.current,'copyReportLink');assert.deepEqual(f.copied,[report.diagnostic,report.url]);
  await click(first,'feedbackBug');assert.equal(f.calls.length,1);
});
test('double preparation and stale results are rejected; clipboard failure remains visible without losing report',async()=>{
  let resolve;const f=fixture(()=>new Promise(done=>resolve=done),async()=>{throw Error('Denied');}),first=f.render();
  const pending=click(first,'feedbackBug');await click(first,'feedbackSuggestion');assert.equal(f.calls.length,1);
  resolve({value:report});await pending;await click(f.current,'copyDiagnostic');
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.clipboardUnavailable));
  assert.ok(all(f.current,'textarea').some(node=>node.value===report.diagnostic));
  const next=click(f.current,'feedbackSuggestion');f.controller.hide();resolve({value:{...report,body:'stale'}});await next;
  f.setLanguage('es');f.render();assert.equal(all(f.current,'textarea').length,0);
});
test('untrusted destination or failed preparation never becomes a report or clipboard payload',async()=>{
  for(const response of [{error:'feedback_unavailable'},{value:{...report,url:'https://unrelated.example/send'}},{value:{...report,diagnostic:'x'.repeat(10000)}}]){
    const f=fixture(async()=>response),view=f.render();await click(view,'feedbackBug');assert.equal(all(f.current,'textarea').length,0);assert.deepEqual(f.copied,[]);
  }
});
test('a failed replacement clears the previous report and its actions',async()=>{
  const f=fixture(async kind=>kind==='suggestion'?{value:report}:{error:'feedback_unavailable'});
  await click(f.render(),'feedbackSuggestion');
  const previous=f.current;
  assert.ok(button(previous,'feedbackOpenBrowser'));
  await click(previous,'feedbackBug');
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.feedback_unavailable));
  assert.equal(all(f.current,'textarea').length,0);
  assert.equal(button(f.current,'feedbackOpenBrowser'),undefined);
  assert.equal(button(f.current,'copyReportLink'),undefined);
  await click(previous,'feedbackOpenBrowser');
  assert.deepEqual(f.opened,[]);
});
test('opening requires an explicit click after review and uses the captured kind and link',async()=>{
  const f=fixture(),first=f.render();
  await click(first,'feedbackSuggestion');
  assert.deepEqual(f.opened,[]);
  const prepared=f.current;
  await click(prepared,'feedbackOpenBrowser');
  assert.deepEqual(f.opened,[['suggestion',report.url]]);
  await click(prepared,'feedbackOpenBrowser');
  assert.equal(f.opened.length,1);
  assert.deepEqual(f.copied,[]);
});
test('a browser launch failure keeps the report available for manual copy',async()=>{
  const f=fixture(undefined,undefined,async()=>{throw 'feedback_report_changed';});
  await click(f.render(),'feedbackBug');
  await click(f.current,'feedbackOpenBrowser');
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.feedback_report_changed));
  await click(f.current,'copyReportLink');
  assert.deepEqual(f.copied,[report.url]);
});
