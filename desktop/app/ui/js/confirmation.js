export function createConfirmationPrompt({el,button,t,append,returnFocus,reportError=()=>{}},id,describe){
  let active=null;
  function finish(view,answer){
    if(active!==view)return;
    active=null;
    view.dialog.close();
    view.dialog.remove();
    view.resolve(answer);
    returnFocus();
  }
  function cancel(){if(active)finish(active,false);}
  function ask(request){
    cancel();
    const description=describe(request);
    return new Promise(resolve=>{
      const cancelButton=button(t(description.confirm||description.alternate?'cancel':'close'),()=>finish(view,false));
      const confirm=description.confirm?button(t(description.confirm),()=>finish(view,true),{class:'primary'}):null;
      const secondary=description.alternate?button(t(description.alternate),()=>finish(view,'with-records')):null;
      const dialog=el('dialog',{class:'confirmation-prompt','aria-labelledby':id+'-title','aria-describedby':id+'-help'},[
        el('h2',{id:id+'-title',text:t(description.title)}),
        ...(description.subject===undefined?[]:[el('p',{text:description.subject})]),
        el('p',{id:id+'-help',text:t(description.help)}),
        ...(description.details?.length?[el('ul',{},description.details.map(text=>el('li',{text})))]:[]),
        el('div',{class:'actions'},[cancelButton,...(secondary?[secondary]:[]),...(confirm?[confirm]:[])]),
      ]);
      const view={dialog,resolve};
      active=view;
      dialog.addEventListener('close',()=>finish(view,false));
      try{append(dialog);dialog.showModal();cancelButton.focus({preventScroll:true});}
      catch{finish(view,false);reportError();}
    });
  }
  return {ask,cancel};
}

export async function requestWithLocalAddressConsent(command,request,invoke,ask){
  try{return await invoke(command,request);}
  catch(error){if(String(error)!=='local_address_consent_required')throw error;}
  if(!await ask(command,request))throw 'local_address_cancelled';
  return invoke(command,{...request,allowLocalAddress:true});
}
