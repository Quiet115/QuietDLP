import test from 'node:test';
import assert from 'node:assert/strict';
import {createSessions} from '../../ui/js/sessions.js';
import {failedSignInSite,languages,rowActions,settingsRegistry,searchSettings,signInSite} from '../../ui/js/model.js';
class Node{
  constructor(tag,attrs={},children=[]){this.tag=tag;this.attributes=attrs;this.children=children;this.textContent=attrs.text??'';this.disabled=Boolean(attrs.disabled);}
  append(...nodes){this.children.push(...nodes);}
  focus(){this.focused=true;}
}
const all=(node,tag)=>[...(node.tag===tag?[node]:[]),...node.children.flatMap(child=>all(child,tag))];
const preview={token:'session-test',info:{cookie_count:2,domains:['example.invalid']}};
function fixture(request,language='en'){
  let controller,current,info={cookie_count:0,domains:[]};const calls=[];
  const render=()=>{current=new Node('div');controller.render(current);};
  controller=createSessions({el:(...args)=>new Node(...args),button:(text,click,attrs={})=>Object.assign(new Node('button',{text,...attrs}),{click}),t:key=>languages[language][key],request:async(command,args)=>{calls.push({command,args});return request(command,args);},getInfo:()=>info,onImported:value=>info=value,requestRender:render});
  render();
  return{controller,calls,render,get info(){return info;},get current(){return current;},click:key=>all(current,'button').find(node=>node.textContent===languages[language][key]).click()};
}
test('choosing previews only; explicit confirmation saves and consumes that exact token',async()=>{
  for(const language of ['en','es']){
    const f=fixture(async command=>({value:command==='pick_session_import'?preview:preview.info}),language);
    await f.click('chooseCookies');
    assert.deepEqual(f.calls.map(call=>call.command),['pick_session_import']);
    assert.equal(f.info.cookie_count,0);
    assert.ok(all(f.current,'button').find(node=>node.textContent===languages[language].cancelCookieImport).focused);
    await f.click('saveCookieImport');
    assert.deepEqual(f.calls[1],{command:'confirm_session_import',args:{token:'session-test'}});
    assert.equal(f.info.cookie_count,2);
    assert.equal(all(f.current,'button').some(node=>node.textContent===languages[language].saveCookieImport),false);
  }
});
test('cancelling the dialog or the review preserves the current collection',async()=>{
  const f=fixture(async command=>({value:command==='pick_session_import'?preview:null}));
  await f.click('chooseCookies');await f.click('cancelCookieImport');
  assert.deepEqual(f.calls.map(call=>call.command),['pick_session_import','clear_session_import']);
  assert.deepEqual(f.calls[1].args,{token:'session-test'});
  assert.equal(f.info.cookie_count,0);
  const empty=fixture(async()=>({value:null}));await empty.click('chooseCookies');
  assert.equal(empty.calls.length,1);assert.equal(empty.info.cookie_count,0);
  assert.equal(all(empty.current,'button').some(node=>node.attributes.id==='confirm-cookies'),false);
});
test('a failed save retains its preview for retry and never shows raw errors',async()=>{
  let attempts=0;
  const f=fixture(async command=>command==='pick_session_import'?{value:preview}:++attempts===1?{error:'session_save_failed'}:{value:preview.info});
  await f.click('chooseCookies');await f.click('saveCookieImport');
  assert.equal(f.info.cookie_count,0);
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.session_save_failed));
  await f.click('saveCookieImport');assert.equal(f.info.cookie_count,2);
  const bad=fixture(async()=>{throw Error('synthetic-value-and-path');});
  await bad.click('chooseCookies');assert.equal(JSON.stringify(bad.current).includes('synthetic-value-and-path'),false);
  assert.ok(all(bad.current,'p').some(node=>node.textContent===languages.en.unknownError));
});
test('double submissions and detached controls cannot confirm a stale review',async()=>{
  let resolve;const f=fixture(async command=>command==='pick_session_import'?{value:preview}:new Promise(done=>resolve=done));
  await f.click('chooseCookies');
  const confirm=all(f.current,'button').find(node=>node.textContent===languages.en.saveCookieImport);
  const saving=confirm.click();await confirm.click();
  assert.equal(f.calls.filter(call=>call.command==='confirm_session_import').length,1);
  resolve({value:preview.info});await saving;await confirm.click();
  assert.equal(f.calls.filter(call=>call.command==='confirm_session_import').length,1);
});
test('leaving during selection revokes the late preview without displaying or saving it',async()=>{
  let resolve;const f=fixture(command=>command==='pick_session_import'?new Promise(done=>resolve=done):{value:null});
  const choosing=f.click('chooseCookies');await Promise.resolve();f.controller.hide();f.render();
  resolve({value:preview});await choosing;
  assert.deepEqual(f.calls.map(call=>call.command),['pick_session_import','clear_session_import']);
  assert.equal(all(f.current,'button').some(node=>node.attributes.id==='confirm-cookies'),false);
  assert.equal(f.info.cookie_count,0);
});
test('login opens an isolated window and commits only after explicit confirmation in Settings',async()=>{
  const f=fixture(async command=>({value:command==='open_session_login'?'media.example.test':{
    cookie_count:1,domains:['media.example.test'],browser_session_hosts:['media.example.test'],
  }}));
  const address=all(f.current,'input').find(node=>node.attributes.id==='login-site-url');
  address.value='https://media.example.test/sign-in';
  const form=all(f.current,'form').find(form=>all(form,'input').includes(address));
  form.attributes.onsubmit({preventDefault(){}});
  await new Promise(resolve=>setImmediate(resolve));
  assert.deepEqual(f.calls,[{command:'open_session_login',args:{site:'https://media.example.test/sign-in',attempt:1}}]);
  await f.click('sessionSaveLogin');
  assert.deepEqual(f.calls[1],{command:'save_session_login',args:{site:'https://media.example.test'}});
  assert.equal(f.info.cookie_count,1);
  assert.equal(all(f.current,'button').some(node=>node.attributes.id==='save-session-login'),false);
});
test('closing the native sign-in window allows reopening without saving',async()=>{
  const f=fixture(async()=>({value:'media.example.test'}));
  const open=()=>{
    const address=all(f.current,'input').find(node=>node.attributes.id==='login-site-url');
    address.value='https://media.example.test/';
    all(f.current,'form').find(form=>all(form,'input').includes(address)).attributes.onsubmit({preventDefault(){}});
    return new Promise(resolve=>setImmediate(resolve));
  };
  await open();
  f.controller.loginClosed(1);
  assert.ok(all(f.current,'input').some(node=>node.attributes.id==='login-site-url'));
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.sessionLoginClosed));
  assert.equal(f.info.cookie_count,0);
  await open();
  f.controller.loginClosed(1);
  assert.ok(all(f.current,'button').some(node=>node.attributes.id==='save-session-login'));
  assert.deepEqual(f.calls.map(call=>call.args.attempt),[1,2]);
});
test('the native save action confirms only the current host and can be retried',async()=>{
  const site='https://media.example.test/sign-in';
  let saves=0;
  const f=fixture(command=>command==='open_session_login'?{value:'media.example.test'}
    :++saves===1?{error:'session_login_empty'}:{value:{browser_session_hosts:['media.example.test']}});
  await f.controller.openForSite(site);
  await f.controller.saveFromWindow('other.example.test');
  assert.equal(f.calls.length,1);
  await f.controller.saveFromWindow('media.example.test');
  assert.ok(all(f.current,'p').some(node=>node.textContent===languages.en.session_login_empty));
  await f.controller.saveFromWindow('media.example.test');
  assert.deepEqual(f.calls.slice(1),Array.from({length:2},()=>({command:'save_session_login',args:{site:'https://media.example.test'}})));
  assert.deepEqual(f.info.browser_session_hosts,['media.example.test']);
});
test('an unrelated sign-in attempt leaves the current window able to report closure',async()=>{
  const f=fixture((_,{site})=>site.includes('media.example.test')?{value:'media.example.test'}
    :{error:'session_login_already_open'});
  await f.controller.openForSite('https://media.example.test/');
  await f.controller.openForSite('https://other.example.test/');
  f.controller.loginClosed(1);
  assert.ok(all(f.current,'input').some(node=>node.attributes.id==='login-site-url'));
});
test('only HTTPS download failures that call for sign-in offer the matching origin',()=>{
  assert.equal(signInSite('https://www.instagram.com/p/test/?secret=example#example'),'https://www.instagram.com/accounts/login/');
  assert.equal(signInSite('https://www.facebook.com/watch/?v=sample'),'https://www.facebook.com/login/');
  const url='https://video.example.test/media?secret=example';
  const item={url,state:'failed',message:'errLogin'};
  assert.equal(failedSignInSite(item),'https://video.example.test/');
  assert.ok(rowActions(item).includes('sessionOpenLogin'));
  assert.ok(!rowActions({...item,message:'errUnavailable'}).includes('sessionOpenLogin'));
  assert.equal(failedSignInSite({...item,state:'canceled'}),null);
  for(const address of ['http://www.instagram.com/','https://user@example.test/','https://127.0.0.1/','https://media.local/','https://example.test:8443/']){
    assert.equal(signInSite(address),null);
  }
});
test('a close event received during opening cannot restore the pending login controls',async()=>{
  let finishOpening;
  const f=fixture(()=>new Promise(resolve=>finishOpening=resolve));
  const address=all(f.current,'input').find(node=>node.attributes.id==='login-site-url');
  address.value='https://media.example.test/';
  all(f.current,'form').find(form=>all(form,'input').includes(address)).attributes.onsubmit({preventDefault(){}});
  f.controller.loginClosed(1);
  finishOpening({value:'media.example.test'});
  await new Promise(resolve=>setImmediate(resolve));
  assert.ok(all(f.current,'input').some(node=>node.attributes.id==='login-site-url'&&!node.disabled));
  assert.equal(all(f.current,'button').some(node=>node.attributes.id==='save-session-login'),false);
  assert.equal(f.info.cookie_count,0);
});
test('session import is discoverable in either mode and limits domain rows with a visible remainder',async()=>{
  for(const advanced of [false,true]){
    assert.equal(settingsRegistry(advanced).find(item=>item.id==='session_import').page,'sessions');
    assert.ok(searchSettings('cookies',advanced).some(item=>item.id==='session_import'));
  }
  const domains=Array.from({length:25},(_,index)=>`domain${index}.invalid`);
  const f=fixture(async()=>({value:{token:'many',info:{cookie_count:25,domains}}}));
  const section=all(f.current,'section').find(node=>node.attributes.id==='setting-session_import');
  assert.equal(section.attributes.tabindex,-1);
  assert.equal(all(section,'h2')[0].attributes.id,section.attributes['aria-labelledby']);
  await f.click('chooseCookies');
  assert.equal(all(f.current,'li').length,20);
  assert.ok(all(f.current,'p').some(node=>node.textContent==='5 more domains'));
  for(const language of Object.values(languages))for(const key of ['featureCookieImport','cookieImportHelp','cookieImportReplace','session_invalid_data','session_too_large'])assert.equal(typeof language[key],'string');
});
