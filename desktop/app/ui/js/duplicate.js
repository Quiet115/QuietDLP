// The caller retains the exact download request until this prompt resolves.
export async function enqueueWithDuplicateConfirmation(request,{enqueue,ask}){
  const result=await enqueue(request);
  if(result?.status!=='duplicate')return result;
  if(!await ask(result.existing))return undefined;
  return enqueue({...request,allowDuplicate:true});
}
export function createDuplicatePrompt({el,button,t,append,returnFocus,reportError=()=>{}}){
  let active=null;
  function finish(view,answer){
    if(active!==view)return;
    active=null;view.dialog.close();view.dialog.remove();view.resolve(answer);returnFocus();
  }
  function cancel(){if(active)finish(active,false);}
  function ask(existing){
    cancel();
    return new Promise(resolve=>{
      const cancelButton=button(t('cancel'),()=>finish(view,false));
      const again=button(t('downloadAgain'),()=>finish(view,true),{class:'primary'});
      const dialog=el('dialog',{class:'duplicate-prompt','aria-labelledby':'duplicate-title','aria-describedby':'duplicate-help'},[
        el('h2',{id:'duplicate-title',text:t(existing.active===true?'duplicateActiveTitle':'duplicateTitle')}),
        el('p',{text:existing.title}),el('p',{id:'duplicate-help',text:t(existing.active===true?'duplicateActiveHelp':'duplicateHelp')}),
        el('div',{class:'actions'},[cancelButton,again]),
      ]);
      const view={dialog,resolve};active=view;
      dialog.addEventListener('close',()=>finish(view,false));
      try{append(dialog);dialog.showModal();cancelButton.focus({preventScroll:true});}
      catch{finish(view,false);reportError();}
    });
  }
  return {ask,cancel};
}
