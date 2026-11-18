import test from 'node:test';
import assert from 'node:assert/strict';
import {videoProcessingRequest,subtitleTracksView} from '../../ui/js/model.js';

test('embedded subtitles require the current inspection and preserve explicit language choices',()=>{
  const address='https://fixture.invalid/clip';
  const inspection={url:address,info:{media:{subtitles:[{code:'es-419',name:'Spanish',auto:false},{code:'en-orig',name:'English',auto:true},{code:'es-419',name:'duplicate',auto:true},{code:'--exec',name:'bad',auto:false}]}}};
  const choice={mode:'mkv',codes:['es-419','en-orig'],embedChapters:true};
  assert.deepEqual(subtitleTracksView(inspection.info).map(track=>track.code),['es-419','en-orig']);
  assert.deepEqual(videoProcessingRequest(true,'video',inspection,address,choice),{subtitles:{codes:['es-419','en-orig'],mode:'mkv',include_auto:true},embed_chapters:true});
  assert.deepEqual(videoProcessingRequest(false,'video',inspection,address,choice),{});
  assert.deepEqual(videoProcessingRequest(true,'audio',inspection,address,choice),{});
  assert.deepEqual(videoProcessingRequest(true,'video',inspection,address,choice,true),{});
  assert.deepEqual(videoProcessingRequest(true,'video',null,address,{mode:'off',codes:[],embedChapters:true}),{embed_chapters:true});
  for(const value of [{...choice,codes:[]},{...choice,codes:['fr']},{...choice,mode:'file'},{...choice,codes:['es-419','es-419']}])assert.throws(()=>videoProcessingRequest(true,'video',inspection,address,value),/invalid_subtitle_choice/);
  assert.throws(()=>videoProcessingRequest(true,'video',inspection,address+'/other',choice),/subtitle_metadata_required/);
});
