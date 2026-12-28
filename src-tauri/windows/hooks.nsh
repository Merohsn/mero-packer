; Explorer right-click entries for Mero Packer, written at install time for the
; current user so they are there before the app is ever launched. These mirror
; src-tauri/src/shell_verbs.rs and the WiX fragment used by the MSI.

!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerExtract" "MUIVerb" "Mero Packer"
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerExtract" "Icon" '$\"$INSTDIR\mero-packer.exe$\",0'
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerExtract" "MultiSelectModel" "Player"
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerExtract" "AppliesTo" "System.FileExtension:=.7z OR System.FileExtension:=.zip OR System.FileExtension:=.zipx OR System.FileExtension:=.rar OR System.FileExtension:=.tar OR System.FileExtension:=.gz OR System.FileExtension:=.tgz OR System.FileExtension:=.bz2 OR System.FileExtension:=.xz OR System.FileExtension:=.zst"
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerExtract\shell\01extracthere" "MUIVerb" "Extract Here"
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerExtract\shell\01extracthere\command" "" '$\"$INSTDIR\mero-packer.exe$\" --extract-here $\"%1$\"'
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerExtract\shell\02extractto" "MUIVerb" "Extract to folder"
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerExtract\shell\02extractto\command" "" '$\"$INSTDIR\mero-packer.exe$\" --extract-to $\"%1$\"'

  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerExtract" "MUIVerb" "Mero Packer"
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerExtract" "Icon" '$\"$INSTDIR\mero-packer.exe$\",0'
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerExtract" "MultiSelectModel" "Player"
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerExtract\shell\01extracthere" "MUIVerb" "Extract Here"
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerExtract\shell\01extracthere\command" "" '$\"$INSTDIR\mero-packer.exe$\" --extract-here $\"%1$\"'
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerExtract\shell\02extractto" "MUIVerb" "Extract to folder"
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerExtract\shell\02extractto\command" "" '$\"$INSTDIR\mero-packer.exe$\" --extract-to $\"%1$\"'

  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerAdd" "MUIVerb" "Mero Packer"
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerAdd" "Icon" '$\"$INSTDIR\mero-packer.exe$\",0'
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerAdd" "MultiSelectModel" "Player"
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerAdd\shell\01add" "MUIVerb" "Add to archive..."
  WriteRegStr HKCU "Software\Classes\*\shell\MeroPackerAdd\shell\01add\command" "" '$\"$INSTDIR\mero-packer.exe$\" --add $\"%1$\"'

  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerAdd" "MUIVerb" "Mero Packer"
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerAdd" "Icon" '$\"$INSTDIR\mero-packer.exe$\",0'
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerAdd" "MultiSelectModel" "Player"
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerAdd\shell\01add" "MUIVerb" "Add to archive..."
  WriteRegStr HKCU "Software\Classes\Directory\shell\MeroPackerAdd\shell\01add\command" "" '$\"$INSTDIR\mero-packer.exe$\" --add $\"%1$\"'

  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\MeroPackerAdd" "MUIVerb" "Mero Packer"
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\MeroPackerAdd" "Icon" '$\"$INSTDIR\mero-packer.exe$\",0'
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\MeroPackerAdd" "MultiSelectModel" "Player"
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\MeroPackerAdd\shell\01addfolder" "MUIVerb" "Add to archive..."
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\MeroPackerAdd\shell\01addfolder\command" "" '$\"$INSTDIR\mero-packer.exe$\" --add-folder $\"%V$\"'

  WriteRegStr HKCU "Software\Classes\Drive\shell\MeroPackerAdd" "MUIVerb" "Mero Packer"
  WriteRegStr HKCU "Software\Classes\Drive\shell\MeroPackerAdd" "Icon" '$\"$INSTDIR\mero-packer.exe$\",0'
  WriteRegStr HKCU "Software\Classes\Drive\shell\MeroPackerAdd" "MultiSelectModel" "Player"
  WriteRegStr HKCU "Software\Classes\Drive\shell\MeroPackerAdd\shell\01addfolder" "MUIVerb" "Add to archive..."
  WriteRegStr HKCU "Software\Classes\Drive\shell\MeroPackerAdd\shell\01addfolder\command" "" '$\"$INSTDIR\mero-packer.exe$\" --add-folder $\"%V$\"'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  DeleteRegKey HKCU "Software\Classes\*\shell\MeroPackerExtract"
  DeleteRegKey HKCU "Software\Classes\*\shell\MeroPackerAdd"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\MeroPackerExtract"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\MeroPackerAdd"
  DeleteRegKey HKCU "Software\Classes\Directory\Background\shell\MeroPackerAdd"
  DeleteRegKey HKCU "Software\Classes\Drive\shell\MeroPackerAdd"
!macroend
