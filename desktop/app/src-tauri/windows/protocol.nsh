; Compiled into the per-user installer only. Building never executes these writes.
!include LogicLib.nsh
!define QDLP_PROTOCOL_KEY "Software\Classes\quietdlp"
!define QDLP_PROTOCOL_OWNER "QuietDLP.Desktop.Owner"

!macro NSIS_HOOK_POSTINSTALL
  Push $0
  Push $1
  Push $2
  StrCpy $2 '$\"$INSTDIR\${MAINBINARYNAME}.exe$\" --protocol $\"%1$\"'
  ReadRegStr $0 HKCU "${QDLP_PROTOCOL_KEY}\shell\open\command" ""
  ReadRegStr $1 HKCU "${QDLP_PROTOCOL_KEY}" "${QDLP_PROTOCOL_OWNER}"
  ; Never take over another command, even if its owner marker was left behind.
  ${If} $0 == $2
  ${OrIf} $0 == ""
    ${If} $1 == "${BUNDLEID}"
    ${OrIf} $1 == ""
      ; An unclaimed key with another description is also foreign.
      ReadRegStr $0 HKCU "${QDLP_PROTOCOL_KEY}" ""
      ${If} $1 == "${BUNDLEID}"
      ${OrIf} $0 == ""
      ${OrIf} $0 == "URL:QuietDLP"
        WriteRegStr HKCU "${QDLP_PROTOCOL_KEY}" "" "URL:QuietDLP"
        WriteRegStr HKCU "${QDLP_PROTOCOL_KEY}" "URL Protocol" ""
        WriteRegStr HKCU "${QDLP_PROTOCOL_KEY}" "${QDLP_PROTOCOL_OWNER}" "${BUNDLEID}"
        WriteRegStr HKCU "${QDLP_PROTOCOL_KEY}\DefaultIcon" "" '$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0'
        WriteRegStr HKCU "${QDLP_PROTOCOL_KEY}\shell\open\command" "" $2
      ${EndIf}
    ${EndIf}
  ${EndIf}
  Pop $2
  Pop $1
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; The preliminary default bundle must also preserve development/user data.
  ; The final template removes the checkbox and the generic removal block.
  StrCpy $DeleteAppDataCheckboxState 0
  Push $0
  Push $1
  Push $2
  StrCpy $2 '$\"$INSTDIR\${MAINBINARYNAME}.exe$\" --protocol $\"%1$\"'
  ReadRegStr $0 HKCU "${QDLP_PROTOCOL_KEY}\shell\open\command" ""
  ReadRegStr $1 HKCU "${QDLP_PROTOCOL_KEY}" "${QDLP_PROTOCOL_OWNER}"
  ${If} $0 == $2
  ${AndIf} $1 == "${BUNDLEID}"
    DeleteRegValue HKCU "${QDLP_PROTOCOL_KEY}\shell\open\command" ""
    ReadRegStr $0 HKCU "${QDLP_PROTOCOL_KEY}\DefaultIcon" ""
    ${If} $0 == '$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0'
      DeleteRegValue HKCU "${QDLP_PROTOCOL_KEY}\DefaultIcon" ""
    ${EndIf}
    ReadRegStr $0 HKCU "${QDLP_PROTOCOL_KEY}" ""
    ${If} $0 == "URL:QuietDLP"
      DeleteRegValue HKCU "${QDLP_PROTOCOL_KEY}" ""
    ${EndIf}
    ReadRegStr $0 HKCU "${QDLP_PROTOCOL_KEY}" "URL Protocol"
    ${If} $0 == ""
      DeleteRegValue HKCU "${QDLP_PROTOCOL_KEY}" "URL Protocol"
    ${EndIf}
    DeleteRegValue HKCU "${QDLP_PROTOCOL_KEY}" "${QDLP_PROTOCOL_OWNER}"
    ; Preserve any values/subkeys another application added under the same key.
    DeleteRegKey /ifempty HKCU "${QDLP_PROTOCOL_KEY}\shell\open\command"
    DeleteRegKey /ifempty HKCU "${QDLP_PROTOCOL_KEY}\shell\open"
    DeleteRegKey /ifempty HKCU "${QDLP_PROTOCOL_KEY}\shell"
    DeleteRegKey /ifempty HKCU "${QDLP_PROTOCOL_KEY}\DefaultIcon"
    DeleteRegKey /ifempty HKCU "${QDLP_PROTOCOL_KEY}"
  ${EndIf}
  Pop $2
  Pop $1
  Pop $0
!macroend
