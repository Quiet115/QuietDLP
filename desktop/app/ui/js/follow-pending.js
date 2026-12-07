// Review is read-only until the user explicitly submits the selected pending links.
export function createFollowPending({el,button,t,request,requestRender,onBack}){
  let page=null,data={offset:0,total:0,entries:[]},selected=new Set(),busy=false,loaded=false,error=null,notice=null,generation=0,view=null;
  const message=key=>{const value=t(key);return value&&value!==key?value:t('unknownError');};
  async function call(command,args){try{return await request(command,args)??{error:'unknownError'};}catch{return {error:'unknownError'};}}
  function redraw(){if(page)requestRender();}
  async function load(offset){
    if(!page||busy)return;
    busy=true;const epoch=++generation;redraw();
    const result=await call('follow_pending_page',{id:page.id,offset});
    if(epoch!==generation||!page)return;
    busy=false;
    if(result.error){error=result.error;if(result.error==='follow_selection_expired'&&offset>0){await load(0);return;}}
    else if(Array.isArray(result.value?.entries)&&result.value.entries.length<=100){data=result.value;loaded=true;}
    else error='unknownError';
    redraw();
  }
  async function open(value){
    generation++;page={id:value.id,title:value.title,automatic:value.automatic,url:value.url,media:value.media};data={offset:0,total:0,entries:[]};selected=new Set();busy=false;loaded=false;error=null;notice=null;
    const opened=page;
    await load(0);if(page===opened)view?.heading.focus();
  }
  function hide(){generation++;page=null;view=null;selected.clear();busy=false;loaded=false;error=null;notice=null;}
  function back(){const id=page?.id;hide();onBack(id);}
  function selectionKey(entry,index){return data.photo_identities?.[index]??entry.url;}
  function change(current,key,checked){if(current!==view||busy)return;if(checked){if(selected.size>=1000)return;selected.add(key);}else selected.delete(key);error=null;notice=null;redraw();}
  function selectShown(current){if(current!==view||busy)return;notice=null;for(const [index,entry]of data.entries.entries()){const key=selectionKey(entry,index);if(!selected.has(key)&&selected.size===1000){notice='followPendingLimit';break;}selected.add(key);}redraw();}
  async function release(current){
    if(current!==view||busy||!selected.size)return;
    const review=page,epoch=++generation,selectionKeys=[...selected];busy=true;error=null;notice=null;redraw();
    const result=await call('release_follow_selection',{id:review.id,selectionKeys});
    if(epoch!==generation||!page)return;
    busy=false;
    if(result.error){
      error=result.error;
      if(result.error==='follow_selection_expired'){selected.clear();await load(0);}
      else redraw();
      if(page!==review)return;
      if(selected.size)view?.download.focus();else view?.heading.focus();return;
    }
    if(!result.value){error='unknownError';redraw();return;}
    notice=result.value.warning??'followReleased';
    if(result.value.warning!=='follow_ack_pending')selected.clear();
    await load(0);if(page===review)view?.heading.focus();
  }
  function render(target){
    if(!page)return;
    const current={};view=current;
    current.heading=el('h1',{id:'follow-pending-title',tabindex:'-1',text:t('followPendingTitle').replace('{title}',page.title)});
    const list=el('ul',{class:'pending-list','aria-label':t('followPendingEntries')});
    for(const [index,entry]of data.entries.entries()){
      const key=selectionKey(entry,index);
      const input=el('input',{id:'follow-pending-entry-'+(data.offset+index),type:'checkbox',checked:selected.has(key),disabled:busy||(!selected.has(key)&&selected.size>=1000),onchange:event=>change(current,key,event.target.checked)});
      const photo=page.media==='photos'||(page.media==='both'&&entry.thumbnail===entry.url);
      const source=photo?page.url:entry.url;
      list.append(el('li',{},[el('label',{},[input,el('span',{},[el('strong',{text:entry.title}),el('span',{text:source})])])]));
    }
    const clear=()=>{if(current!==view||busy)return;selected.clear();redraw();view?.select.focus({preventScroll:true});};
    current.download=button(t('followDownloadSelected'),()=>release(current),{id:'follow-pending-download',disabled:busy||!selected.size});
    async function move(offset,forward){if(current!==view||busy)return;error=null;const epoch=generation+1;await load(offset);if(!page||epoch!==generation)return;const preferred=forward?view.next:view.previous;(preferred.disabled?(forward?view.previous:view.next):preferred).focus({preventScroll:true});}
    current.previous=button(t('followPendingPrevious'),()=>move(Math.max(0,data.offset-100),false),{id:'follow-pending-previous',disabled:busy||!data.offset});
    current.next=button(t('followPendingNext'),()=>move(data.offset+data.entries.length,true),{id:'follow-pending-next',disabled:busy||data.offset+data.entries.length>=data.total});
    current.select=button(t('followPendingSelectPage'),()=>selectShown(current),{id:'follow-pending-select',disabled:busy||!data.entries.length});
    const range=t('followPendingRange').replace('{from}',data.entries.length?data.offset+1:0).replace('{to}',data.offset+data.entries.length).replace('{total}',data.total);
    target.append(el('section',{class:'follow-pending-view','aria-busy':String(busy)},[
      el('div',{class:'pending-header'},[current.heading,button(t('followPendingBack'),()=>{if(current===view)back();},{id:'follow-pending-back'})]),el('p',{text:t('followPendingHelp')}),
      ...(page.automatic?[el('p',{role:'status',text:t('followPendingAutomatic')})]:[]),
      el('p',{role:'alert',text:error?message(error):''}),el('p',{role:'status',text:notice?message(notice):''}),
      el('p',{text:loaded?range:t('followLoading')}),
      el('div',{class:'actions'},[
        current.previous,current.next,current.select,button(t('followPendingClear'),clear,{id:'follow-pending-clear',disabled:busy||!selected.size}),
      ]),list,...(loaded&&!data.total?[el('p',{text:t('followPendingEmpty')})]:[]),
      el('p',{role:'status',text:t('followPendingSelected').replace('{count}',selected.size)}),current.download,
    ]));
  }
  return {open,hide,render,active:()=>Boolean(page)};
}
