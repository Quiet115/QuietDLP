; The generated package must not embed build-machine file modification dates.
; Installed application files receive the installation time. User data is not
; an installer input. NSIS manual: Docs/Chapter4.html#4.8.2.7
SetDateSave off
!include "${__FILEDIR__}\protocol.nsh"
