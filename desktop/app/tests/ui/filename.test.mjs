import test from 'node:test';
import assert from 'node:assert/strict';
import {createFilenamePreview,processingRequest,languages} from '../../ui/js/model.js';

test('filename previews ignore old requests, canceled views and errors from old inputs',async()=>{
  const pending=[],shown=[];
  const preview=createFilenamePreview(value=>new Promise((resolve,reject)=>pending.push({value,resolve,reject})),value=>shown.push(value));
  const first=preview.request('old'),second=preview.request('new');
  pending[1].resolve('New {title}');await second;
  pending[0].reject(Error('private path'));await first;
  assert.deepEqual(shown,[{pattern:'New {title}'}]);
  const third=preview.request('closed');preview.cancel();pending[2].resolve('stale');await third;
  assert.equal(shown.length,1);
  const fourth=preview.request('bad');pending[3].reject(Error('private path'));await fourth;
  assert.deepEqual(shown.at(-1),{error:'invalid_filename_template'});
});

test('only enabled Advanced names reach the queue and preview examples are translated',()=>{
  const quality={kind:'audio',audio_format:'mp3'};
  assert.equal(processingRequest(false,quality,false,false,'{title}').filename,undefined);
  assert.equal(processingRequest(true,quality,false,false,'{channel} - {title}').filename,'{channel} - {title}');
  assert.equal(processingRequest(true,quality,false,false,null).filename,undefined);
  for(const key of ['filenameEnabled','filenamePattern','filenamePreset','filenameCustom','filenameHelp','filenamePreview','filenameExampleTitle','filenameExampleChannel','featureFilename','invalid_filename_template'])for(const strings of Object.values(languages))assert.ok(strings[key]);
});
