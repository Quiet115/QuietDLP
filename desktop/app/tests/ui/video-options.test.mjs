import test from 'node:test';
import assert from 'node:assert/strict';
import {rowActions,videoProcessingRequest,subtitleTracksView} from '../../ui/js/model.js';

test('embedded and separate subtitles require the current inspection and preserve explicit language choices',()=>{
  const address='https://fixture.invalid/clip';
  const inspection={url:address,info:{media:{subtitles:[{code:'es-419',name:'Spanish',auto:false},{code:'en-orig',name:'English',auto:true},{code:'es-419',name:'duplicate',auto:true},{code:'--exec',name:'bad',auto:false}]}}};
  const choice={mode:'mkv',codes:['es-419','en-orig'],embedChapters:true};
  assert.deepEqual(subtitleTracksView(inspection.info).map(track=>track.code),['es-419','en-orig']);
  assert.deepEqual(videoProcessingRequest(true,'video',inspection,address,choice),{subtitles:{codes:['es-419','en-orig'],mode:'mkv',include_auto:true},embed_chapters:true});
  assert.deepEqual(videoProcessingRequest(false,'video',inspection,address,choice),{});
  assert.deepEqual(videoProcessingRequest(true,'audio',inspection,address,choice),{});
  assert.deepEqual(videoProcessingRequest(true,'video',inspection,address,choice,true),{});
  assert.deepEqual(videoProcessingRequest(true,'video',null,address,{mode:'off',codes:[],embedChapters:true}),{embed_chapters:true});
  assert.deepEqual(videoProcessingRequest(true,'video',inspection,address,{...choice,mode:'file'}),{subtitles:{codes:['es-419','en-orig'],mode:'file',include_auto:true},embed_chapters:true});
  for(const value of [{...choice,codes:[]},{...choice,codes:['fr']},{...choice,mode:'archive'},{...choice,codes:['es-419','es-419']}])assert.throws(()=>videoProcessingRequest(true,'video',inspection,address,value),/invalid_subtitle_choice/);
  assert.throws(()=>videoProcessingRequest(true,'video',inspection,address+'/other',choice),/subtitle_metadata_required/);
  const caseVariants={url:address,info:{media:{subtitles:[{code:'es'},{code:'ES'}]}}};
  assert.throws(()=>videoProcessingRequest(true,'video',caseVariants,address,{...choice,mode:'file',codes:['es','ES']}),/invalid_subtitle_choice/);
});

test('split chapters are advanced video only and expose a folder action for a completed set',()=>{
  const address='https://fixture.invalid/clip';
  const choice={mode:'off',codes:[],embedChapters:false,splitChapters:true};
  assert.deepEqual(videoProcessingRequest(true,'video',null,address,choice),{split_chapters:true});
  assert.deepEqual(videoProcessingRequest(false,'video',null,address,choice),{});
  assert.deepEqual(videoProcessingRequest(true,'audio',null,address,choice),{});
  assert.deepEqual(videoProcessingRequest(true,'video',null,address,choice,true),{});
  assert.throws(()=>videoProcessingRequest(true,'video',null,address,{...choice,mode:'file'}),/chapter_split_conflict/);
  const set={state:'done',output:null,chapter_files:['001 Intro.mp4','002 Final.mp4']};
  assert.deepEqual(rowActions(set),['open_chapter_folder','hide_history_entry']);
  assert.ok(!rowActions({...set,pending_publication:true}).includes('open_chapter_folder'));
});
