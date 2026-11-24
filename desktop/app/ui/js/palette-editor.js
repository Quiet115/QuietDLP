const colorFields=[
  ['background','paletteBackground'],
  ['surface','paletteSurface'],
  ['accent','paletteAccent'],
  ['accent2','paletteSecondAccent'],
];
const maxNameCharacters=20;
const initialColors={
  dark:{background:'#0D0D0F',surface:'#18181C',accent:'#E2B857',accent2:'#D98E73'},
  light:{background:'#F4F6F8',surface:'#FFFFFF',accent:'#0B7A71',accent2:'#5B5BD6'},
};

function hex(value){
  return '#'+(value&0xffffff).toString(16).padStart(6,'0').toUpperCase();
}
function pickerColor(value){
  const digits=value.trim().replace(/^#/,'');
  if(/^[0-9a-f]{6}$/i.test(digits))return '#'+digits;
  if(/^[0-9a-f]{3}$/i.test(digits))return '#'+[...digits].map(digit=>digit+digit).join('');
  return null;
}

export function createPaletteEditor({el,button,label,t,definitions,request,confirmRemoval,apply,renderView,focus}){
  let draft=null,busy=false,feedback=null,trigger='new-custom-palette';

  function refresh(destination){
    renderView();
    if(destination)focus(destination);
  }
  function open(palette=null){
    if(busy||draft)return;
    feedback=null;
    trigger=palette?'edit-custom-palette-'+palette.id:'new-custom-palette';
    draft={id:palette?.id??null,name:palette?.name??'',...(palette?
      Object.fromEntries(colorFields.map(([key])=>[key,hex(palette[key])])):initialColors.dark)};
    refresh('control-paletteEditorName');
  }
  async function submit(change){
    if(busy)return;
    busy=true;
    feedback=null;
    refresh();
    let destination;
    try{
      const result=await request(change);
      apply(result);
      draft=null;
      if(change.kind==='save'){
        feedback='paletteSaved';
        destination='edit-custom-palette-'+result.settings.palette;
      }else{
        feedback='paletteRemoved';
        destination='new-custom-palette';
      }
    }catch(error){
      const key=String(error);
      feedback=['palette_contrast','palette_limit','palette_invalid','palette_missing','settings_save_failed'].includes(key)?key:'unknownError';
      destination=draft?'palette-editor-message':trigger;
    }finally{
      busy=false;
      refresh(destination);
    }
  }
  function color(field,caption){
    let input;
    const picker=el('input',{type:'color',disabled:busy,value:pickerColor(draft[field])??'#000000',
      'aria-label':t('paletteColorPicker').replace('{field}',t(caption)),
      oninput:event=>{
        draft[field]=event.target.value.toUpperCase();
        input.value=draft[field];
      }});
    input=el('input',{type:'text',maxlength:7,autocomplete:'off',spellcheck:'false',disabled:busy,required:'',
      value:draft[field],oninput:event=>{
        draft[field]=event.target.value;
        const sample=pickerColor(draft[field]);
        if(sample)picker.value=sample;
      }});
    return el('div',{class:'palette-color-field'},[label(caption,input),picker]);
  }
  function form(){
    const name=el('input',{type:'text',value:draft.name,maxlength:maxNameCharacters*2,disabled:busy,required:'',
      oninput:event=>draft.name=event.target.value});
    const presets=buttonLabel=>button(t(buttonLabel),()=>{
      Object.assign(draft,buttonLabel==='paletteStartDark'?initialColors.dark:initialColors.light);
      refresh('control-paletteEditorName');
    },{disabled:busy});
    return el('form',{class:'palette-editor-form','aria-busy':String(busy),onsubmit:event=>{
      event.preventDefault();
      if([...draft.name.trim()].length>maxNameCharacters){
        feedback='paletteNameTooLong';
        refresh('palette-editor-message');
        return;
      }
      const {id,...values}=draft;
      return submit({kind:'save',id,draft:values});
    }},[
      el('h4',{text:t(draft.id?'paletteEditTitle':'paletteNew')}),
      label('paletteEditorName',name),
      el('div',{class:'palette-editor-actions'},[presets('paletteStartDark'),presets('paletteStartLight')]),
      el('div',{class:'palette-color-grid'},colorFields.map(([field,caption])=>color(field,caption))),
      el('p',{text:t('paletteColorHelp')}),
      el('div',{class:'palette-editor-actions'},[
        button(t('cancel'),()=>{draft=null;feedback=null;refresh(trigger);},{disabled:busy}),
        button(t('save'),()=>{},{type:'submit',class:'primary',disabled:busy}),
      ]),
    ]);
  }
  function library(root){
    const entries=definitions();
    const list=el('ul',{class:'palette-library-list'});
    for(const palette of entries){
      const edit=button(t('paletteEdit'),()=>open(palette),{disabled:busy,id:'edit-custom-palette-'+palette.id,
        'aria-label':t('paletteEditFor').replace('{name}',palette.name)});
      const remove=button(t('paletteRemove'),async()=>{
        if(busy||!await confirmRemoval(palette.name)||root.isConnected===false)return;
        trigger='remove-custom-palette-'+palette.id;
        await submit({kind:'remove',id:palette.id});
      },{disabled:busy,id:'remove-custom-palette-'+palette.id,'aria-label':t('paletteRemoveFor').replace('{name}',palette.name)});
      list.append(el('li',{},[
        el('span',{text:palette.name}),
        el('div',{class:'palette-editor-actions'},[edit,remove]),
      ]));
    }
    root.append(el('div',{class:'palette-library-heading'},[
      el('p',{text:t('paletteCount').replace('{count}',entries.length)}),
      button(t('paletteNew'),()=>open(),{id:'new-custom-palette',disabled:busy||entries.length>=12}),
    ]));
    if(entries.length)root.append(list);
  }
  function render(target){
    const content=el('section',{id:'setting-custom_palettes',class:'palette-library',tabindex:-1,
      'aria-labelledby':'custom-palettes-title'},[el('h3',{id:'custom-palettes-title',text:t('paletteLibrary')})]);
    if(draft)content.append(form());
    else library(content);
    content.append(el('p',{id:'palette-editor-message',tabindex:-1,role:draft&&feedback?'alert':'status',text:feedback?t(feedback):''}));
    target.append(content);
  }
  return {render};
}
