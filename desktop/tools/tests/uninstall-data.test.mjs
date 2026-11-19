import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {preserveUninstallData,normalizeNsis} from '../stable-nsis.mjs';
const sample=JSON.parse(fs.readFileSync(new URL('../../spec/vectors/nsis-data-removal.json',import.meta.url),'utf8'));
const fixture=()=>`Unicode true\n; Copy resources\n    CreateDirectory "$INSTDIR\\engines"\n    CreateDirectory "$INSTDIR\\"\n    File /a "fixed-engine"\n${sample.ui}!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassive\n!insertmacro MUI_UNPAGE_CONFIRM\nSection Uninstall\n; Delete resources\n    Delete "$INSTDIR\\fixed-engine"\n  RMDir /REBOOTOK "$INSTDIR\\engines"\n  RMDir "$INSTDIR"\n${sample.data}  !ifmacrodef NSIS_HOOK_POSTUNINSTALL\n    !insertmacro NSIS_HOOK_POSTUNINSTALL\n  !endif\nSectionEnd\n`;

test('uninstall removes installed resources while keeping all application data and omitting the deletion checkbox',()=>{
    const before=fixture(),after=preserveUninstallData(before);
    assert.ok(!after.includes('Var DeleteAppDataCheckbox\n'));
    assert.ok(!after.includes('CreateWindowEx'));
    assert.ok(!after.includes('Function un.ConfirmLeave'));
    assert.ok(!/RmDir\s+\/r\b/i.test(after));
    assert.ok(!after.includes('"$APPDATA\\${BUNDLEID}"'));
    assert.ok(!after.includes('"$LOCALAPPDATA\\${BUNDLEID}"'));
    for(const retained of ['Delete "$INSTDIR\\fixed-engine"','RMDir /REBOOTOK "$INSTDIR\\engines"','!insertmacro MUI_UNPAGE_CONFIRM','!insertmacro NSIS_HOOK_POSTUNINSTALL'])assert.ok(after.includes(retained));
    assert.ok(after.includes('Var DeleteAppDataCheckboxState'));
    assert.equal(preserveUninstallData(after),after);
});

test('changed pinned sections, duplicate sections and extra recursive deletion fail closed',()=>{
    for(const value of [
        fixture().replace('"$(deleteAppData)"','"unexpected text"'),
        fixture().replace('$APPDATA\\${BUNDLEID}','$APPDATA\\other'),
        fixture()+sample.ui,
        fixture()+sample.data,
        fixture()+'RmDir /r "$LOCALAPPDATA\\QuietDLP"\n',
        fixture()+'RmDir /REBOOTOK /r "$APPDATA\\QuietDLP"\n',
        fixture()+'Delete /REBOOTOK "$LOCALAPPDATA\\QuietDLP\\settings.json"\n',
        fixture().replace(sample.data,''),
        '',
    ])assert.throws(()=>preserveUninstallData(value));
});

test('line endings and deterministic directory ordering compose without restoring data removal',()=>{
    const first=normalizeNsis(preserveUninstallData(fixture()));
    const second=normalizeNsis(preserveUninstallData(fixture().replaceAll('\n','\r\n')));
    assert.equal(first,second);
    assert.ok(!/RmDir\s+\/r\b/i.test(first));
    assert.ok(first.indexOf('CreateDirectory "$INSTDIR\\"')<first.indexOf('CreateDirectory "$INSTDIR\\engines"'));
});

