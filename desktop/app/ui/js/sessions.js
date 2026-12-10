// Only the native layer sees credentials; this view holds a revocable preview token.
export function createSessions({el,button,t,request,getInfo,onImported,requestRender}){
  let preview=null,busy=false,error=null,notice=null,generation=0,visible=false,view=null;
  let loginHost=null,loginAttempt=null,loginSequence=0;
  const safeError=key=>['session_import_busy','session_selection_expired','session_file_unavailable','session_invalid_data','session_empty','session_too_large','session_unavailable','session_save_failed','session_lock_failed','session_site_invalid','session_site_key_invalid','session_login_unavailable','session_login_already_open','session_login_empty'].includes(key)?key:'unknownError';
  async function call(command,args){try{return await request(command,args)??{error:'unknownError'};}catch{return {error:'unknownError'};}}
  async function release(value){if(value?.token){const result=await call('clear_session_import',{token:value.token});return result?.error?safeError(result.error):null;}return null;}
  function redraw(){if(visible)requestRender();}
  function loginClosed(attempt){
    if(loginAttempt===null||attempt!==loginAttempt)return;
    loginAttempt=null;loginHost=null;
    if(visible){error=null;notice='sessionLoginClosed';}
    if(!busy){redraw();view?.loginAddress?.focus();}
  }
  async function choose(current){
    if(current!==view||busy)return;
    const epoch=++generation,old=preview;preview=null;busy=true;error=null;notice=null;redraw();
    await release(old);
    const result=await call('pick_session_import');
    if(epoch!==generation||!visible){await release(result.value);busy=false;redraw();return;}
    busy=false;
    if(result.error)error=safeError(result.error);
    else if(result.value)preview=result.value;
    redraw();
    if(preview)view?.cancel?.focus();
    else view?.choose?.focus();
  }
  async function confirm(current){
    if(current!==view||busy||!preview)return;
    const epoch=generation,selected=preview;busy=true;error=null;notice=null;redraw();
    const result=await call('confirm_session_import',{token:selected.token});
    if(!result.error&&result.value)onImported(result.value);
    if(epoch===generation&&visible){
      if(result.error||!result.value)error=safeError(result.error);
      else{preview=null;notice='cookieImportSaved';}
    }
    busy=false;redraw();
    if(epoch===generation&&visible)(preview?view?.confirm:view?.choose)?.focus();
  }
  async function cancel(current){
    if(current!==view||busy)return;
    const epoch=++generation,selected=preview;preview=null;busy=true;error=null;redraw();
    const failure=await release(selected);
    busy=false;if(epoch===generation&&visible)error=failure;redraw();
    if(epoch===generation&&visible)view?.choose?.focus();
  }
  function hide(){
    if(!visible)return;
    visible=false;view=null;generation++;error=null;notice=null;
    const selected=preview;preview=null;void release(selected);
  }
  function metadata(info){
    const nodes=[el('p',{text:t('cookieImportCount').replace('{count}',info.cookie_count)})];
    const domains=info.domains??[];
    if(domains.length){nodes.push(el('ul',{class:'session-domains'},domains.slice(0,20).map(domain=>el('li',{text:domain}))));
      if(domains.length>20)nodes.push(el('p',{text:t('cookieImportMoreDomains').replace('{count}',domains.length-20)}));}
    return nodes;
  }
  async function changeCredentials(current,command,args,success){
    if(current!==view||busy)return;
    const epoch=generation;
    const opening=command==='open_session_login';
    if(opening){
      loginAttempt??=++loginSequence;
      args={...args,attempt:loginAttempt};
    }
    busy=true;error=null;notice=null;redraw();
    const result=await call(command,args);
    if(opening){
      if(loginAttempt!==args.attempt){
        busy=false;redraw();
        if(epoch===generation&&visible)view?.loginAddress?.focus();
        return;
      }
      if(result.error){if(loginHost===null)loginAttempt=null;}
      else loginHost=result.value;
    }else if(!result.error){
      if(command==='save_session_login'||command==='close_session_login'){
        loginAttempt=null;loginHost=null;
      }
      if(result.value)onImported(result.value);
    }
    busy=false;
    if(epoch===generation&&visible){
      if(result.error)error=safeError(result.error);
      else notice=success;
    }
    redraw();
    if(epoch===generation&&visible)view?.feedback?.focus();
  }
  function credentialSections(current,info){
    const field=(id,key,attributes={})=>{
      const input=el('input',{id,required:'',disabled:busy,...attributes});
      return [el('label',{for:id},[el('span',{text:t(key)}),input]),input];
    };
    const [keySite,site]=field('site-key-url','sessionSite',{type:'url',maxlength:8192,autocomplete:'off'});
    const [keyUser,user]=field('site-key-user','sessionSiteUser',{inputmode:'numeric',maxlength:12,autocomplete:'off'});
    const [keySecret,key]=field('site-key-secret','sessionSiteKey',{type:'password',maxlength:200,autocomplete:'off'});
    const savedHosts=(hosts,label,command)=>hosts?.length?el('ul',{class:'session-domains'},hosts.map(host=>el('li',{},[
      el('span',{text:host}),button(t(label),()=>changeCredentials(current,command,{site:'https://'+host},'sessionCredentialRemoved'),
        {disabled:busy,'aria-label':t(label)+' · '+host}),
    ]))):el('p',{text:t('sessionNoSites')});
    const keySection=el('section',{id:'setting-site_credentials',class:'cookie-preview',tabindex:-1,'aria-labelledby':'site-key-title'},[
      el('h3',{id:'site-key-title',text:t('sessionSiteKeys')}),el('p',{text:t('sessionSiteKeysHelp')}),
      savedHosts(info?.site_key_hosts,'sessionRemoveKey','remove_site_key'),
      el('form',{class:'session-credentials',onsubmit:event=>{
        event.preventDefault();
        const args={site:site.value.trim(),user:user.value.trim(),key:key.value.trim()};
        key.value='';
        void changeCredentials(current,'save_site_key',args,'sessionKeySaved');
      }},[keySite,keyUser,keySecret,button(t('sessionSaveKey'),null,{type:'submit',id:'save-site-key',disabled:busy})]),
    ]);
    const [loginAddress,address]=field('login-site-url','sessionLoginUrl',{type:'url',maxlength:8192,autocomplete:'off'});
    if(!loginHost)current.loginAddress=address;
    const loginActions=loginHost?[
      el('p',{text:t('sessionLoginPending').replace('{site}',loginHost)}),
      el('div',{class:'actions'},[
        button(t('sessionCancelLogin'),()=>changeCredentials(current,'close_session_login',{},'sessionLoginClosed'),{disabled:busy}),
        button(t('sessionSaveLogin'),()=>changeCredentials(current,'save_session_login',{site:'https://'+loginHost},'sessionLoginSaved'),{id:'save-session-login',disabled:busy}),
      ]),
    ]:[el('form',{class:'session-credentials',onsubmit:event=>{
      event.preventDefault();
      void changeCredentials(current,'open_session_login',{site:address.value.trim()},'sessionLoginOpened');
    }},[loginAddress,button(t('sessionOpenLogin'),null,{type:'submit',id:'open-session-login',disabled:busy})])];
    const loginSection=el('section',{id:'setting-browser_session',class:'cookie-preview',tabindex:-1,'aria-labelledby':'session-login-title'},[
      el('h3',{id:'session-login-title',text:t('sessionLogin')}),el('p',{text:t('sessionLoginHelp')}),
      savedHosts(info?.browser_session_hosts,'sessionRemoveLogin','remove_browser_session'),...loginActions,
    ]);
    return [keySection,loginSection];
  }
  function render(target){
    visible=true;const current={};view=current;
    current.choose=button(t(busy?'cookieImportBusy':'chooseCookies'),()=>choose(current),{id:'choose-cookies',disabled:busy});
    const info=getInfo();
    const section=el('section',{id:'setting-session_import',class:'session-import',tabindex:-1,'aria-labelledby':'cookie-import-title','aria-busy':String(busy)},[
      el('h2',{id:'cookie-import-title',text:t('importCookies')}),el('p',{text:t('cookieImportHelp')}),
      el('h3',{text:t('cookieImportCurrent')}),...(info?.cookie_count?metadata(info):[el('p',{text:t('cookieImportEmpty')})]),current.choose,
    ]);
    if(preview){
      current.cancel=button(t('cancelCookieImport'),()=>cancel(current),{id:'cancel-cookies',disabled:busy});
      current.confirm=button(t('saveCookieImport'),()=>confirm(current),{id:'confirm-cookies',disabled:busy,'aria-describedby':'cookie-import-replace'});
      section.append(el('section',{class:'cookie-preview','aria-labelledby':'cookie-preview-title'},[
        el('h3',{id:'cookie-preview-title',text:t('cookieImportPreview')}),...metadata(preview.info),
        el('p',{id:'cookie-import-replace',text:t('cookieImportReplace')}),
        el('div',{class:'actions'},[current.cancel,current.confirm]),
      ]));
    }
    section.append(...credentialSections(current,info));
    current.feedback=el('div',{tabindex:-1},[
      el('p',{role:'alert',text:error?t(error):''}),el('p',{role:'status',text:notice?t(notice):''}),
    ]);
    section.append(current.feedback);
    target.append(section);
  }
  function openForSite(site){return changeCredentials(view,'open_session_login',{site},'sessionLoginOpened');}
  function saveFromWindow(host){
    if(loginHost===null||host!==loginHost)return;
    return changeCredentials(view,'save_session_login',{site:'https://'+host},'sessionLoginSaved');
  }
  return {render,hide,loginClosed,openForSite,saveFromWindow};
}
