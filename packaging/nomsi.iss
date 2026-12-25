; Builds the Windows installer: iscc /DAppVersion=1.0.0 packaging\nomsi.iss
#ifndef AppVersion
  #error Pass the version with /DAppVersion=x.y.z
#endif

[Setup]
; Identifies Nomsi for upgrades and uninstall. Never change it.
AppId={{6B0B7C52-3C0E-4E0B-9B7A-6E6F6D736901}
AppName=Nomsi
AppVersion={#AppVersion}
AppPublisherURL=https://github.com/101t/snake
DefaultDirName={autopf}\Nomsi
DisableProgramGroupPage=yes
; Installs for the current user, so no administrator password is needed.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\nomsi.exe
OutputDir=..\dist
OutputBaseFilename=nomsi-{#AppVersion}-windows-setup
WizardStyle=modern

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"

[Files]
Source: "..\target\release\nomsi.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Nomsi"; Filename: "{app}\nomsi.exe"
Name: "{autodesktop}\Nomsi"; Filename: "{app}\nomsi.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\nomsi.exe"; Description: "{cm:LaunchProgram,Nomsi}"; Flags: nowait postinstall skipifsilent
