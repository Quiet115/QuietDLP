import test from 'node:test';
import assert from 'node:assert/strict';
import {qualityForLink,languages} from '../../ui/js/model.js';
import {createSiteRules} from '../../ui/js/site-rules.js';
const audio=[{options:[{id:'m4a:0',format:'m4a',bitrate:0},{id:'mp3:128',format:'mp3',bitrate:128}]}];
const video=height=>({kind:'video',height,audio_format:'m4a',audio_bitrate:0});
const rules=[{host:'media.example',quality:video(720)},{host:'sub.media.example',quality:{kind:'audio',height:0,audio_format:'mp3',audio_bitrate:128}}];
test('site selection uses exact domain boundaries and the most specific rule before memory',()=>{
  const settings={remember_last:true,last_kind:'VIDEO',last_height:1080,last_audio_format:'m4a',last_audio_bitrate:0};
  assert.equal(qualityForLink(settings,audio,[],rules,'https://www.media.example/a').height,'720');
  assert.equal(qualityForLink(settings,audio,[],rules,'https://deep.sub.media.example/a').audioId,'mp3:128');
  for(const url of ['https://media.example.evil.test/a','https://notmedia.example/a','not a URL'])assert.equal(qualityForLink(settings,audio,[],rules,url).height,'1080');
  assert.equal(qualityForLink(settings,audio,[],[{host:'xn--bcher-kva.example',quality:video(720)}],'https://bücher.example/a').height,'720');
});
class Node {
  constructor(tag,attributes={},children=[]){this.tag=tag;this.attributes=attributes;this.textContent=attributes.text??'';this.children=children;this.handlers={};this.disabled=Boolean(attributes.disabled);this.isConnected=true;this.value=attributes.value??'';for(const [key,value]of Object.entries(attributes))if(key.startsWith('on'))this.handlers[key.slice(2)]=value;}
  append(...children){this.children.push(...children);}
  setAttribute(key,value){this.attributes[key]=value;}
}
const find=(node,tag)=>node.tag===tag?node:node.children.map(child=>find(child,tag)).find(Boolean);
const findAll=(node,tag)=>[...(node.tag===tag?[node]:[]),...node.children.flatMap(child=>findAll(child,tag))];
function fixture(request){
  let saved=[];const targets=[],calls=[];let controller;
  const el=(...args)=>new Node(...args),button=(text,click,attrs={})=>Object.assign(el('button',{text,...attrs}),{click});
  const render=()=>{for(const target of targets)target.isConnected=false;const target=el('div');targets.push(target);controller.render(target);return target;};
  controller=createSiteRules({el,button,label:(key,control)=>el('label',{text:languages.en[key]},[control]),select:(values,value,onchange)=>el('select',{value,onchange:event=>onchange(event.target.value)}),t:key=>languages.en[key],request:async(command,args)=>{calls.push({command,args});return request(command,args);},getModes:()=>[{id:'video_720',quality:video(720),labelKey:'mode_video_720'}],getRules:()=>saved,onRules:rules=>saved=rules,requestRender:render});
  return {render,calls,get saved(){return saved;},get target(){return targets.at(-1);}};
}
test('site-rule saves serialize double submissions and update the list only on confirmation',async()=>{
  for(const key of ['siteRules','siteRulesHelp','siteRuleHost','siteRuleQuality','saveSiteRule','removeSiteRule','invalid_site_rule','site_rules_limit'])for(const strings of Object.values(languages))assert.ok(strings[key]);
  let resolve;const f=fixture(()=>new Promise(done=>resolve=done)),target=f.render();
  const section=find(target,'section');
  assert.equal(section.attributes.id,'setting-site_rules');
  assert.equal(section.attributes.tabindex,-1);
  assert.equal(find(section,'h2').attributes.id,section.attributes['aria-labelledby']);
  const input=find(target,'input'),form=find(target,'form');input.handlers.input({target:{value:'media.example'}});
  const pending=form.handlers.submit({preventDefault(){}});assert.ok(findAll(target,'button').every(button=>button.disabled));
  await form.handlers.submit({preventDefault(){}});assert.equal(f.calls.length,1);assert.equal(f.saved.length,0);
  resolve({value:[rules[0]]});await pending;assert.equal(f.saved.length,1);
  assert.equal(find(f.target,'input').value,'');assert.equal(f.calls[0].args.host,'media.example');
});
test('a failed save keeps the draft and an old view cannot submit another change',async()=>{
  const f=fixture(async()=>({error:'settings_save_failed'})),old=f.render();
  find(old,'input').handlers.input({target:{value:'media.example'}});
  await find(old,'form').handlers.submit({preventDefault(){}});
  assert.equal(find(f.target,'input').value,'media.example');assert.equal(f.saved.length,0);
  assert.ok(findAll(f.target,'p').some(node=>node.textContent===languages.en.settings_save_failed));
  await find(old,'form').handlers.submit({preventDefault(){}});assert.equal(f.calls.length,1);
});
test('removal uses the current rule and ignores controls from a replaced view',async()=>{
  const f=fixture(async command=>({value:command==='save_site_rule'?[rules[0]]:[]}));
  let target=f.render();find(target,'input').handlers.input({target:{value:'media.example'}});
  await find(target,'form').handlers.submit({preventDefault(){}});
  const oldRemove=findAll(f.target,'button').find(node=>node.textContent===languages.en.removeSiteRule);
  f.render();await oldRemove.click();assert.equal(f.calls.length,1);
  const currentRemove=findAll(f.target,'button').find(node=>node.textContent===languages.en.removeSiteRule);
  await currentRemove.click();assert.equal(f.saved.length,0);
  assert.deepEqual(f.calls[1],{command:'remove_site_rule',args:{host:'media.example'}});
});
