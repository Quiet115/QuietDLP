import {parseGroupLinks} from './model.js';
import {playlistSelection} from './model.js';

export function createPlaylistSelection({el,button,label,t,inspect,requestRender,onSelection}){
  let address='',list=null,selected=[],loading=false,error=null,version=0,active=null;
  function hide(){version++;active=null;}
  function render(target){
    const view={version:++version};active=view;
    const source=el('input',{type:'url',value:address,maxlength:8192,'aria-describedby':'playlist-help',oninput:event=>{
      if(active!==view)return;address=event.target.value;list=null;selected=[];error=null;version++;view.version=version;
      view.results.replaceChildren();view.feedback.textContent='';view.load.disabled=loading||!address.trim();
    }});
    const load=button(t(loading?'playlistLoading':'inspectPlaylist'),async()=>{
      if(active!==view||loading||!address.trim())return;
      let url;try{const urls=parseGroupLinks(address);if(urls.length!==1)throw Error('invalid_group');[url]=urls;}catch(problem){error=problem.message;view.feedback.textContent=t(error);return;}
      const token=++version;view.version=token;loading=true;error=null;view.feedback.textContent='';source.disabled=true;load.disabled=true;
      try{
        const result=await inspect(url);
        if(token!==version||active!==view)return;
        if(result?.error)error=result.error;
        else{
          const value=result?.value?.playlist;
          if(!value||!Array.isArray(value.entries)||value.entries.length<2||value.entries.length>1000)error='playlistUnavailable';
          else{playlistSelection(value,[0]);list=value;selected=[];}
        }
      }catch(problem){if(token===version&&active===view)error=problem.message==='invalid_group'?'playlistUnavailable':'unknownError';}
      finally{loading=false;if(active)requestRender();}
    },{disabled:loading||!address.trim()});
    const feedback=el('p',{role:'alert',text:error?t(error):''}),results=el('div');
    view.load=load;view.feedback=feedback;view.results=results;
    if(list){
      const chosen=el('select',{multiple:'',size:8,'aria-describedby':'playlist-selection-help',disabled:loading,onchange:event=>{
        if(active!==view||loading)return;selected=[...event.target.selectedOptions].map(option=>Number(option.value));update();
      }});
      list.entries.forEach((entry,index)=>{const option=el('option',{value:index,text:`${index+1}. ${entry.title||entry.url}`});option.selected=selected.includes(index);chosen.append(option);});
      const count=el('p',{role:'status','aria-live':'polite','aria-atomic':'true'});
      const use=button(t('usePlaylistSelection'),()=>{
        if(active!==view||loading)return;
        try{const result=playlistSelection(list,selected);onSelection(result);list=null;selected=[];requestRender();}catch(problem){feedback.textContent=t(problem.message);}
      },{disabled:loading||!selected.length});
      const update=()=>{count.textContent=t('playlistSelectedCount').replace('{selected}',selected.length).replace('{total}',list.entries.length);use.disabled=loading||!selected.length;};
      const choose=enabled=>{if(active!==view||loading)return;selected=enabled?list.entries.map((_,index)=>index):[];for(const option of chosen.children)option.selected=selected.includes(Number(option.value));update();};
      update();
      results.append(el('h3',{text:list.title||t('playlist')}),...(list.overflow?[el('p',{role:'alert',text:t('playlistOverflow')})]:[]),el('p',{id:'playlist-selection-help',text:t('playlistSelectionHelp')}),
        label('playlistEntries',chosen),count,el('div',{class:'actions'},[button(t('selectAll'),()=>choose(true),{disabled:loading}),button(t('selectNone'),()=>choose(false),{disabled:loading}),use]));
    }
    target.append(el('section',{class:'playlist'},[el('h3',{text:t('playlist')}),el('p',{id:'playlist-help',text:t('playlistHelp')}),label('playlistLink',source),load,feedback,results]));
  }
  return {render,hide};
}

export function createGroups({el,button,label,select,t,request,getModes,requestRender,onQueued,inspectPlaylist=null}){
  let text='',title='',mode='',allowDuplicates=false,busy=false,error=null,generation=0;
  const playlist=inspectPlaylist?createPlaylistSelection({el,button,label,t,inspect:inspectPlaylist,requestRender,onSelection:value=>{text=value.urls.join('\n');title=value.title;allowDuplicates=false;error=null;}}):null;
  function hide(){generation++;playlist?.hide();}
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
    if(playlist){const container=el('div');playlist.render(container);target.append(container);}
    target.append(el('section',{class:'groups'},[el('h2',{text:t('groups')}),el('p',{id:'group-help',text:t('groupHelp')}),form]));
  }
  return {render,hide};
}
export async function requestGroupControl(group,operation,confirm,invoke){
  if(operation==='cancel'&&!await confirm(group.title))return null;
  return invoke({groupId:group.id,operation});
}
