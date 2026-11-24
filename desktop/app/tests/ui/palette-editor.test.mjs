import test from 'node:test';
import assert from 'node:assert/strict';
import {createPaletteEditor} from '../../ui/js/palette-editor.js';
import {languages,searchSettings} from '../../ui/js/model.js';

function element(tag,attributes={},children=[]){
  return {tag,attributes,children,append(...nodes){children.push(...nodes);}};
}
const elements=node=>[node,...node.children.flatMap(elements)];
const imported={id:'c9',name:'Mar de día',background:0xffeeffee,surface:0xffffffff,accent:0xff123456,accent2:0xff908070};
const submitEvent={preventDefault(){}};

function fixture({request,confirmRemoval=async()=>false,entries=[imported]}={}){
  let view;
  const moves=[],changes=[],results=[];
  const editor=createPaletteEditor({
    el:element,button:(text,onclick,options)=>element('button',{text,onclick,...options}),
    label:(key,input)=>{input.attributes.id='control-'+key;return element('label',{text:languages.es[key]},[input]);},
    t:key=>languages.es[key],definitions:()=>entries,
    request:async change=>{changes.push(change);return request(change);},confirmRemoval,
    apply:value=>results.push(value),renderView:render,focus:id=>moves.push(id),
  });
  function render(){view=element('main');editor.render(view);}
  render();
  return {moves,changes,results,find:id=>elements(view).find(node=>node.attributes.id===id),
    get form(){return elements(view).find(node=>node.tag==='form');}};
}

test('editing uses original profile colors, preserves a failed draft, and applies only an accepted save',async()=>{
  let fail=true;
  const response={settings:{palette:'c9'}};
  const f=fixture({request:async()=>{if(fail)throw 'palette_contrast';return response;}});
  f.find('edit-custom-palette-c9').attributes.onclick();
  assert.equal(f.moves.at(-1),'control-paletteEditorName');
  const get=key=>f.find('control-'+key).attributes;
  assert.equal(get('paletteSecondAccent').value,'#908070');
  get('paletteEditorName').oninput({target:{value:'Mar claro'}});
  get('paletteBackground').oninput({target:{value:'#123'}});
  await f.form.attributes.onsubmit(submitEvent);
  assert.deepEqual(f.changes[0],{kind:'save',id:'c9',
    draft:{name:'Mar claro',background:'#123',surface:'#FFFFFF',accent:'#123456',accent2:'#908070'}});
  assert.equal(get('paletteBackground').value,'#123');
  assert.equal(f.find('palette-editor-message').attributes.role,'alert');
  assert.equal(f.results.length,0);
  fail=false;
  await f.form.attributes.onsubmit(submitEvent);
  assert.deepEqual(f.results,[response]);
  assert.equal(f.form,undefined);
  assert.equal(f.moves.at(-1),'edit-custom-palette-c9');
});

test('removal waits for confirmation and the editor is discoverable in both languages',async()=>{
  let accepted=false;
  const f=fixture({confirmRemoval:async name=>{assert.equal(name,imported.name);return accepted;},
    request:async()=>({settings:{palette:'obsidian'}})});
  await f.find('remove-custom-palette-c9').attributes.onclick();
  assert.deepEqual(f.changes,[]);
  accepted=true;
  await f.find('remove-custom-palette-c9').attributes.onclick();
  assert.deepEqual(f.changes,[{kind:'remove',id:'c9'}]);
  for(const query of ['custom palettes','paletas propias']){
    assert.ok(searchSettings(query).some(item=>item.id==='custom_palettes'));
  }
});

test('long names keep the draft and announce the limit before requesting a save',async()=>{
  const f=fixture({request:async()=>({settings:{palette:'desktop-1'}})});
  f.find('new-custom-palette').attributes.onclick();
  const name=()=>f.find('control-paletteEditorName').attributes;
  const overLimit='N'.repeat(21);
  name().oninput({target:{value:overLimit}});
  await f.form.attributes.onsubmit(submitEvent);
  assert.deepEqual(f.changes,[]);
  assert.equal(name().value,overLimit);
  assert.equal(f.find('palette-editor-message').attributes.role,'alert');
  assert.equal(f.find('palette-editor-message').attributes.text,'Usa hasta 20 caracteres en el nombre.');
  assert.equal(f.moves.at(-1),'palette-editor-message');

  const exactlyTwenty='🌊'.repeat(20);
  name().oninput({target:{value:exactlyTwenty}});
  await f.form.attributes.onsubmit(submitEvent);
  assert.equal(f.changes[0].draft.name,exactlyTwenty);
  assert.equal(f.results.length,1);
});
