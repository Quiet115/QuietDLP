import test from 'node:test';
import assert from 'node:assert/strict';
import {defaults,engineUpdateMessage,languages,settingsRegistry} from '../../ui/js/model.js';

test('engine checks are independently configurable and show translated states in Settings',()=>{
  assert.equal(defaults.auto_update,true);
  const control=settingsRegistry(false).find(field=>field.id==='auto_update');
  assert.equal(control.page,'updates');
  assert.equal(control.kind,'boolean');
  for(const dictionary of Object.values(languages)){
    const translate=key=>{assert.ok(dictionary[key],key);return dictionary[key];};
    assert.ok(translate(control.help));
    for(const phase of ['checking','up_to_date','waiting_for_engine','installing','failed']){
      assert.ok(engineUpdateMessage({phase},translate));
    }
    assert.equal(engineUpdateMessage({phase:'waiting_for_network',detail:'waiting_unmetered'},translate),translate('waiting_unmetered'));
    assert.ok(engineUpdateMessage({phase:'updated',detail:'2026.10.26'},translate).endsWith(' 2026.10.26'));
    assert.equal(engineUpdateMessage({phase:'updated',detail:'/private/path'},translate),translate('engineUpdateDone'));
    assert.equal(engineUpdateMessage({phase:'disabled'},translate),'');
  }
});
