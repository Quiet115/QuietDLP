import test from 'node:test';
import assert from 'node:assert/strict';
import {visibleRows,rowActions,languages} from '../../ui/js/model.js';
test('hidden terminal rows can be included again and active work is always visible',()=>{
  const rows=[{id:'one',state:'done',history_hidden:true},{id:'two',state:'failed'},{id:'three',state:'canceled',history_hidden:true},{id:'four',state:'queued',history_hidden:true}];
  assert.deepEqual(visibleRows(rows,'history').map(row=>row.id),['two']);
  assert.deepEqual(visibleRows(rows,'history',true).map(row=>row.id),['one','two','three']);
  assert.deepEqual(visibleRows(rows,'queue').map(row=>row.id),['four']);
  assert.ok(rowActions(rows[0]).includes('show_history_entry'));assert.ok(rowActions(rows[1]).includes('hide_history_entry'));
  for(const state of ['queued','downloading','processing','paused'])assert.ok(!rowActions({state}).some(key=>key==='hide_history_entry'||key==='show_history_entry'));
  assert.ok(!rowActions({state:'failed',pending_publication:{}}).includes('hide_history_entry'));
  for(const strings of Object.values(languages))for(const key of ['showHiddenHistory','historyEntryHidden','hide_history_entry','show_history_entry','historyVisibilityHelp','history_entry_busy','featureHistoryVisibility'])assert.ok(strings[key],key);
});
