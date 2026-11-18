import test from 'node:test';
import assert from 'node:assert/strict';
import {defaults,settingsRegistry,searchSettings,languages} from '../../ui/js/model.js';

test('global file names are found in the Downloads tab only while their advanced control is visible',()=>{
  assert.equal(defaults.name_template,'{title}');
  assert.ok(!settingsRegistry(false).some(item=>item.id==='name_template'));
  const control=settingsRegistry(true).find(item=>item.id==='name_template');
  assert.equal(control.page,'downloads');assert.equal(control.kind,'filename');
  for(const query of ['file names','nombres archivos','plantilla']){
    assert.ok(!searchSettings(query,false).some(item=>item.id===control.id));
    assert.ok(searchSettings(query,true).some(item=>item.id===control.id));
  }
  assert.deepEqual(searchSettings('unfindable-synthetic-query',true),[]);
  for(const strings of Object.values(languages))for(const key of [control.title,control.help,'featureGlobalFilename','globalFilenameMusic','globalFilenameHelp'])assert.ok(strings[key],key);
});

test('visible settings retain bilingual search independently of the shown language',()=>{
  for(const advanced of [false,true])for(const query of ['proxy','paleta','palette','velocidad','speed']){
    const found=searchSettings(query,advanced);assert.ok(found.length);
    for(const result of found)assert.ok(settingsRegistry(advanced).some(item=>item.id===result.id));
  }
});
