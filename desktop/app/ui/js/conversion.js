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

export function createSlideshow({el,button,label,select,t,action,requestRender,onOpen,onQueued,focus}){
  let choice=null,resuming=null,galleryId=null,order=[],length=0,busy=false;

  async function choose(item=null){
    if(busy)return;
    const previous=choice?.token;
    choice=null;
    galleryId=null;
    resuming=item;
    length=item?.job?.max_audio_seconds??0;
    busy=true;
    onOpen();
    if(previous)await action('clear_slideshow',{token:previous},true);
    choice=await action('pick_slideshow');
    order=choice?.photos.map((_,index)=>index)??[];
    busy=false;
    requestRender();
    focus(choice?'slideshow-review':'choose-slideshow');
  }
  async function chooseGallery(galleryPhotoId,closeDetails){
    if(busy)return null;
    busy=true;
    let selected;
    try{
      selected=await action('pick_slideshow',{galleryPhotoId});
    }finally{
      busy=false;
    }
    if(!selected)return selected;
    choice=selected;
    galleryId=galleryPhotoId;
    order=choice.photos.map((_,index)=>index);
    resuming=null;
    length=0;
    closeDetails();
    onOpen();
    focus('slideshow-review');
    return selected;
  }
  async function changeGalleryMusic(){
    if(busy||!galleryId||!choice?.uses_original_audio)return;
    busy=true;
    requestRender();
    try{
      const selected=await action('pick_slideshow',{galleryPhotoId:galleryId,pickLocalAudio:true});
      if(selected)choice=selected;
    }finally{
      busy=false;
      requestRender();
      focus(choice.uses_original_audio?'slideshow-change-music':'slideshow-review');
    }
  }
  async function clear(){
    if(busy)return;
    const token=choice?.token;
    choice=null;
    galleryId=null;
    order=[];
    resuming=null;
    requestRender();
    focus('choose-slideshow');
    if(token)await action('clear_slideshow',{token},true);
  }
  function move(position,offset){
    if(busy)return;
    const destination=position+offset;
    if(destination<0||destination>=order.length)return;
    const index=order[position];
    [order[position],order[destination]]=[order[destination],index];
    requestRender();
    const direction=destination===0?'down':destination===order.length-1?'up':offset<0?'up':'down';
    focus('slideshow-'+direction+'-'+index);
  }
  async function start(){
    if(busy||!choice||resuming&&order.length!==resuming.job.photo_count)return;
    busy=true;
    requestRender();
    const id=await action('queue_slideshow',{token:choice.token,order,maxAudioSeconds:length,id:resuming?.id??null});
    busy=false;
    if(id){
      choice=null;
      galleryId=null;
      order=[];
      resuming=null;
      onQueued();
    }else{
      requestRender();
      focus('queue-slideshow');
    }
  }
  function render(main){
    const children=[
      el('h2',{id:'slideshow-title',text:t('slideshow')}),
      el('p',{text:t('slideshowHelp')}),
      button(t('slideshowPick'),()=>choose(resuming),{id:'choose-slideshow',disabled:busy}),
    ];
    if(resuming)children.push(el('p',{text:t('slideshowResume').replace('{count}',resuming.job.photo_count)}));
    if(choice){
      children.push(el('h3',{id:'slideshow-review',tabindex:-1,text:t('slideshowReview')}));
      children.push(el('ol',{class:'slideshow-photos'},order.map((index,position)=>{
        const name=choice.photos[index];
        return el('li',{},[el('div',{},[
          el('span',{text:name}),
          el('div',{class:'actions'},[
            button(t('slideshowUp'),()=>move(position,-1),{id:'slideshow-up-'+index,
              'aria-label':t('slideshowUpFor').replace('{name}',name),disabled:busy||position===0}),
            button(t('slideshowDown'),()=>move(position,1),{id:'slideshow-down-'+index,
              'aria-label':t('slideshowDownFor').replace('{name}',name),disabled:busy||position===order.length-1}),
          ]),
        ])]);
      })));
      const duration=select([[0,t('slideshowWhole')],...[45,30,15].map(value=>[value,value+' '+t('seconds')])],
        length,value=>{length=Number(value);});
      duration.disabled=busy||Boolean(resuming);
      const wrongCount=resuming&&order.length!==resuming.job.photo_count;
      const audioLabel=choice.uses_original_audio?'slideshowOriginalAudio':'slideshowAudio';
      children.push(el('p',{text:t(audioLabel).replace('{name}',choice.audio)}));
      if(choice.uses_original_audio){
        children.push(button(t('slideshowChangeMusic'),changeGalleryMusic,{id:'slideshow-change-music',disabled:busy}));
      }
      children.push(label('slideshowLength',duration));
      if(wrongCount)children.push(el('p',{role:'status',text:t('slideshowWrongCount')}));
      children.push(el('div',{class:'actions'},[
        button(t(resuming?'resume':'slideshowQueue'),start,{id:'queue-slideshow',class:'primary',disabled:busy||Boolean(wrongCount)}),
        button(t('clear'),clear,{disabled:busy}),
      ]));
    }
    main.append(el('section',{class:'conversion-form slideshow-form','aria-labelledby':'slideshow-title','aria-busy':String(busy)},children));
  }
  return {render,choose,chooseGallery};
}
