import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {writeNewMatrix} from '../inventory.mjs';

const base=path.resolve(import.meta.dirname,'../../target/test-fixtures');
function fixture(){fs.mkdirSync(base,{recursive:true});return fs.mkdtempSync(path.join(base,'inventory-'));}

test('initial inventory keeps UTF-8 and escapes descriptions without editing the product matrix',()=>{
  const file=path.join(fixture(),'replica/features.csv');
  writeNewMatrix(file,[{id:'A01',description:'Título "completo", 雪\nsecond line',status:'not_implemented',evidence:''}]);
  assert.equal(fs.readFileSync(file,'utf8'),'id,description,status,evidence\n"A01","Título ""completo"", 雪\nsecond line","not_implemented",""\n');
});

test('generating inventory twice cannot erase reviewed status or evidence',()=>{
  const file=path.join(fixture(),'features.csv');
  const reviewed='id,status,evidence\n"A12","partial","Reviewed synthetic conversion evidence"\n';
  fs.writeFileSync(file,reviewed,{flag:'wx'});
  assert.throws(()=>writeNewMatrix(file,[{id:'A12',status:'not_implemented',evidence:''}]),{code:'EEXIST'});
  assert.equal(fs.readFileSync(file,'utf8'),reviewed);
});
