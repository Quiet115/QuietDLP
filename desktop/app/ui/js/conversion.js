export function conversionLabel(target,t){
  const q=target.quality,format=target.ext.toUpperCase();
  if(q.kind==='audio'){
    const bitrate=q.audio_format==='m4a'?256:q.audio_bitrate;
    return q.audio_format.toUpperCase()+(bitrate?` · ${bitrate} kb/s`:'');
  }
  if(['v-mkv','v-mp4-copy'].includes(target.id))return format+' · '+t('conversionCopy');
  if(target.id==='v-gif')return 'GIF';
  const codec=target.id==='v-webm'?' VP9':' H.264';
  return format+codec+(q.height?' · '+q.height+'p':'')+' · '+t('conversionReencode');
}
export function conversionWarnings(target){
  if(!target)return [];
  const warning={slow:'conversionSlow',bigger_without_improvement:'conversionLossless',lossy_generation:'conversionLossy'}[target.warning];
  return [warning,
    target.id==='v-gif'?'conversionGifLimit':null].filter(Boolean);
}

// The UI holds only a native token and descriptive metadata. All file access and
// the fixed conversion command are owned by Rust.
export function createConversion({el,button,label,select,t,action,requestRender,onOpen,onQueued}){
  let choice=null,targetId='',resuming=null,busy=false;
  const focus=id=>document.getElementById(id)?.focus({preventScroll:true});
  async function clear(){
    if(busy)return;
    const token=choice?.token;choice=null;resuming=null;targetId='';
    requestRender();focus('choose-local');
    if(token)await action('clear_local_input',{token},true);
  }
  async function choose(item=null){
    if(busy)return;
    busy=true;
    const old=choice?.token;choice=null;targetId='';resuming=item;
    onOpen();
    if(old)await action('clear_local_input',{token:old},true);
    const result=await action('pick_local_input');
    busy=false;
    if(result){choice=result;targetId=item?.job?.target??result.targets[0]?.id??'';}
    requestRender();focus(choice?'control-conversionTarget':'choose-local');
  }
  async function start(){
    if(busy||!choice?.targets.some(target=>target.id===targetId))return;
    busy=true;requestRender();
    const result=await action(resuming?'reselect_local':'enqueue_local',
      resuming?{token:choice.token,id:resuming.id}:{token:choice.token,target:targetId});
    busy=false;
    if(result!==undefined){choice=null;resuming=null;targetId='';onQueued();}
    else{requestRender();focus('start-conversion');}
  }
  function render(main){
    const section=el('section',{class:'conversion-form','aria-labelledby':'conversion-title','aria-busy':String(busy)},[
      el('h2',{id:'conversion-title',text:t('convert')}),
      el('p',{id:'conversion-help',text:t('conversionHelp')}),
      button(t(busy?'choosingLocalFile':'chooseLocalFile'),()=>choose(resuming),{id:'choose-local',disabled:busy}),
    ]);
    if(resuming)section.append(el('p',{text:t('conversionResume').replace('{title}',resuming.title)}));
    if(choice){
      section.append(el('h3',{text:choice.title}));
      if(choice.warning)section.append(el('p',{role:'note',text:t(choice.warning)}));
      const details=[];
      if(choice.info.width&&choice.info.height)details.push(choice.info.width+' × '+choice.info.height);
      if(Number.isFinite(choice.info.duration_ms))details.push(Math.round(choice.info.duration_ms/1000)+' '+t('seconds'));
      if(details.length)section.append(el('p',{text:details.join(' · ')}));
      const target=choice.targets.find(target=>target.id===targetId);
      const control=select(choice.targets.map(target=>[target.id,conversionLabel(target,t)]),targetId,
        value=>{targetId=value;requestRender();});
      control.disabled=busy||Boolean(resuming);control.setAttribute('aria-describedby','conversion-help');
      section.append(label('conversionTarget',control));
      if(!target)section.append(el('p',{role:'status',text:t('incompatible_conversion_target')}));
      const warnings=el('div',{'aria-live':'polite'});
      for(const key of conversionWarnings(target))warnings.append(el('p',{text:t(key)}));
      section.append(warnings,el('div',{class:'actions'},[
        button(t(resuming?'reselectLocalFile':'startConversion'),start,{id:'start-conversion',class:'primary',disabled:busy||!target}),
        button(t('clear'),clear,{disabled:busy}),
      ]));
    }
    main.append(section);
  }
  return {render,choose,clear};
}
