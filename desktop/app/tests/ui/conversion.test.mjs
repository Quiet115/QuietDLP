import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {conversionLabel,conversionWarnings} from '../../ui/js/conversion.js';
import {languages} from '../../ui/js/model.js';
import {rowActions} from '../../ui/js/model.js';
test('a pending publication is recovered before asking for another source selection',()=>{
  const item={state:'failed',job:{kind:'conversion'},pending_publication:{}};
  assert.deepEqual(rowActions(item),['resume']);
  assert.deepEqual(rowActions({...item,pending_publication:null}),['reselectLocalFile','cancel','hide_history_entry']);
  assert.deepEqual(rowActions({...item,state:'processing'}),['pause','cancel']);
  assert.deepEqual(rowActions({...item,state:'done'}),[]);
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
