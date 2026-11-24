import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {conversionLabel,conversionWarnings,createSlideshow} from '../../ui/js/conversion.js';
import {languages} from '../../ui/js/model.js';
import {rowActions} from '../../ui/js/model.js';
test('a pending publication is recovered before asking for another source selection',()=>{
  const item={state:'failed',job:{kind:'conversion'},pending_publication:{}};
  assert.deepEqual(rowActions(item),['resume']);
  assert.deepEqual(rowActions({...item,pending_publication:null}),['reselectLocalFile','cancel','hide_history_entry']);
  assert.deepEqual(rowActions({...item,state:'processing'}),['pause','cancel']);
  assert.deepEqual(rowActions({...item,state:'done'}),[]);
  assert.deepEqual(rowActions({...item,job:{kind:'slideshow'}}),['resume']);
  assert.deepEqual(rowActions({...item,job:{kind:'slideshow'},pending_publication:null}),
    ['reselectSlideshow','cancel','hide_history_entry']);
});

function slideshowFixture(galleryChoice){
  const el=(tag,attrs={},children=[])=>({tag,attrs,children,append(...nodes){children.push(...nodes);}});
  const list=node=>[node,...node.children.flatMap(list)];
  let view,queued=0;
  const calls=[];
  const slideshow=createSlideshow({
    el,button:(text,onclick,attrs)=>el('button',{text,onclick,...attrs}),
    label:(key,input)=>el('label',{key},[input]),
    select:(options,value,change)=>el('select',{options,value,change}),
    t:key=>languages.es[key],focus:()=>{},onOpen:render,requestRender:render,onQueued:()=>queued++,
    action:async(command,args)=>{
      calls.push({command,args});
      if(command==='pick_slideshow')return args?.galleryPhotoId
        ?(args.pickLocalAudio?{token:'replacement',photos:galleryChoice.photos,audio:'Otra canción'}:galleryChoice)
        :{token:'local-1',photos:['Rojo','Azul'],audio:'Tono'};
      if(command==='queue_slideshow')return 'job-1';
    },
  });
  function render(){view=el('main');slideshow.render(view);}
  render();
  return {slideshow,calls,get queued(){return queued;},get nodes(){return list(view);},
    find:id=>list(view).find(node=>node.attrs.id===id)};
}

test('a reviewed photo order and duration go to native code only when queued',async()=>{
  const f=slideshowFixture();
  await f.find('choose-slideshow').attrs.onclick();
  assert.deepEqual(f.calls.map(call=>call.command),['pick_slideshow']);
  f.find('slideshow-up-1').attrs.onclick();
  assert.deepEqual(f.nodes.filter(node=>node.tag==='li').map(node=>node.children[0].children[0].attrs.text),['Azul','Rojo']);
  f.nodes.find(node=>node.tag==='select').attrs.change('30');
  await f.find('queue-slideshow').attrs.onclick();
  assert.deepEqual(f.calls.at(-1),{command:'queue_slideshow',args:{token:'local-1',order:[1,0],maxAudioSeconds:30,id:null}});
  assert.equal(f.queued,1);
});

test('resuming a slideshow keeps its duration and requires the original photo count',async()=>{
  const f=slideshowFixture();
  const item={id:'previous',job:{kind:'slideshow',photo_count:3,max_audio_seconds:45}};
  await f.slideshow.choose(item);
  assert.equal(f.find('queue-slideshow').attrs.disabled,true);
  await f.find('queue-slideshow').attrs.onclick();
  assert.equal(f.calls.length,1);
  await f.slideshow.choose({...item,job:{...item.job,photo_count:2}});
  assert.equal(f.nodes.find(node=>node.tag==='select').attrs.value,45);
  await f.find('queue-slideshow').attrs.onclick();
  assert.deepEqual(f.calls.at(-1),{command:'queue_slideshow',args:{token:'local-1',order:[0,1],maxAudioSeconds:45,id:'previous'}});
});

