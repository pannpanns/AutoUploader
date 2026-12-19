#ifndef AppVersion
  #error "Pass /DAppVersion to ISCC"
#endif

[Setup]
AppId=KirimVideo.AutoUploader
AppName=Lintas Klip
AppVersion={#AppVersion}
UninstallDisplayName=Lintas Klip
UninstallDisplayIcon={app}\auto-uploader.exe
DefaultDirName={localappdata}\Programs\Kirim Video
DefaultGroupName=Lintas Klip
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
SetupIconFile=..\icons\icon.ico
WizardStyle=modern
CloseApplications=yes
CloseApplicationsFilter=auto-uploader.exe
RestartApplications=no
OutputDir=..\dist
OutputBaseFilename=Lintas-Klip-Setup
Compression=lzma2
SolidCompression=yes

[Files]
Source: "..\target\release\auto-uploader.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Lintas Klip"; Filename: "{app}\auto-uploader.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\auto-uploader.exe"; Description: "Open Lintas Klip"; Flags: nowait postinstall skipifsilent

[InstallDelete]
Type: files; Name: "{autoprograms}\Kirim Video.lnk"

[UninstallDelete]
Type: files; Name: "{app}\auto-uploader.previous"
Type: files; Name: "{app}\auto-uploader.exe.previous"
Type: files; Name: "{app}\auto-uploader.update.tmp"

