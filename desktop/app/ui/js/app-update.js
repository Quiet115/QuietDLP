import {remainingNotice} from './model.js';

const networkErrors=new Set(['waiting_connection','waiting_unmetered','network_cost_unknown','network_status_unknown']);
const checkErrors=new Set([...networkErrors,'app_update_isolated','app_update_busy']);

function renderNotes(el,blocks){
  const nodes=[];
  let list=null;
  const renderSpan=span=>{
    if(span.style==='bold_italic')return el('strong',{},[el('em',{text:span.text})]);
    const tag=span.style==='bold'?'strong':span.style==='italic'?'em':span.style==='code'?'code':'span';
    return el(tag,{text:span.text});
  };
  for(const block of blocks){
    if(block.type==='item'){
      if(!list){
        list=el('ul',{class:'release-note-list',role:'list'});
        nodes.push(list);
      }
      const depth=Math.min(3,Math.max(0,block.depth));
      list.append(el('li',{'data-depth':depth},[
        el('span',{class:'release-note-marker',text:block.marker}),
        el('span',{},block.spans.map(renderSpan)),
      ]));
      continue;
    }
    list=null;
    if(block.type==='heading'){
      const level=Math.min(5,Math.max(3,block.level+2));
      nodes.push(el('h'+level,{},block.spans.map(renderSpan)));
    }else if(block.type==='paragraph'){
      nodes.push(el('p',{},block.spans.map(renderSpan)));
    }else if(block.type==='code'){
      nodes.push(el('pre',{},[el('code',{text:block.text})]));
    }else if(block.type==='rule'){
      nodes.push(el('hr'));
    }
  }
  return nodes;
}

export function createAppUpdate({el,t,check,requestRender,announce=()=>{},allowSimulation=()=>false,onSimulate=()=>false,
  allowStartupCheck=()=>false,onStartupUpdate=()=>{},
}){
  let busy=false,result,error=null,renderCount=0,simulated=false;
  let startupChecked=false,manualChecks=0;
  const statusText=()=>{
    if(busy)return t('appUpdateChecking');
    if(error)return t(error);
    if(result===null)return t('appUpdateCurrent');
    return result?t('appUpdateFound').replace('{version}',result.version):'';
  };
  function announceState(){
    requestRender();
    announce(statusText());
  }
  async function checkOnStartup(){
    if(startupChecked||manualChecks||!allowStartupCheck())return;
    startupChecked=true;
    let candidate;
    try{candidate=await check(true);}catch{return;}
    if(!candidate||manualChecks||!allowStartupCheck())return;
    result=candidate;
    requestRender();
    onStartupUpdate(candidate);
  }
  function render(target){
    const view=++renderCount;
    const checkButton=el('button',{id:'check-app-update',type:'button',text:t('appUpdateCheckNow'),'aria-disabled':String(busy),onclick:async()=>{
      if(busy||view!==renderCount||target.isConnected===false)return;
      manualChecks++;
      busy=true;
      result=undefined;
      error=null;
      announceState();
      try{
        result=await check(false);
      }catch(reason){
        error=checkErrors.has(reason)?reason:'app_update_failed';
      }finally{
        busy=false;
        announceState();
      }
    }});
    const section=el('section',{class:'app-update','aria-labelledby':'desktop-update-title'},[
      el('h2',{id:'desktop-update-title',text:t('appUpdateTitle')}),
      checkButton,
      el('p',{text:statusText()}),
    ]);
    if(allowSimulation()){
      const simulate=el('button',{id:'simulate-app-update',type:'button',text:t('appUpdateSimulate'),'aria-disabled':String(simulated),onclick:()=>{
        if(simulated||view!==renderCount||target.isConnected===false||!allowSimulation())return;
        if(onSimulate()===false)return;
        simulated=true;
        simulate.setAttribute('aria-disabled','true');
      }});
      section.append(simulate);
    }
    if(result?.notes.length){
      section.append(el('div',{class:'release-notes'},renderNotes(el,result.notes)));
    }
    target.append(section);
  }
  return {render,checkOnStartup};
}

export function createUpdateNotice({
  el,t,host,announce,hasFocus,restoreFocus,
  now=()=>performance.now(),schedule=setTimeout,cancel=clearTimeout,
}){
  let started=null,visible=null,timer=null;

  function dismiss(afterDismiss){
    if(!visible)return;
    const restore=hasFocus();
    if(timer!==null)cancel(timer);
    timer=null;
    visible=null;
    host.replaceChildren();
    announce('');
    try{afterDismiss?.();}finally{if(restore)restoreFocus();}
  }

  function waitForExpiry(){
    const remaining=remainingNotice(started,now());
    if(remaining===0)dismiss();
    else timer=schedule(waitForExpiry,remaining);
  }

  function refresh(){
    if(!visible)return;
    if(remainingNotice(started,now())===0){
      dismiss();
      return;
    }
    visible.title.textContent=t('appUpdateNoticeAvailable');
    visible.install.textContent=t(visible.actionLabel);
    visible.close.textContent=t('close');
    visible.ring.setAttribute('aria-label',t('appUpdateNoticeTimer'));
  }

  function show(installAction,actionLabel='appUpdateNoticeInstall'){
    if(started!==null)return false;
    started=now();
    const title=el('p',{id:'app-update-notice-title'});
    const ring=el('span',{class:'update-notice-ring',role:'img'});
    const install=el('button',{id:'install-from-app-update-notice',type:'button',class:'primary',onclick:()=>{
      const expired=remainingNotice(started,now())===0;
      dismiss(expired?undefined:installAction);
    }});
    const close=el('button',{id:'close-app-update-notice',type:'button',onclick:()=>dismiss()});
    visible={title,ring,install,close,actionLabel};
    host.replaceChildren(el('section',{class:'update-notice','aria-labelledby':'app-update-notice-title'},[
      el('div',{class:'update-notice-message'},[ring,title]),
      el('div',{class:'update-notice-actions'},[install,close]),
    ]));
    refresh();
    waitForExpiry();
    announce(title.textContent);
    return true;
  }
  return {show,refresh};
}
