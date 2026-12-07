import {createFollowPending} from './follow-pending.js';
export function createFollowing({el,button,label,select,t,getModes,getLanguage=()=> 'en',request,requestRender,announce=()=>{},schedule=setTimeout,unschedule=clearTimeout}){
  let visible=false,view=null,generation=0,timer=null,refreshing=false,busy=false,loaded=false,error=null,refreshError=null,notice=null,removing=null;
  let url='',mode='best_video',media='both',days='1',data={pages:[],service:{},network_wait:null},limit=50;
  const intervals=new Map(),qualities=new Map();
  const pending=createFollowPending({el,button,t,request,requestRender,onBack:id=>{if(visible){requestRender();view?.targets['review:'+id]?.focus();}}});
  const matches=(a,b)=>a?.kind===b?.kind&&(a?.height??0)===(b?.height??0)&&(a?.audio_format??'m4a')===(b?.audio_format??'m4a')&&(a?.audio_bitrate??0)===(b?.audio_bitrate??0);
  const message=key=>{const text=t(key);return text&&text!==key?text:t('unknownError');};
  async function call(command,args){try{return await request(command,args)??{error:'unknownError'};}catch{return {error:'unknownError'};}}
  function later(){if(visible&&!timer)timer=schedule(()=>{timer=null;void refresh();},2000);}
  async function refresh(){
    if(!visible)return;
    if(refreshing||busy){later();return;}
    const epoch=generation;refreshing=true;
    const result=await call('followed_pages');refreshing=false;
    if(epoch===generation&&visible){
      if(!result.error&&Array.isArray(result.value?.pages)){
        const changed=!loaded||refreshError!==null||JSON.stringify(data)!==JSON.stringify(result.value);
        data=result.value;loaded=true;refreshError=null;if(changed)requestRender();
      }else{
        const nextError=result.error??'unknownError';
        if(refreshError!==nextError){refreshError=nextError;requestRender();}
      }
    }
    later();
  }
  async function run(current,command,args,success){
    if(current!==view||busy)return;
    busy=true;error=null;notice=null;const epoch=++generation;requestRender();
    const result=await call(command,args);
    if(epoch===generation){
      if(result.error)error=result.error;
      else{
        notice=success;
        if(command==='follow_page'){url='';limit=Math.max(limit,data.pages.length+1);}
        if(command==='set_follow_interval'&&result.value)intervals.delete(args.id);
        if(command==='set_follow_quality'&&result.value)qualities.delete(args.id);
        if(command==='remove_followed_page'){removing=null;intervals.delete(args.id);qualities.delete(args.id);}
        if(command==='release_follow_pending')notice=result.value?.warning??'followReleased';
      }
      announce(message(error??notice));
    }
    busy=false;
    if(visible){
      requestRender();await refresh();
      if(visible&&epoch===generation)(view?.targets[command==='follow_page'?'source':command+':'+args.id]??view?.targets.refresh)?.focus({preventScroll:true});
    }
  }
  function hide(){if(!visible)return;visible=false;view=null;generation++;pending.hide();if(timer){unschedule(timer);timer=null;}error=null;refreshError=null;notice=null;removing=null;}
  function render(target){
    const first=!visible;visible=true;const current={targets:{}};view=current;
    if(pending.active()){pending.render(target);later();return;}
    const modes=getModes().filter(option=>option.quality&&option.quality.kind!=='photo');
    if(!modes.some(option=>option.id===mode))mode=modes[0]?.id??'best_video';
    const source=el('input',{id:'follow-url',type:'url',value:url,maxlength:8192,disabled:busy,autocomplete:'off',spellcheck:'false',oninput:event=>{url=event.target.value;add.disabled=busy||!url.trim();}});
    current.targets.source=source;
    const choices=select(modes.map(option=>[option.id,t(option.labelKey)]),mode,value=>mode=value);choices.disabled=busy||media==='photos';
    const mediaNames={both:'followMediaBoth',videos:'followMediaVideos',photos:'followMediaPhotos'};
    const wanted=select(Object.entries(mediaNames).map(([id,key])=>[id,t(key)]),media,value=>{media=value;choices.disabled=busy||value==='photos';});wanted.disabled=busy;
    const interval=el('input',{id:'follow-days',type:'number',min:0.02,max:3650,step:0.01,value:days,disabled:busy,oninput:event=>days=event.target.value});
    const add=button(t(busy?'followWorking':'followAdd'),()=>{},{id:'follow-add',type:'submit',disabled:busy||!url.trim()||!modes.length});
    const form=el('form',{class:'follow-form','aria-busy':String(busy),onsubmit:event=>{event.preventDefault();return run(current,'follow_page',{url,mode,media,days:Number(days)},'followAdded');}},[
      label('followLink',source),label('followMedia',wanted),label('followQuality',choices),label('followDays',interval),el('p',{text:t('followBaselineHelp')}),add,
    ]);
    const refreshButton=button(t('followRefresh'),()=>refresh(),{id:'follow-refresh',disabled:busy});
    current.targets.refresh=refreshButton;
    current.targets['mark_all_follow_seen:undefined']=refreshButton;
    const markAll=button(t('followMarkAllSeen'),()=>run(current,'mark_all_follow_seen',{},'followSeenSaved'),{id:'follow-mark-all-seen',disabled:busy||!data.new_downloads});
    const content=el('section',{class:'following-view'},[
      el('h1',{text:t('following')}),el('p',{text:t('followingHelp')}),form,
      el('p',{role:'alert',text:error||refreshError?message(error??refreshError):''}),el('p',{role:'status',text:notice?message(notice):''}),
      refreshButton,
      el('p',{text:t('followUnseenDownloads').replace('{count}',data.new_downloads??0)}),markAll,el('p',{text:t('followMarkAllHelp')}),
    ]);
    if(data.network_wait)content.append(el('p',{role:'status',text:message(data.network_wait)}));
    if(data.service?.error)content.append(el('p',{role:'alert',text:message(data.service.error)}));
    if(!loaded)content.append(el('p',{text:t('followLoading')}));
    else if(!data.pages.length)content.append(el('p',{text:t('followingEmpty')}));
    for(const page of data.pages.slice(0,limit)){
      const input=el('input',{type:'number',value:intervals.get(page.id)??String(page.days),min:0.02,max:3650,step:0.01,disabled:busy,oninput:event=>intervals.set(page.id,event.target.value)});
      input.id='follow-days-'+page.id;
      const automatic=el('input',{type:'checkbox',checked:page.automatic,disabled:busy||page.needs_baseline,onchange:event=>run(current,'set_follow_automatic',{id:page.id,enabled:event.target.checked},'followOptionsSaved')});
      automatic.id='follow-auto-'+page.id;
      current.targets['set_follow_automatic:'+page.id]=automatic;
      current.targets['set_follow_interval:'+page.id]=input;
      const automaticLabel=el('label',{},[automatic,el('span',{text:t('followAutomatic')})]);
      const intervalLabel=el('label',{for:input.id,text:t('followDays')});
      const options=el('form',{class:'follow-options',onsubmit:event=>{event.preventDefault();return run(current,'set_follow_interval',{id:page.id,days:Number(intervals.get(page.id)??page.days)},'followOptionsSaved');}},[
        automaticLabel,el('div',{},[intervalLabel,input]),button(t('followSaveInterval'),()=>{},{type:'submit',disabled:busy,id:'follow-save-'+page.id}),
      ]);
      const check=button(t('followCheck'),()=>run(current,'check_followed_page',{id:page.id,...(page.needs_baseline?{url:page.url}:{})},'followChecked'),{disabled:busy,id:'follow-check-'+page.id});
      const release=button(t('followRelease'),()=>run(current,'release_follow_pending',{id:page.id},'followReleased'),{disabled:busy||!page.pending_count,id:'follow-release-'+page.id});
      const review=button(t('followReviewPending'),()=>{if(current!==view||busy)return;return pending.open(page);},{disabled:busy||!page.pending_count,id:'follow-review-'+page.id});
      const markSeen=button(t('followMarkSeen'),()=>run(current,'mark_follow_seen',{id:page.id},'followSeenSaved'),{disabled:busy||!page.new_downloads,id:'follow-seen-'+page.id});
      const remove=button(t('followRemove'),()=>{if(current!==view||busy)return;removing=page.id;requestRender();view?.targets['cancel-remove:'+page.id]?.focus();},{disabled:busy,id:'follow-remove-'+page.id});
      current.targets['remove:'+page.id]=remove;
      const removal=[];
      if(removing===page.id){
        const cancel=button(t('cancel'),()=>{if(current!==view||busy)return;removing=null;requestRender();view?.targets['remove:'+page.id]?.focus();},{disabled:busy});
        current.targets['cancel-remove:'+page.id]=cancel;
        current.targets['remove_followed_page:'+page.id]=cancel;
        removal.push(el('section',{class:'follow-removal','aria-labelledby':'follow-remove-title-'+page.id},[
          el('h3',{id:'follow-remove-title-'+page.id,text:t('followRemoveTitle').replace('{title}',page.title)}),
          el('p',{text:t('followRemoveHelp').replace('{count}',page.pending_count)}),
          el('div',{class:'actions'},[cancel,button(t('followRemoveConfirm'),()=>run(current,'remove_followed_page',{id:page.id},'followRemoved'),{disabled:busy})]),
        ]));
      }
      current.targets['review:'+page.id]=review;
      current.targets['check_followed_page:'+page.id]=check;
      current.targets['mark_follow_seen:'+page.id]=check;
      current.targets['release_follow_pending:'+page.id]=check;
      const savedMode=modes.find(option=>matches(option.quality,page.quality));
      const qualityChoice=select(modes.map(option=>[option.id,t(option.labelKey)]),qualities.get(page.id)??savedMode?.id??modes[0]?.id,value=>qualities.set(page.id,value));
      qualityChoice.id='follow-quality-'+page.id;qualityChoice.disabled=busy;
      current.targets['set_follow_quality:'+page.id]=qualityChoice;
      const qualityForm=el('form',{id:'follow-quality-form-'+page.id,class:'follow-options',onsubmit:event=>{event.preventDefault();return run(current,'set_follow_quality',{id:page.id,mode:qualities.get(page.id)??savedMode?.id??modes[0]?.id},'followOptionsSaved');}},[
        el('div',{},[el('label',{for:qualityChoice.id,text:t('followQuality')}),qualityChoice]),button(t('followSaveQuality'),()=>{},{type:'submit',disabled:busy||!modes.length}),
      ]);
      const row=el('article',{class:'follow-page'},[
        el('h2',{text:page.title}),el('p',{text:page.url}),
        ...(page.needs_baseline?[el('p',{text:t('followImportedBaseline')})]:[]),
        el('p',{text:t(mediaNames[page.media]??'followMediaVideos')}),
        ...(page.media==='photos'?[]:[el('p',{text:t('followCurrentQuality').replace('{quality}',t(savedMode?.labelKey??'followCustomQuality'))})]),
        el('p',{class:'follow-new-count',role:'status',text:t('followNewCount').replace('{count}',page.new_count??page.pending_count+(page.new_downloads??0))}),
        el('p',{text:t('followPendingCount').replace('{count}',page.pending_count)}),
        ...(page.pending_local_links?[el('p',{text:t('follow_local_address_select')})]:[]),
        ...(page.pending_manual_photos?[el('p',{text:t('followManualPhotos')})]:[]),
        el('p',{text:t('followUnseenDownloads').replace('{count}',page.new_downloads??0)}),
        el('p',{text:t('followAcceptedCount').replace('{count}',page.counter)}),
        el('p',{text:page.last_check?t('followLastCheck').replace('{time}',new Date(page.last_check).toLocaleString(getLanguage())):t('followNotChecked')}),
        ...(page.overflow?[el('p',{role:'status',text:t('followOverflow')})]:[]),
        ...(page.last_error?[el('p',{role:'alert',text:message(page.last_error)})]:[]),
        options,...(page.media==='photos'?[]:[qualityForm,el('p',{text:t('followQualityHelp')})]),el('div',{class:'actions'},[check,review,release]),
        el('div',{class:'follow-seen'},[markSeen,el('p',{text:t('followSeenHelp')})]),
        remove,...removal,
      ]);
      content.append(row);
    }
    if(data.pages.length>limit)content.append(button(t('followShowMore').replace('{count}',data.pages.length-limit),()=>{limit+=50;requestRender();},{disabled:busy}));
    target.append(content);
    if(first)void refresh();else later();
  }
  return {render,hide};
}
