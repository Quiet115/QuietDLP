// The editor changes preferences only after the native save confirms success.
export function createSiteRules({el,button,label,select,t,request,getModes,getRules,onRules,requestRender,restoreFocus=()=>{},canRestoreFocus=()=>true}){
  let host='',mode='best_video',busy=false,error=null,generation=0,active=null;
  function caption(quality){
    const preset=getModes().find(option=>option.quality&&['kind','height','audio_format','audio_bitrate'].every(key=>option.quality[key]===quality[key]));
    if(preset)return t(preset.labelKey);
    return quality.kind==='audio'?t('siteRuleAudio').replace('{format}',quality.audio_format.toUpperCase()).replace('{bitrate}',quality.audio_bitrate):t('siteRuleVideo').replace('{height}',quality.height||t('best'));
  }
  async function change(view,command,args){
    if(view.generation!==generation||busy)return;
    busy=true;error=null;view.feedback.textContent='';
    for(const control of view.controls)control.disabled=true;
    view.form.setAttribute('aria-busy','true');
    try{
      const result=await request(command,args);
      if(result?.error)error=result.error;
      else if(Array.isArray(result?.value)){onRules(result.value);if(command==='save_site_rule')host='';}
      else error='unknownError';
    }catch{error='unknownError';}
    finally{
      busy=false;
      const focus=active?.target.isConnected&&canRestoreFocus();
      requestRender();if(focus)restoreFocus();
    }
  }
  function render(target){
    const view={target,generation:++generation,controls:[]};active=view;
    const input=el('input',{type:'text',value:host,maxlength:2048,'aria-describedby':'site-rules-help',disabled:busy,oninput:event=>{host=event.target.value;error=null;view.feedback.textContent='';}});
    const choices=getModes().filter(mode=>mode.quality);
    if(!choices.some(option=>option.id===mode))mode=choices[0]?.id??'best_video';
    const quality=select(choices.map(option=>[option.id,t(option.labelKey)]),mode,value=>mode=value);quality.disabled=busy||!choices.length;
    const save=button(t(busy?'siteRuleSaving':'saveSiteRule'),()=>{},{type:'submit',disabled:busy||!choices.length});
    const form=el('form',{'aria-busy':String(busy),onsubmit:event=>{event.preventDefault();return change(view,'save_site_rule',{host,mode});}},[label('siteRuleHost',input),label('siteRuleQuality',quality),save]);
    const feedback=el('p',{role:'alert',text:error?t(error):''});
    view.form=form;view.feedback=feedback;view.controls.push(input,quality,save);
    const rules=getRules(),list=el('ul',{class:'site-rules-list'});
    for(const rule of rules){
      const remove=button(t('removeSiteRule'),()=>change(view,'remove_site_rule',{host:rule.host}),{disabled:busy,'aria-label':t('removeSiteRuleFor').replace('{host}',rule.host)});
      view.controls.push(remove);
      list.append(el('li',{},[el('div',{},[el('strong',{text:rule.host}),el('p',{text:caption(rule.quality)})]),remove]));
    }
    target.append(el('section',{id:'setting-site_rules',class:'site-rules',tabindex:-1,'aria-labelledby':'site-rules-title'},[
      el('h2',{id:'site-rules-title',text:t('siteRules')}),el('p',{id:'site-rules-help',text:t('siteRulesHelp')}),form,feedback,
      el('p',{text:t('siteRulesCount').replace('{count}',rules.length)}),...(rules.length?[list]:[el('p',{text:t('siteRulesEmpty')})]),
    ]));
  }
  return {render};
}
