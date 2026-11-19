// Only the native layer sees credentials; this view holds a revocable preview token.
export function createSessions({el,button,t,request,getInfo,onImported,requestRender}){
  let preview=null,busy=false,error=null,notice=null,generation=0,visible=false,view=null;
  const safeError=key=>['session_import_busy','session_selection_expired','session_file_unavailable','session_invalid_data','session_empty','session_too_large','session_unavailable','session_save_failed','session_lock_failed'].includes(key)?key:'unknownError';
  async function call(command,args){try{return await request(command,args)??{error:'unknownError'};}catch{return {error:'unknownError'};}}
  async function release(value){if(value?.token){const result=await call('clear_session_import',{token:value.token});return result?.error?safeError(result.error):null;}return null;}
  function redraw(){if(visible)requestRender();}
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
    section.append(el('p',{role:'alert',text:error?t(error):''}),el('p',{role:'status',text:notice?t(notice):''}));
    target.append(section);
  }
  return {render,hide};
}
