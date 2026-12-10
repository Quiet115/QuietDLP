import {rowActions,rowStateText,languages} from './model.js';

export async function copyVerifiedOutputPath(verifyPath,writePath){
  const verified=Promise.resolve().then(verifyPath).then(path=>{
    if(typeof path!=='string'||!path)throw 'history_output_unavailable';
    return path;
  });
  await Promise.all([verified,Promise.resolve().then(()=>writePath(verified))]);
  return {notice:'outputPathCopied'};
}

// One detail dialog owns its focus and reads the current row before each action.
export function createJobDetails({el,button,t,getItem,runAction,append,returnFocus,getStatus=()=>'',getGroupActions=()=>[]}){
  let active=null;
  const actionsFor=item=>[...rowActions(item),...(item.group?getGroupActions(item.group.id,item):[])];
  function finish(view){
    if(active!==view)return;
    active=null;view.dialog.remove();returnFocus(view.id);
  }
  function close(){const view=active;if(view){view.dialog.close();finish(view);}}
  function announce(id,text){
    if(active?.id!==id||!active.dialog.open)return false;
    active.progressNotice.textContent=text;
    return true;
  }
  function update(){
    const view=active;if(!view)return;
    const item=getItem(view.id);if(!item){close();return;}
    view.title.textContent=item.title;
    view.state.textContent=rowStateText(item,t);
    const message=item.recycled_output==='review'?'history_output_recycle_review'
      :item.recycled_output==='recycled'?'history_output_restore_help':item.message;
    view.message.textContent=message?t(Object.hasOwn(languages.en,message)?message:'download_failed'):'';
    view.message.hidden=!message;
    if(view.chapterFiles!==item.chapter_files){
      view.chapterFiles=item.chapter_files;
      const chapterFiles=item.chapter_files??[];
      view.chapters.hidden=chapterFiles.length===0;
      view.chapters.replaceChildren(...chapterFiles.map(name=>el('li',{text:name})));
    }
    view.trim.textContent=item.trim?t('trimRangeSummary').replace('{start}',item.trim.start).replace('{end}',item.trim.end):'';
    view.trim.hidden=!item.trim;
    const subtitles=item.processing?.subtitles;
    const subtitleFormat=subtitles&&{inside:'MP4',mkv:'MKV',file:'SRT'}[subtitles.mode];
    view.processing.textContent=[item.processing?.sponsor?t('sponsorSummary').replace('{mode}',t('sponsor_'+item.processing.sponsor.mode)).replace('{categories}',item.processing.sponsor.categories.map(code=>t('sponsorCategory_'+code)).join(', ')):null,item.processing?.proxy?t('jobProxy'):null,item.processing?.speed_kib?t('jobSpeedLimit').replace('{limit}',item.processing.speed_kib):null,item.processing?.music_tags?t('musicNamesTags'):null,item.processing?.cover?t('coverImage'):null,item.processing?.embed_chapters?t('embedChapters'):null,subtitleFormat?t('subtitleSummary').replace('{codes}',subtitles.codes.join(', ')).replace('{container}',subtitleFormat):null].filter(Boolean).join(' · ');
    view.processing.hidden=!view.processing.textContent;
    view.filename.textContent=item.processing?.filename===undefined||item.processing?.filename===null?'':t('filenamePattern')+': '+item.processing.filename;
    view.filename.hidden=!view.filename.textContent;
    view.group.textContent=item.group?t('groupSummary').replace('{title}',item.group.title).replace('{index}',item.group.index+1):'';
    view.group.hidden=!view.group.textContent;
    view.progress.hidden=!['downloading','processing'].includes(item.state);
    view.progress.value=item.progress;view.progress.setAttribute('aria-label',t(item.state));
    const keys=actionsFor(item),signature=[item.group?.id,...keys].join('|');
    view.historyNote.textContent=t(item.job?.kind==='imported'?'importedHistoryHelp':'historyVisibilityHelp');
    view.historyNote.hidden=!keys.some(key=>key==='hide_history_entry'||key==='show_history_entry');
    if(view.signature!==signature){
      view.signature=signature;
      const focused=view.actions.contains(view.dialog.ownerDocument?.activeElement);
      view.actions.replaceChildren(...keys.map(key=>button(t(key),async()=>{
        const current=getItem(view.id);
        if(active!==view||view.busy||view.signature!==signature||!current||!actionsFor(current).includes(key)){update();return;}
        view.busy=true;view.feedback.textContent='';view.notice.textContent='';update();
        try{
          const result=await runAction(key,current);
          if(result===undefined&&active===view)view.feedback.textContent=getStatus()||t('unknownError');
          if(result?.notice==='outputPathCopied'&&active===view)view.notice.textContent=t(result.notice);
          if(typeof result?.summary==='string'&&active===view)view.notice.textContent=result.summary;
        }catch{
          if(active===view)view.feedback.textContent=t('unknownError');
        }finally{view.busy=false;update();}
      },{'data-action':key})));
      if(focused)view.closeButton.focus({preventScroll:true});
    }
    view.actions.setAttribute('aria-busy',String(view.busy));
    for(const control of view.actions.children)control.disabled=view.busy;
  }
  function open(id){
    close();if(!getItem(id))return;
    const title=el('h2',{id:'job-detail-title'}),state=el('p',{id:'job-detail-state'});
    const message=el('p',{id:'job-detail-message'}),progress=el('progress',{max:100});
    const actions=el('div',{class:'actions'});
    const feedback=el('p',{role:'alert'});
    const trim=el('p');
    const processing=el('p');
    const filename=el('p');
    const group=el('p');
    const historyNote=el('p');
    const notice=el('p',{role:'status'});
    const progressNotice=el('div',{class:'sr-only',role:'status','aria-live':'polite','aria-atomic':'true'});
    const chapters=el('ul',{class:'chapter-files','aria-label':t('chapterFiles'),hidden:''});
    const closeButton=button(t('close'),close);
    const dialog=el('dialog',{class:'job-details','aria-labelledby':'job-detail-title','aria-describedby':'job-detail-state job-detail-message'},[
      closeButton,title,state,message,progress,actions,feedback,trim,processing,filename,group,historyNote,chapters,progressNotice,notice,
    ]);
    const view={id,dialog,title,state,message,progress,actions,feedback,trim,processing,filename,group,historyNote,notice,progressNotice,chapters,closeButton,busy:false,signature:null};
    dialog.addEventListener('close',()=>finish(view));
    active=view;update();append(dialog);dialog.showModal();closeButton.focus({preventScroll:true});
  }
  return {open,close,update,announce};
}