test('a slideshow from History reviews the gallery order and keeps an existing draft on cancel',async()=>{
  const f=slideshowFixture({token:'gallery-2',photos:['Ámbar','Violeta'],audio:'Tono'});
  await f.slideshow.chooseGallery('registered-photo',()=>{});
  assert.deepEqual(f.calls,[{command:'pick_slideshow',args:{galleryPhotoId:'registered-photo'}}]);
  assert.deepEqual(f.nodes.filter(node=>node.tag==='li').map(node=>node.children[0].children[0].attrs.text),['Ámbar','Violeta']);
  await f.find('queue-slideshow').attrs.onclick();
  assert.deepEqual(f.calls.at(-1),{command:'queue_slideshow',args:{token:'gallery-2',order:[0,1],maxAudioSeconds:0,id:null}});
  const canceled=slideshowFixture(null);
  await canceled.slideshow.choose();
  assert.equal(await canceled.slideshow.chooseGallery('registered-photo',()=>assert.fail('Canceled picker changed page')),null);
  await canceled.find('queue-slideshow').attrs.onclick();
  assert.equal(canceled.calls.at(-1).args.token,'local-1');
});

test('the gallery reviews its original music and can replace it without losing photo order',async()=>{
  const f=slideshowFixture({token:'original',photos:['Ámbar','Violeta'],audio:'Canción',uses_original_audio:true});
  await f.slideshow.chooseGallery('registered-photo',()=>{});
  assert.ok(f.nodes.some(node=>node.attrs.text==='Música original · Canción'));
  f.find('slideshow-up-1').attrs.onclick();
  await f.find('slideshow-change-music').attrs.onclick();
  assert.deepEqual(f.calls.slice(1),[
    {command:'pick_slideshow',args:{galleryPhotoId:'registered-photo',pickLocalAudio:true}},
  ]);
  assert.ok(f.nodes.some(node=>node.attrs.text==='Música · Otra canción'));
  await f.find('queue-slideshow').attrs.onclick();
  assert.deepEqual(f.calls.at(-1),{command:'queue_slideshow',args:{token:'replacement',order:[1,0],maxAudioSeconds:0,id:null}});
});
test('conversion labels keep codec copying distinct from re-encoding in both languages',()=>{
  for(const strings of Object.values(languages)){
    const t=key=>strings[key];
    assert.equal(conversionLabel({id:'v-mkv',ext:'mkv',quality:{kind:'video'}},t),`MKV · ${t('conversionCopy')}`);
    assert.equal(conversionLabel({id:'v-mp4',ext:'mp4',quality:{kind:'video'}},t),`MP4 H.264 · ${t('conversionReencode')}`);
    assert.equal(conversionLabel({id:'a-m4a',ext:'m4a',quality:{kind:'audio',audio_format:'m4a',audio_bitrate:0}},t),'M4A · 256 kb/s');
    assert.equal(conversionLabel({id:'a-mp3-192',ext:'mp3',quality:{kind:'audio',audio_format:'mp3',audio_bitrate:192}},t),'MP3 · 192 kb/s');
    assert.deepEqual(conversionWarnings({id:'v-gif',warning:'slow'}),['conversionSlow','conversionGifLimit']);
    assert.deepEqual(conversionWarnings({id:'a-flac',warning:'bigger_without_improvement'}),['conversionLossless']);
  }
});

test('conversion warnings follow the native source classification without guessing from the target',()=>{
  assert.deepEqual(conversionWarnings({id:'a-flac',lossless:true,warning:null}),[]);
  assert.deepEqual(conversionWarnings({id:'a-mp3-320',warning:'lossy_generation'}),['conversionLossy']);
  assert.deepEqual(conversionWarnings({id:'v-mkv',warning:null}),[]);
  assert.deepEqual(conversionWarnings(null),[]);
  for(const strings of Object.values(languages))assert.ok(strings.conversionLossy);
  const cases=JSON.parse(readFileSync(new URL('../../../spec/vectors/conversion-warnings.json',import.meta.url),'utf8'));
  const keys={slow:'conversionSlow',bigger_without_improvement:'conversionLossless',lossy_generation:'conversionLossy'};
  for(const [,id,warning]of cases){
    const expected=[warning?keys[warning]:null,id==='v-gif'?'conversionGifLimit':null].filter(Boolean);
    assert.deepEqual(conversionWarnings({id,warning}),expected);
    for(const key of expected)for(const strings of Object.values(languages))assert.ok(strings[key]);
  }
});
