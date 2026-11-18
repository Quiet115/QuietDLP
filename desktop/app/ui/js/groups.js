import {parseGroupLinks} from './model.js';

export function createGroups({el,button,label,select,t,request,getModes,requestRender,onQueued}){
  let text='',title='',mode='',allowDuplicates=false,busy=false,error=null,generation=0;
  function hide(){generation++;}
  function render(target){
    const current=++generation,controls=[];
    const feedback=el('p',{role:'alert',text:error?t(error):''}),count=el('p',{role:'status','aria-live':'polite','aria-atomic':'true'});
    const submit=button(t(busy?'groupQueuing':'queueGroup'),()=>{},{type:'submit',disabled:busy});
    const updateCount=()=>{
      let urls=[];try{urls=parseGroupLinks(text);count.textContent=t('groupCount').replace('{count}',urls.length);}catch(problem){count.textContent=text.trim()?t(problem.message):t('groupEmpty');}
      submit.disabled=busy||!urls.length;
    };
    const links=el('textarea',{rows:6,maxlength:262144,'aria-describedby':'group-help group-count',disabled:busy,oninput:event=>{if(current!==generation||busy)return;text=event.target.value;error=null;feedback.textContent='';updateCount();}});links.value=text;
    const name=el('input',{type:'text',value:title,maxlength:200,disabled:busy,oninput:event=>{if(current===generation&&!busy)title=event.target.value;}});
    const modes=getModes().filter(mode=>mode.quality);
    const quality=select([['',t('groupUseDefaults')],...modes.map(mode=>[mode.id,t(mode.labelKey)])],mode,value=>{if(current===generation&&!busy)mode=value;});quality.disabled=busy;
    const duplicates=el('input',{type:'checkbox',checked:allowDuplicates,disabled:busy,onchange:event=>{if(current===generation&&!busy)allowDuplicates=event.target.checked;}});
    controls.push(links,name,quality,duplicates,submit);count.setAttribute('id','group-count');
    const form=el('form',{'aria-busy':String(busy),onsubmit:async event=>{
      event.preventDefault();if(current!==generation||busy)return;
      let urls;try{urls=parseGroupLinks(text);}catch(problem){error=problem.message;feedback.textContent=t(error);return;}
      const args={urls,title:title.trim()||t('groupDefaultTitle'),mode:mode||null,allowDuplicates};
      busy=true;error=null;feedback.textContent='';form.setAttribute('aria-busy','true');for(const control of controls)control.disabled=true;
      try{
        const result=await request(args);
        if(result?.error)error=result.error;
        else if(Array.isArray(result?.value?.ids)&&result.value.ids.length===urls.length){text='';title='';allowDuplicates=false;onQueued(result.value);}
        else error='unknownError';
      }catch{error='unknownError';}
      finally{busy=false;requestRender();}
    }},[label('groupLinks',links),count,label('groupTitle',name),label('groupQuality',quality),label('groupAllowDuplicates',duplicates),feedback,submit]);
    updateCount();
    target.append(el('section',{class:'groups'},[el('h2',{text:t('groups')}),el('p',{id:'group-help',text:t('groupHelp')}),form]));
  }
  return {render,hide};
}
