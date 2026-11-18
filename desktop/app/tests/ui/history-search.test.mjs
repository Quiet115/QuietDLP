import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {filterHistory,languages,rowWindow,historyChangeAffectsView} from '../../ui/js/model.js';
const vectors=JSON.parse(readFileSync(new URL('../../../spec/vectors/history-search.json',import.meta.url),'utf8'));
test('history search preserves Android cases and adds accent-insensitive bilingual matching',()=>{
  const before=JSON.stringify(vectors.items);
  for(const [query,ids] of vectors.cases)assert.deepEqual(filterHistory(vectors.items,query).map(row=>row.id),ids,query);
  assert.equal(JSON.stringify(vectors.items),before);
  for(const key of ['historySearch','historySearchHint','historySearchCount','noHistoryMatches','noHistoryMatchesHelp','clearHistorySearch','featureHistorySearch'])for(const strings of Object.values(languages))assert.ok(strings[key]);
});
test('active progress does not rebuild history but terminal transitions and resets do',()=>{
  assert.equal(historyChangeAffectsView({state:'downloading'},{state:'downloading'}),false);
  assert.equal(historyChangeAffectsView({state:'queued'},{state:'paused'}),false);
  for(const state of ['done','failed','canceled']){
    assert.equal(historyChangeAffectsView({state:'downloading'},{state}),true);
    assert.equal(historyChangeAffectsView({state},{state:'queued'}),true);
    assert.equal(historyChangeAffectsView({state},{state}),true);
  }
  assert.equal(historyChangeAffectsView(null,null),true);
});
test('filtered large histories stay ordered, bounded in rendered rows and follow changed metadata',()=>{
  const rows=Array.from({length:5000},(_,index)=>({...vectors.items[0],id:String(index),title:`Synthetic ${index} ${index%2?'odd':'even'}`}));
  const result=filterHistory(rows,'even video');
  assert.equal(result.length,2500);assert.equal(result[0].id,'0');assert.equal(result.at(-1).id,'4998');
  const window=rowWindow(result.length,88000);assert.ok(window.end-window.start<30);
  assert.equal(filterHistory([{id:'bad',title:null,url:'not a link',quality:null}],'notfound').length,0);
  assert.deepEqual(filterHistory(rows,'__proto__'),[]);
  assert.equal(filterHistory(rows,`${' '.repeat(200)}notfound`).length,0);
  const changed={...rows[0],title:'Changed title'};assert.equal(filterHistory([changed],'changed')[0],changed);
});
