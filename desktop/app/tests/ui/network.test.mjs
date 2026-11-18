import test from 'node:test';
import assert from 'node:assert/strict';
import {downloadAnnouncement,languages,REGISTRY,rowStatusKey} from '../../ui/js/model.js';
test('a finished transfer waiting for an earlier group file has a distinct translated status',()=>{
  assert.equal(rowStatusKey({state:'processing',message:'waiting_group_order'}),'waitingGroupOrderShort');
  assert.equal(rowStatusKey({state:'paused',message:'waiting_group_order'}),'paused');
  for(const strings of Object.values(languages)){assert.ok(strings.waiting_group_order);assert.ok(strings.waitingGroupOrderShort);}
});
test('waiting reasons are announced once without announcing private engine messages',()=>{
  const before={title:'Synthetic',state:'queued',message:null};
  for(const key of ['waiting_retry','waiting_connection','waiting_unmetered','network_cost_unknown','network_status_unknown']){
    const next={...before,message:key};
    assert.deepEqual(downloadAnnouncement(before,next),{title:'Synthetic',state:key});
    assert.equal(downloadAnnouncement(next,next),null);
    for(const strings of Object.values(languages))assert.ok(strings[key]);
  }
  assert.equal(downloadAnnouncement(before,{...before,message:'synthetic private path'}),null);
  assert.ok(REGISTRY.find(entry=>entry.id==='win_metered').help);
});
test('compact rows show the waiting cause without needing the details dialog',()=>{
  for(const [message,key] of [['waiting_retry','waitingRetryShort'],['waiting_connection','waitingConnectionShort'],['waiting_unmetered','waitingUnmeteredShort'],['network_cost_unknown','unknownCostShort'],['network_status_unknown','unknownConnectionShort']]){
    assert.equal(rowStatusKey({state:'queued',message}),key);
    for(const strings of Object.values(languages))assert.ok(strings[key]);
  }
  assert.equal(rowStatusKey({state:'paused',message:'waiting_connection'}),'paused');
  assert.equal(rowStatusKey({state:'queued',message:'untrusted engine message'}),'queued');
  assert.equal(rowStatusKey({state:'queued',message:'__proto__'}),'queued');
});
