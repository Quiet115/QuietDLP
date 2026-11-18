import test from 'node:test';
import assert from 'node:assert/strict';
import {initialQuality,languages,REGISTRY} from '../../ui/js/model.js';
const groups=[{options:[{id:'m4a:0',format:'m4a',bitrate:0},{id:'opus:128',format:'opus',bitrate:128},{id:'mp3:192',format:'mp3',bitrate:192}]}];
test('startup selection uses saved quality only when enabled and stays within current audio choices',()=>{
  const saved={remember_last:true,last_kind:'AUDIO',last_audio_format:'opus',last_audio_bitrate:128,last_height:0};
  assert.deepEqual(initialQuality(saved,groups),{kind:'audio',height:'0',audioId:'opus:128'});
  assert.deepEqual(initialQuality({...saved,remember_last:false},groups),{kind:'video',height:'0',audioId:'m4a:0'});
  assert.equal(initialQuality({...saved,last_audio_bitrate:999},groups).audioId,'opus:128');
  assert.equal(initialQuality({...saved,last_audio_format:'--exec'},groups).audioId,'m4a:0');
  assert.equal(initialQuality({...saved,last_kind:'VIDEO',last_height:720},groups).height,'720');
  assert.equal(initialQuality({...saved,last_height:Infinity},groups).height,'0');
  assert.ok(REGISTRY.some(entry=>entry.id==='remember_last'&&entry.page==='downloads'));
  for(const key of ['rememberLast','rememberLastHelp','quality_not_remembered','featureRememberQuality'])for(const strings of Object.values(languages))assert.ok(strings[key]);
});
