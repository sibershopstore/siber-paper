!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHCTX "Software\Classes\SiberPaper.PDF" "" "Siber Paper PDF Document"
  WriteRegStr SHCTX "Software\Classes\SiberPaper.PDF" "FriendlyTypeName" "Siber Paper PDF Document"
  WriteRegStr SHCTX "Software\Classes\SiberPaper.PDF\DefaultIcon" "" "$INSTDIR\siber-paper-desktop.exe,0"
  WriteRegStr SHCTX "Software\Classes\SiberPaper.PDF\shell\open\command" "" '"$INSTDIR\siber-paper-desktop.exe" "%1"'
  WriteRegStr SHCTX "Software\Classes\.pdf\OpenWithProgids" "SiberPaper.PDF" ""
  WriteRegStr SHCTX "Software\Classes\Applications\siber-paper-desktop.exe\SupportedTypes" ".pdf" ""
  WriteRegStr SHCTX "Software\Classes\Applications\siber-paper-desktop.exe\shell\open\command" "" '"$INSTDIR\siber-paper-desktop.exe" "%1"'
  WriteRegStr SHCTX "Software\Siber Paper\Capabilities" "ApplicationName" "Siber Paper"
  WriteRegStr SHCTX "Software\Siber Paper\Capabilities" "ApplicationDescription" "Free offline PDF viewer and editor"
  WriteRegStr SHCTX "Software\Siber Paper\Capabilities\FileAssociations" ".pdf" "SiberPaper.PDF"
  WriteRegStr SHCTX "Software\RegisteredApplications" "Siber Paper" "Software\Siber Paper\Capabilities"
  System::Call 'shell32.dll::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue SHCTX "Software\RegisteredApplications" "Siber Paper"
  DeleteRegKey SHCTX "Software\Siber Paper"
  DeleteRegValue SHCTX "Software\Classes\.pdf\OpenWithProgids" "SiberPaper.PDF"
  DeleteRegKey SHCTX "Software\Classes\SiberPaper.PDF"
  DeleteRegKey SHCTX "Software\Classes\Applications\siber-paper-desktop.exe"
  System::Call 'shell32.dll::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend
