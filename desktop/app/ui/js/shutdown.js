// Exit owns this view until the native side confirms the queue was saved.
export function createShutdown({el,button,t,request,requestRender}){
  let phase='open',requesting=false;
  const active=()=>phase!=='open';
  function accept(value){
    if(!value||!['saving','failed','ready'].includes(value.phase))return;
    phase=value.phase==='ready'?'saving':value.phase;
    requestRender();
  }
  async function retry(){
    if(phase!=='failed'||requesting)return;
    requesting=true;phase='saving';requestRender();
    try{await request();}
    catch{phase='failed';}
    finally{requesting=false;if(phase==='failed')requestRender();}
  }
  function render(target){
    if(!active())return;
    const failed=phase==='failed';
    const heading=el('h1',{id:'shutdown-title',text:t(failed?'shutdownFailed':'shutdownSaving')});
    const main=el('main',{class:'shutdown-view',tabindex:'-1','aria-labelledby':'shutdown-title'},[
      heading,el('p',{role:failed?'alert':'status',text:t(failed?'shutdownRecovery':'shutdownSavingHelp')}),
    ]);
    let control;
    if(failed){control=button(t('shutdownRetry'),retry,{id:'shutdown-retry',class:'primary',disabled:requesting});main.append(control);}
    target.append(main);
    (control&&!control.disabled?control:main).focus({preventScroll:true});
  }
  return{active,accept,render};
}
