import test from 'node:test';
import assert from 'node:assert/strict';
import {normalizeNsis} from '../stable-nsis.mjs';
const fixture=(create,remove)=>`Unicode true\n; Copy resources\n${create.map(p=>`    CreateDirectory "$INSTDIR\\${p}"`).join('\n')}\n    File /a "fixed-resource"\n; Delete resources\n    Delete "$INSTDIR\\fixed-resource"\n${remove.map(p=>`  RMDir /REBOOTOK "$INSTDIR\\${p}"`).join('\n')}\n  RMDir "$INSTDIR"\n`;
test('equivalent resource directory permutations produce identical scripts without changing operations',()=>{
  const a=fixture(['licenses','engines',''],['licenses','engines']),b=fixture(['','engines','licenses'],['engines','licenses']);
  assert.equal(normalizeNsis(a),normalizeNsis(b));
  const result=normalizeNsis(a);assert.ok(result.indexOf('CreateDirectory "$INSTDIR\\"')<result.indexOf('CreateDirectory "$INSTDIR\\engines"'));
  assert.equal(normalizeNsis(result),result);
  const lines=s=>s.trim().split('\n').sort();assert.deepEqual(lines(result),lines(a));
});
test('parents are created first and children removed first with CRLF handled consistently',()=>{
  const result=normalizeNsis(fixture(['a\\child','a',''],['a','a\\child']).replaceAll('\n','\r\n'));
  assert.ok(result.indexOf('CreateDirectory "$INSTDIR\\a"')<result.indexOf('CreateDirectory "$INSTDIR\\a\\child"'));
  assert.ok(result.indexOf('RMDir /REBOOTOK "$INSTDIR\\a\\child"')<result.indexOf('RMDir /REBOOTOK "$INSTDIR\\a"'));
  assert.ok(result.indexOf('RMDir /REBOOTOK')<result.indexOf('RMDir "$INSTDIR"'));
});
test('unrecognized templates, traversal, recursive deletion and rendered-template expressions fail closed',()=>{
  for(const text of ['',fixture(['..\\outside'],['engines']),fixture(['engines'],['engines']).replace('RMDir /REBOOTOK','RMDir /r'),fixture(['engines'],['engines'])+'{{unresolved}}', 'x'.repeat(2*1024*1024+1)])assert.throws(()=>normalizeNsis(text));
});
test('existing optional data-removal code and every unrelated command remain untouched',()=>{
  const original=fixture(['licenses','engines',''],['licenses','engines']);
  const unrelated='${If} $ExplicitDataChoice == 1\n  RmDir /r "$APPDATA\\${BUNDLEID}"\n${EndIf}\n';
  assert.ok(normalizeNsis(original+unrelated).endsWith(unrelated));
});
