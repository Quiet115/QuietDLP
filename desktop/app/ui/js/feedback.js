function validReport(value){
  if(!value||typeof value.diagnostic!=='string'||value.diagnostic.length>2048||typeof value.body!=='string'||value.body.length>8192||typeof value.url!=='string'||value.url.length>2000)return false;
  try{const url=new URL(value.url);return url.origin==='https://github.com'&&url.pathname==='/Quiet115/QuietDLP/issues/new'&&!url.username&&!url.password&&!url.hash;}catch{return false;}
}
export function createFeedback({el,button,label,t,getLanguage,prepare,copy,open,requestRender,announce=()=>{}}){
  let report=null,language=null,busy=false,error=null,notice=null,generation=0,active=null;
  function hide(){generation++;active=null;}
  function render(target){
    if(language!==getLanguage()){language=getLanguage();report=null;error=null;notice=null;}
    const view={generation:++generation,controls:[]};active=view;
    const feedback=el('p',{role:'status','aria-live':'polite','aria-atomic':'true',text:error?t(error):notice?t(notice):''});
    const lock=()=>{busy=true;error=null;notice=null;feedback.textContent='';section.setAttribute('aria-busy','true');for(const control of view.controls)control.disabled=true;};
    const build=async kind=>{
      if(active!==view||view.generation!==generation||busy)return;
      lock();
      report=null;
      try{
        const result=await prepare(kind);
        if(active!==view||view.generation!==generation)return;
        if(result?.error)error=result.error;
        else if(validReport(result?.value)){report={...result.value,kind};notice='feedbackPrepared';}
        else error='feedback_unavailable';
      }catch{if(active===view)error='feedback_unavailable';}
      finally{busy=false;if(active){requestRender();announce(error?t(error):notice?t(notice):'');}}
    };
    const actOnReport=async (operation,success,failure)=>{
      if(active!==view||view.generation!==generation||busy||!report)return;
      const reviewed=report;
      lock();
      try{await operation(reviewed);if(active===view)notice=success;}
      catch(problem){if(active===view)error=problem==='feedback_report_changed'?problem:failure;}
      finally{busy=false;if(active){requestRender();announce(error?t(error):notice?t(notice):'');}}
    };
    const copyValue=key=>actOnReport(reviewed=>copy(reviewed[key]),'copied','clipboardUnavailable');
    const bug=button(t('feedbackBug'),()=>build('bug'),{id:'feedback-prepare-bug',disabled:busy}),suggestion=button(t('feedbackSuggestion'),()=>build('suggestion'),{id:'feedback-prepare-suggestion',disabled:busy});
    const section=el('section',{class:'feedback','aria-busy':String(busy)},[el('h2',{text:t('feedback')}),el('p',{text:t('feedbackReviewHelp')}),el('div',{class:'actions'},[bug,suggestion]),feedback]);
    view.controls.push(bug,suggestion);
    if(report){
      const diagnostic=el('textarea',{rows:5,readonly:'','aria-describedby':'feedback-diagnostic-help'});diagnostic.value=report.diagnostic;
      const url=el('textarea',{rows:3,readonly:'','aria-describedby':'feedback-report-help'});url.value=report.url;
      const body=el('textarea',{rows:12,readonly:''});body.value=report.body;
      const copyDiagnostic=button(t('copyDiagnostic'),()=>copyValue('diagnostic'),{id:'feedback-copy-diagnostic',disabled:busy});
      const copyUrl=button(t('copyReportLink'),()=>copyValue('url'),{id:'feedback-copy-link',disabled:busy});
      const openReport=button(t('feedbackOpenBrowser'),()=>actOnReport(
        ({kind,url})=>open(kind,url),'feedbackOpened','feedback_open_failed',
      ),{id:'feedback-open-browser',disabled:busy});
      view.controls.push(copyDiagnostic,copyUrl,openReport);
      section.append(el('p',{id:'feedback-diagnostic-help',text:t('diagnosticAllowlist')}),...(report.windows_version_available?[]:[el('p',{text:t('windowsVersionUnavailable')})]),label('diagnosticPreview',diagnostic),copyDiagnostic,
        el('details',{},[el('summary',{text:t('feedbackBodyPreview')}),label('feedbackBody',body)]),el('p',{id:'feedback-report-help',text:t('feedbackManualLink')}),label('feedbackReportLink',url),el('div',{class:'actions'},[openReport,copyUrl]));
    }
    target.append(section);
  }
  return{render,hide};
}
