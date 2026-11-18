import test from 'node:test';
import assert from 'node:assert/strict';
import {initialQuality,downloadModesView,appliedRememberedQuality,languages,REGISTRY} from '../../ui/js/model.js';
const audio=[{options:[{id:'m4a:0',format:'m4a',bitrate:0},{id:'mp3:128',format:'mp3',bitrate:128},{id:'opus:128',format:'opus',bitrate:128}]}];
const modes=[['best_video',{kind:'video',height:0,audio_format:'m4a',audio_bitrate:0}],['video_720',{kind:'video',height:720,audio_format:'m4a',audio_bitrate:0}],['music_mp3',{kind:'audio',height:0,audio_format:'mp3',audio_bitrate:128}],['ask',null]];
test('new links use the default mode unless last-quality memory has priority',()=>{
  const choices=downloadModesView(modes);
  assert.equal(choices.length,4);
  assert.deepEqual(initialQuality({mode:'music_mp3'},audio,choices),{kind:'audio',height:'0',audioId:'mp3:128'});
  assert.deepEqual(initialQuality({mode:'video_720'},audio,choices),{kind:'video',height:'720',audioId:'m4a:0'});
  assert.deepEqual(initialQuality({mode:'ask'},audio,choices),{kind:'video',height:'0',audioId:'m4a:0'});
  assert.deepEqual(initialQuality({mode:'unsupported'},audio,choices),{kind:'video',height:'0',audioId:'m4a:0'});
  assert.equal(initialQuality({mode:'music_mp3',remember_last:true,last_kind:'AUDIO',last_height:0,last_audio_format:'opus',last_audio_bitrate:128},audio,choices).audioId,'opus:128');
  assert.equal(downloadModesView([['__proto__',{}],['best_video',{kind:'photo'}],['ask',{}]]).length,0);
  assert.ok(REGISTRY.some(entry=>entry.id==='mode'&&entry.page==='downloads'));
  for(const key of ['defaultDownload','defaultDownloadHelp','askQualityHelp','featureDefaultQuality'])for(const strings of Object.values(languages))assert.ok(strings[key]);
  for(const id of ['best_video','video_1080','video_720','audio_original','audio_flac','audio_alac','audio_wav','music_best','audio_mp3_320','audio_opus_192','audio_mp3_192','audio_opus_128','music_mp3','audio_opus_64','ask'])for(const strings of Object.values(languages))assert.ok(strings['mode_'+id]);
});
test('a new link remembers only the quality confirmed saved by the backend',()=>{
  const before={language:'es',remember_last:true,mode:'best_video',last_kind:'VIDEO',last_height:0,last_audio_format:'m4a',last_audio_bitrate:0};
  const quality={kind:'audio',height:0,audio_format:'mp3',audio_bitrate:128};
  const next=appliedRememberedQuality(before,{status:'accepted',remembered:quality});
  assert.equal(initialQuality(next,audio,downloadModesView(modes)).audioId,'mp3:128');
  assert.equal(next.language,'es');assert.equal(before.last_kind,'VIDEO');
  assert.equal(appliedRememberedQuality(before,{status:'accepted',warning:'quality_not_remembered',remembered:null}),before);
  assert.equal(appliedRememberedQuality(before,{status:'duplicate',existing:{}}),before);
});
