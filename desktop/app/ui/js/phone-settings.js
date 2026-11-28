export function createPhoneSettings({el,button,t,request}) {
  const loopback='127.0.0.1';
  const pollMs=1500;
  let section,view,host,port,offer,pairChoice,revokeId,error,revision=0;
  let visible=false,busy=false,reading=false,timer;
  let confirmReset=false;
  let reviewFocusRequested=false;
  let interfaces=[loopback];
  let interfaceWarnings=[];

  function hide() {
    if(!visible)return;
    visible=false;
    clearTimeout(timer);
    timer=null;
    offer=null;
    revokeId=null;
    confirmReset=false;
    reviewFocusRequested=false;
  }

  function schedule() {
    clearTimeout(timer);
    if(visible&&view?.running)timer=setTimeout(()=>void refresh(false),pollMs);
  }

  function apply(next) {
    const previous=view;
    view=next;
    if(next.interfaces){
      interfaces=next.interfaces;
      interfaceWarnings=next.interface_warnings??[];
    }
    host??=next.preference.host;
    port??=String(next.preference.port||'');
    if(next.pairing){
      offer=null;
      if(next.pairing.ticket!==previous?.pairing?.ticket)pairChoice=false;
    }
    if(offer&&Date.now()>=offer.expires)offer=null;
  }

  async function refresh(includeInterfaces) {
    if(reading||busy||!visible){schedule();return;}
    reading=true;
    const current=revision;
    try {
      const next=await request({action:'status',interfaces:includeInterfaces});
      if(current!==revision||!visible)return;
      const before=JSON.stringify([view?.preference,view?.running,view?.phones,view?.pairing,view?.pending,offer]);
      apply(next);
      const after=JSON.stringify([view.preference,view.running,view.phones,view.pairing,view.pending,offer]);
      if(includeInterfaces||before!==after)draw();
    } catch(failure) {
      if(visible&&current===revision){
        error=String(failure);
        if(['phone_reset_pending','phone_reset_review'].includes(error)){
          view=null;
          offer=null;
        }
        draw();
      }
    } finally {
      reading=false;
      if(reviewFocusRequested){
        reviewFocusRequested=false;
        if(visible&&document.activeElement===section){
          const heading=section.querySelector('#phone-pair-review, #phone-link-review');
          heading?.focus({preventScroll:true});
          heading?.scrollIntoView({block:'start',inline:'nearest'});
        }
      }
      schedule();
    }
  }

  async function act(operation) {
    if(busy||!visible)return;
    const source=document.activeElement?.id;
    revision++;
    error=null;
    busy=true;
    draw();
    try {
      const result=await request(operation);
      if(operation.action==='configure'||operation.action==='reset'){
        apply(result);
        host=result.preference.host;
        port=String(result.preference.port||'');
        if(!result.running)offer=null;
      } else {
        if(operation.action==='pair')offer={...result,expires:Date.now()+300000};
        apply(await request({action:'status'}));
      }
      revokeId=null;
    } catch(failure) {
      error=String(failure);
      if(operation.action==='reset'&&['phone_reset_pending','phone_reset_review'].includes(error)){
        view=null;
        offer=null;
      }
    } finally {
      if(operation.action==='reset')confirmReset=false;
      busy=false;
      if(visible){
        draw();
        const previous=source&&document.getElementById(source);
        const focused=previous&&!previous.disabled ? previous : section;
        if(document.activeElement===document.body)focused.focus({preventScroll:true});
      }
      schedule();
    }
  }

  function configure() {
    const value=port===''?0:Number(port);
    if(!Number.isInteger(value)||value<0||value>65535){
      error='phone_port_invalid';
      draw();
      document.getElementById('phone-port')?.focus();
      return;
    }
    void act({action:'configure',enabled:!view.running,host,port:value});
  }

  function actions(...children) {
    return el('div',{class:'actions'},children);
  }

  function pairReview(review) {
    return el('div',{class:'phone-review'},[
      el('h3',{id:'phone-pair-review',tabindex:-1,text:t('phoneAllowTitle').replace('{name}',()=>review.name)}),
      el('p',{text:t('phonePairSource').replace('{address}',()=>review.source)}),
      el('label',{},[
        el('input',{type:'checkbox',id:'phone-pair-ask',checked:pairChoice,disabled:busy,
          onchange:event=>pairChoice=event.target.checked}),
        el('span',{text:t('phoneAsk')}),
      ]),
      actions(
        button(t('phoneDeny'),()=>act({action:'pair_decision',ticket:review.ticket,approve:false,ask_on_pc:false}),{id:'phone-deny-pairing',disabled:busy}),
        button(t('phoneAllow'),()=>act({action:'pair_decision',ticket:review.ticket,approve:true,ask_on_pc:pairChoice}),{id:'phone-accept-pairing',disabled:busy}),
      ),
    ]);
  }

  function pairedDevices() {
    const list=el('ul',{class:'phone-list'});
    for(const phone of view.phones){
      const status=phone.has_sent_link===true?'phoneHasSentLink':phone.has_sent_link===false?'phoneNoLinksYet':'phoneLinkActivityUnknown';
      const item=el('li',{},[el('strong',{text:phone.name}),el('p',{text:t(status)})]);
      if(Number.isSafeInteger(phone.paired_at)){
        const date=new Date(phone.paired_at*1000);
        if(Number.isFinite(date.getTime())){
          const formatted=date.toLocaleDateString(document.documentElement.lang||undefined,{dateStyle:'medium'});
          item.append(el('small',{text:t('phonePairedDate').replace('{date}',()=>formatted)}));
        }
      }
      const key='phone-'+phone.id;
      if(revokeId===phone.id){
        item.append(
          el('p',{text:t('phoneRemoveConfirm').replace('{name}',()=>phone.name)}),
          actions(
            button(t('cancel'),()=>{revokeId=null;draw();document.getElementById(key+'-remove')?.focus();},{disabled:busy}),
            button(t('phoneRemove'),()=>act({action:'revoke',device_id:phone.id}),{disabled:busy,id:key+'-confirm'}),
          ),
        );
      }else{
        item.append(actions(
          el('label',{},[
            el('input',{type:'checkbox',id:key+'-mode',checked:phone.ask_on_pc,disabled:busy,
              onchange:event=>act({action:'mode',device_id:phone.id,ask_on_pc:event.target.checked})}),
            el('span',{text:t('phoneAsk')}),
          ]),
          button(t('phoneRemove'),()=>{
            revokeId=phone.id;
            draw();
            document.getElementById(key+'-confirm')?.focus();
          },{id:key+'-remove',disabled:busy,'aria-label':t('phoneRemoveLabel').replace('{name}',()=>phone.name)}),
        ));
      }
      list.append(item);
    }
    return list;
  }

  function pendingLinks() {
    const list=el('ul',{class:'phone-list'});
    for(const link of view.pending){
      const args={action:'link_decision',device_id:link.device_id,id:link.id};
      const phone=view.phones.find(phone=>phone.id===link.device_id);
      list.append(el('li',{},[
        el('p',{text:t('phoneReason_'+link.reason)}),
        ...(phone?[el('small',{text:phone.name})]:[]),
        el('p',{class:'phone-address',text:link.url}),
        actions(
          button(t('phoneDeny'),()=>act({...args,approve:false}),{disabled:busy}),
          button(t('download'),()=>act({...args,approve:true}),{disabled:busy}),
        ),
      ]));
    }
    return list;
  }

  function pairingGraphic(matrix) {
    const margin=4, scale=5;
    const size=(matrix.length+2*margin)*scale;
    const canvas=el('canvas',{width:size,height:size,role:'img','aria-label':t('phoneQr')});
    const paint=canvas.getContext('2d');
    if(!paint)return canvas;
    paint.fillStyle='white';
    paint.fillRect(0,0,size,size);
    paint.fillStyle='black';
    matrix.forEach((row,y)=>{
      for(let x=0;x<row.length;x++){
        if(row[x]==='1')paint.fillRect((x+margin)*scale,(y+margin)*scale,scale,scale);
      }
    });
    return canvas;
  }

  function draw() {
    if(!section||!visible)return;
    const previous=section.contains(document.activeElement)?document.activeElement.id:null;
    const content=[el('h2',{id:'phone-title',text:t('phoneReceiver')}),el('p',{text:t('phoneHelp')})];
    if(view) {
      const available=[...new Set([...interfaces,host])];
      const warningText=()=>interfaceWarnings.includes(host)?t('phoneInterfaceWarning'):'';
      const warning=el('p',{id:'phone-interface-warning',role:'status',text:warningText()});
      const hosts=el('select',{id:'phone-host',disabled:busy||view.running,
        'aria-describedby':'phone-interface-warning',
        onchange:event=>{
          host=event.target.value;
          warning.textContent=warningText();
        }},available.map(address=>
        el('option',{value:address,text:address===loopback?t('phoneThisComputer'):address})));
      hosts.value=host;
      content.push(
        el('div',{class:'phone-configuration'},[
          el('label',{},[el('span',{text:t('phoneAddress')}),hosts]),
          el('label',{},[el('span',{text:t('phonePort')}),
            el('input',{type:'number',id:'phone-port',min:0,max:65535,value:port,
              placeholder:t('phoneAutomatic'),disabled:busy||view.running,
              oninput:event=>port=event.target.value}),
          ]),
          button(t(view.running?'phoneTurnOff':'phoneTurnOn'),configure,{id:'phone-enable',disabled:busy}),
        ]),
        warning,
        el('p',{role:'status',text:t(view.running?(view.preference.host===loopback?'phoneLocalActive':'phoneActive'):(view.preference.enabled?'phoneNotListening':'phoneOff'))}),
      );
      if(view.running){
        content.push(button(t('phonePair'),()=>act({action:'pair'}),{id:'phone-pair',disabled:busy||!!view.pairing||view.phones.length>=5}));
        if(offer)content.push(el('div',{class:'phone-offer'},[
          pairingGraphic(offer.qr),
          el('p',{text:t('phoneCode').replace('{code}',offer.code)}),
          el('label',{},[el('span',{text:t('phonePairLink')}),
            el('input',{id:'phone-pair-link',value:offer.link,readonly:'',spellcheck:'false'}),
          ]),
        ]));
        if(view.pairing)content.push(pairReview(view.pairing));
        content.push(el('h3',{text:t('phoneDevices')}));
        content.push(el('p',{text:t('phoneInitialDestinationCheck')}));
        content.push(view.phones.length?pairedDevices():el('p',{text:t('phoneNoDevices')}));
        if(view.pending.length)content.push(el('h3',{id:'phone-link-review',tabindex:-1,text:t('phonePending')}),pendingLinks());
      }
    }else if(error){
      content.push(button(t('retry'),()=>refresh(true),{id:'phone-retry'}));
    }else{
      content.push(el('p',{role:'status',text:t('phoneReading')}));
    }
    if((view||error)&&error!=='phone_reset_review'){
      if(confirmReset){
        content.push(el('p',{id:'phone-reset-help',text:t('phoneResetConfirmHelp')}),actions(
          button(t('cancel'),()=>{confirmReset=false;draw();document.getElementById('phone-reset')?.focus();},{id:'phone-reset-cancel',disabled:busy}),
          button(t('phoneReset'),()=>act({action:'reset'}),{id:'phone-reset-confirm',disabled:busy,'aria-describedby':'phone-reset-help'}),
        ));
      }else{
        content.push(button(t(error==='phone_reset_pending'?'phoneResetRetry':'phoneReset'),()=>{
          confirmReset=true;
          draw();
          document.getElementById('phone-reset-cancel')?.focus();
        },{id:'phone-reset',disabled:busy}));
      }
    }
    if(error)content.push(el('p',{role:'alert',text:t(error)}));
    section.replaceChildren(...content);
    if(previous){
      const control=document.getElementById(previous);
      if(control&&!control.disabled)control.focus({preventScroll:true});
    }
  }

  function render(target) {
    const opening=!visible;
    visible=true;
    section??=el('section',{class:'phone-settings',id:'setting-phone_receiver',tabindex:-1,'aria-labelledby':'phone-title'});
    target.append(section);
    draw();
    if(opening)void refresh(true);
  }

  function focusReview() {
    if(!visible)return;
    reviewFocusRequested=true;
    section.focus({preventScroll:true});
    section.scrollIntoView({block:'start',inline:'nearest'});
    if(!reading)void refresh(false);
  }

  return {render,hide,focusReview};
}
