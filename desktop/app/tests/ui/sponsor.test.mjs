import test from 'node:test';
import assert from 'node:assert/strict';
import {defaults,settingsRegistry,searchSettings,languages,sponsorCategories} from '../../ui/js/model.js';
test('SponsorBlock defaults stay off and advanced controls disclose external requests and supported modes',()=>{
  assert.equal(defaults.sponsor_mode,'off');assert.equal(defaults.sponsor_cats,'sponsor,selfpromo,interaction');
  assert.equal(sponsorCategories.length,8);assert.equal(new Set(sponsorCategories).size,8);
  for(const id of ['sponsor_mode','sponsor_cats']){
    assert.ok(!settingsRegistry(false).some(item=>item.id===id));
    const setting=settingsRegistry(true).find(item=>item.id===id);assert.equal(setting.page,'downloads');
    for(const strings of Object.values(languages)){assert.ok(strings[setting.title]);assert.ok(strings[setting.help]);}
  }
  assert.ok(searchSettings('SponsorBlock',true).some(item=>item.id==='sponsor_mode'));
  for(const strings of Object.values(languages)){
    for(const key of ['featureSponsor','sponsor_off','sponsor_remove','sponsor_mark','sponsorCategoriesRequired','invalid_sponsor_choice','unsupported_sponsor_link','sponsorSummary'])assert.ok(strings[key]);
    for(const code of sponsorCategories)assert.ok(strings['sponsorCategory_'+code]);
  }
});
