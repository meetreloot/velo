[Setup]
AppId={{7C44B838-BE77-4AF1-AE36-93715B196298}
AppName=Velo
AppVersion={#AppVersion}
AppPublisher=Velo
AppPublisherURL=https://github.com/meetreloot/velo
DefaultDirName={localappdata}\Programs\Velo
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
DisableWelcomePage=no
DisableProgramGroupPage=yes
WizardImageFile=wizard.bmp
WizardSmallImageFile=small.bmp
SetupIconFile=velo.ico
UninstallDisplayIcon={app}\velo.ico
OutputDir=..\release
OutputBaseFilename=Velo-{#AppVersion}-Setup-x64
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "ukrainian"; MessagesFile: "compiler:Languages\Ukrainian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\portable\velo.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "velo.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\portable\*.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\portable\focus.velo"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Velo"; Filename: "{app}\velo.exe"; IconFilename: "{app}\velo.ico"
Name: "{userdesktop}\Velo"; Filename: "{app}\velo.exe"; IconFilename: "{app}\velo.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\velo.exe"; Description: "{cm:LaunchProgram,Velo}"; Flags: nowait postinstall skipifsilent
