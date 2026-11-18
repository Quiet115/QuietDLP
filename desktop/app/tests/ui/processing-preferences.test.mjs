import test from 'node:test';
import assert from 'node:assert/strict';
import {processingPreferences,processingRequest,defaults,REGISTRY,languages} from '../../ui/js/model.js';
test('new links and type changes use persistent music and cover preferences in both modes',()=>{
  assert.deepEqual(processingPreferences(defaults,'audio'),{cover:true,music:true});
  assert.deepEqual(processingPreferences(defaults,'video'),{cover:false,music:false});
  assert.deepEqual(processingPreferences({...defaults,cover_audio:false,music_names:false},'audio'),{cover:false,music:false});
  assert.deepEqual(processingPreferences({...defaults,cover_video:true},'video'),{cover:true,music:false});
  assert.deepEqual(processingRequest(false,{kind:'audio',audio_format:'wav'},true,true),{cover:false,music_tags:true});
  assert.deepEqual(processingRequest(false,{kind:'photo'},true,true),{cover:false,music_tags:false});
  for(const key of ['cover_audio','cover_video','music_names'])assert.ok(REGISTRY.some(entry=>entry.id===key&&entry.page==='downloads'));
  for(const key of ['coverAudioDefault','coverVideoDefault','musicNamesDefault','coverDefaultsHelp','musicDefaultsHelp','processingSummary'])for(const strings of Object.values(languages))assert.ok(strings[key]);
});
