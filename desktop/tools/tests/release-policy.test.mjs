import test from 'node:test';import assert from 'node:assert/strict';import {releasePlan} from '../release-policy.mjs';
const base={version:'0.1.0',tag:'desktop-v0.1.0',artifact:{version:'0.1.0',installer:'QuietDLP_0.1.0_x64-setup.exe',sha256:'a'.repeat(64),unsignedTestBuild:false,acceptanceComplete:true}};
test('dry run cannot publish or mark a desktop release latest',()=>{const p=releasePlan(base);assert.equal(p.published,false);assert.equal(p.readyForPublication,false);assert.ok(p.proposedArguments.includes('--latest=false'));assert.throws(()=>releasePlan({...base,mode:'publish'}));});
test('Android and mismatched tags are rejected',()=>{for(const tag of ['v0.1.0','desktop-v0.2.0','desktop-v0.1.0 --latest=true'])assert.throws(()=>releasePlan({...base,tag}));});
test('a different version installer cannot be proposed under this tag',()=>assert.throws(()=>releasePlan({...base,artifact:{...base.artifact,installer:'QuietDLP_0.2.0_x64-setup.exe'}})));

test('all milestone results cannot make an unaccepted test installer ready', () => {
  const milestones = Array.from({length: 9}, (_, index) => ({id: 'M' + (index + 1), complete: true}));
  const artifact = {...base.artifact, unsignedTestBuild: true, acceptanceComplete: false};
  const plan = releasePlan({...base, artifact, milestones});
  assert.equal(plan.readyForPublication, false);
  assert.deepEqual(plan.blockedBy, []);
  assert.deepEqual(plan.artifactBlockers, ['unsigned_test_build', 'acceptance_incomplete']);
  const unknown = releasePlan({...base, artifact: {...artifact, unsignedTestBuild: undefined}, milestones});
  assert.equal(unknown.readyForPublication, false);
  assert.deepEqual(unknown.artifactBlockers, plan.artifactBlockers);
});
test('nine explicit acceptance results are required',()=>{const milestones=Array.from({length:9},(_,i)=>({id:'M'+(i+1),complete:true}));assert.equal(releasePlan({...base,milestones}).readyForPublication,true);milestones[6].complete=false;assert.deepEqual(releasePlan({...base,milestones}).blockedBy,['M7']);});

test('conflicting acceptances cannot mask a blocked milestone', () => {
  const milestones = [
    {id: 'M9', complete: true},
    {id: 'M9', complete: false},
  ];
  assert.throws(() => releasePlan({...base, milestones}), /duplicate milestone/i);
  assert.throws(
    () => releasePlan({...base, milestones: [{id: 'M9', complete: 'true'}]}),
    /invalid milestone result/i,
  );
});

test('readiness and blockers agree regardless of result order', () => {
  const milestones = Array.from({length: 9}, (_, index) => ({id: 'M' + (9 - index), complete: true}));
  let plan = releasePlan({...base, milestones});
  assert.equal(plan.readyForPublication, true);
  assert.deepEqual(plan.blockedBy, []);
  plan = releasePlan({...base, milestones: milestones.slice(1)});
  assert.equal(plan.readyForPublication, false);
  assert.deepEqual(plan.blockedBy, ['M9']);
});
