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

  ; The Windows 11 menu needs the package certificate trusted in a Local
  ; Computer store, and the package registered. Both need administrator rights
  ; and the setup exe is a per-user install, so this is the one elevation prompt
  ; in the whole installer.
  ; The script file next to the exe does both steps and writes its log before
  ; it starts, so a failed run leaves evidence instead of silence.
  ExecShell "runas" "powershell.exe" "-NoLogo -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File $\"$INSTDIR\MeroPacker-register.ps1$\""
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  DeleteRegKey HKCU "Software\Classes\*\shell\MeroPackerExtract"
  DeleteRegKey HKCU "Software\Classes\*\shell\MeroPackerAdd"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\MeroPackerExtract"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\MeroPackerAdd"
  DeleteRegKey HKCU "Software\Classes\Directory\Background\shell\MeroPackerAdd"
  DeleteRegKey HKCU "Software\Classes\Drive\shell\MeroPackerAdd"
  ExecShell "runas" "powershell.exe" "-NoLogo -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -Command $\"Get-AppxPackage MeroPacker | Remove-AppxPackage; certutil -delstore TrustedPeople 34024FCC660108A2BFB15D6DAD7E6AA774FE262F; certutil -delstore Root 34024FCC660108A2BFB15D6DAD7E6AA774FE262F$\""
!macroend
