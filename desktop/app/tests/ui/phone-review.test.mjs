import assert from 'node:assert/strict';
import test from 'node:test';
import {createPhoneSettings} from '../../ui/js/phone-settings.js';
import {languages} from '../../ui/js/model.js';

class Element {
  constructor(tag, {id, disabled, text, onchange}={}, children=[]) {
    this.tag=tag;
    this.id=id;
    this.disabled=disabled;
    this.text=text;
    this.textContent=text;
    this.onchange=onchange;
    this.children=children;
  }

  append(...children) { this.children.push(...children); }
  replaceChildren(...children) { this.children=children; }
  focus() { document.activeElement=this; }
  scrollIntoView(options) { this.scroll=options; }
  contains(element) { return this===element||this.children.some(child=>child.contains(element)); }

  find(ids) {
    if(ids.includes(this.id))return this;
    for(const child of this.children){
      const match=child.find(ids);
      if(match)return match;
    }
  }

  querySelector(selectors) {
    return this.find(selectors.split(', ').map(selector=>selector.slice(1)));
  }
}

test('opening the phone notice focuses the first review after reading status, without stealing later focus', async () => {
  const phoneName="Test phone $& $' $` $$";
  for(const scenario of ['pairing','link','moved']){
    const root=new Element('main');
    const outside=new Element('button');
    globalThis.document={activeElement:outside,getElementById:id=>root.find([id])};
    let receiveStatus;
    const phone=createPhoneSettings({
      el:(...args)=>new Element(...args),
      button:(text,click,attrs)=>Object.assign(new Element('button',{text,...attrs}),{click}),
      t:key=>languages.en[key],
      request:()=>new Promise(resolve=>{receiveStatus=resolve;}),
    });
    try{
      phone.render(root);
      phone.focusReview();
      assert.equal(document.activeElement.id,'setting-phone_receiver');
      if(scenario==='moved')outside.focus();
      receiveStatus({
        preference:{enabled:true,host:'127.0.0.1',port:0},
        running:true,
        phones:[],
        pairing:scenario==='pairing'?{ticket:'fixture',name:phoneName,source:'127.0.0.1'}:null,
        pending:[{device_id:'device',id:'link',url:'https://example.invalid',reason:'ask_on_pc'}],
      });
      await Promise.resolve();
      if(scenario==='moved')assert.equal(document.activeElement,outside);
      else{
        assert.equal(document.activeElement.id,scenario==='pairing'?'phone-pair-review':'phone-link-review');
        assert.equal(document.activeElement.scroll.block,'start');
        if(scenario==='pairing')assert.ok(document.activeElement.text.includes(phoneName));
      }
    }finally{
      phone.hide();
      delete globalThis.document;
    }
  }
});

test('paired phones distinguish older records, phones without links, and phones that sent a link', async () => {
  for(const language of ['en','es']){
    const root=new Element('main');
    const languagesOfTest={
      en:['Link activity unknown','No links received yet','Has sent links'],
      es:['Actividad de envío desconocida','Aún no ha enviado enlaces','Ha enviado enlaces'],
    };
    const phones=[
      {id:'old',name:'Old',ask_on_pc:false},
      {id:'new',name:'New',ask_on_pc:true,paired_at:1704153600,has_sent_link:false},
      {id:'sent',name:'Sent',ask_on_pc:false,has_sent_link:true},
    ];
    const phone=createPhoneSettings({
      el:(...args)=>new Element(...args),
      button:(text,click,attrs)=>Object.assign(new Element('button',{text,...attrs}),{click}),
      t:key=>languages[language][key],
      request:async()=>({
        preference:{enabled:true,host:'127.0.0.1',port:0},running:true,phones,pending:[],
      }),
    });
    globalThis.document={getElementById:id=>root.find([id]),documentElement:{lang:language}};
    try{
      phone.render(root);
      await Promise.resolve();
      const textOf=node=>[node.text,...node.children.flatMap(textOf)].filter(Boolean);
      const rows=textOf(root);
      for(const status of languagesOfTest[language])assert.ok(rows.includes(status));
      assert.ok(rows.some(text=>text.includes('2024')));
    }finally{
      phone.hide();
      delete globalThis.document;
    }
  }
});

test('selecting a public or unidentified Windows network describes the risk beside the address', async () => {
  const root=new Element('main');
  globalThis.document={getElementById:id=>root.find([id])};
  const phone=createPhoneSettings({
    el:(...args)=>new Element(...args),
    button:(text,click,attrs)=>Object.assign(new Element('button',{text,...attrs}),{click}),
    t:key=>languages.en[key]??key,
    request:async()=>({
      preference:{enabled:false,host:'127.0.0.1',port:0},
      running:false,
      phones:[],
      pending:[],
      interfaces:['127.0.0.1','192.168.1.20','100.64.0.5'],
      interface_warnings:['100.64.0.5'],
    }),
  });
  try{
    phone.render(root);
    await Promise.resolve();
    const address=root.find(['phone-host']);
    const warning=root.find(['phone-interface-warning']);
    assert.equal(warning?.textContent,'');
    address.onchange({target:{value:'100.64.0.5'}});
    assert.match(warning.textContent,/public or unidentified/i);
    address.onchange({target:{value:'192.168.1.20'}});
    assert.equal(warning.textContent,'');
  }finally{
    phone.hide();
    delete globalThis.document;
  }
});

test('reset defaults to cancel and an interrupted reset offers an explicit retry', async () => {
  const root=new Element('main');
  globalThis.document={getElementById:id=>root.find([id])};
  const initial={preference:{enabled:true,host:'127.0.0.1',port:7356},running:true,phones:[],pending:[]};
  let resets=0;
  const phone=createPhoneSettings({
    el:(...args)=>new Element(...args),
    button:(text,click,attrs)=>Object.assign(new Element('button',{text,...attrs}),{click}),
    t:key=>languages.en[key]??key,
    request:async operation=>{
      if(operation.action!=='reset')return initial;
      if(++resets===1)throw 'phone_reset_pending';
      return {...initial,preference:{...initial.preference,enabled:false,port:0},running:false};
    },
  });
  try{
    phone.render(root);
    await Promise.resolve();
    root.find(['phone-reset']).click();
    assert.equal(document.activeElement.id,'phone-reset-cancel');
    root.find(['phone-reset-cancel']).click();
    assert.equal(resets,0);
    assert.equal(document.activeElement.id,'phone-reset');
    root.find(['phone-reset']).click();
    root.find(['phone-reset-confirm']).click();
    await Promise.resolve();
    assert.equal(resets,1);
    assert.equal(root.find(['phone-pair']),undefined);
    assert.equal(root.find(['phone-reset']).textContent,languages.en.phoneResetRetry);
    root.find(['phone-reset']).click();
    root.find(['phone-reset-confirm']).click();
    await Promise.resolve();
    assert.equal(resets,2);
    assert.equal(root.find(['phone-enable']).textContent,languages.en.phoneTurnOn);
  }finally{
    phone.hide();
    delete globalThis.document;
  }
});
