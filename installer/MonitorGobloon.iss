; Monitor Gobloon installer (Inno Setup 6).
; Build: iscc /DAppVersion=0.1.0 installer\MonitorGobloon.iss  (after `cargo build --release`)
; Output: target\installer\MonitorGobloon-<version>-setup.exe

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

#define AppName "Monitor Gobloon"
#define AppExe "MonitorGobloon.exe"

[Setup]
AppId={{9D1EBF32-544C-4FFB-A7F2-94697FB62618}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=h0use
AppPublisherURL=https://github.com/h0useRus/MonitorGobloon
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=..\target\installer
OutputBaseFilename=MonitorGobloon-{#AppVersion}-setup
SetupIconFile=..\assets\icon\MonitorGobloon.ico
UninstallDisplayIcon={app}\{#AppExe}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; No drivers or services: installs for the current user without administrator rights (the
; dialog offers all users too).
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
; The tray app and the panel hold these mutexes (mg-platform sys.rs single_instance): setup and
; uninstall ask to close them first.
AppMutex=MonitorGobloon.tray,MonitorGobloon.panel

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
en.DesktopIcon=Create a desktop shortcut
ru.DesktopIcon=Создать ярлык на рабочем столе
en.Autostart=Start with Windows
ru.Autostart=Запускать вместе с Windows

[Tasks]
Name: "autostart"; Description: "{cm:Autostart}"
Name: "desktopicon"; Description: "{cm:DesktopIcon}"; Flags: unchecked

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
; The panel (opened from the tray).
Source: "..\target\release\MonitorGobloonPanel.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\lang\*.ftl"; DestDir: "{app}\lang"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
; "Start with Windows". Later the panel sets this value itself; uninstall always removes it.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "MonitorGobloon"; ValueData: """{app}\{#AppExe}"""; Tasks: autostart
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "MonitorGobloon"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent
; An update started by the tray (/UPDATE=1, silent): start it again.
Filename: "{app}\{#AppExe}"; Flags: nowait runasoriginaluser; Check: IsUpdate

[Code]
{ Started by Monitor Gobloon's updater (MonitorGobloon.exe runs the new setup with /UPDATE=1). }
function IsUpdate(): Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

{ An update: the tray and the panel are closing; give them up to 15 seconds. }
function InitializeSetup(): Boolean;
var
  Waited: Integer;
begin
  if IsUpdate() then
  begin
    Waited := 0;
    while CheckForMutexes('MonitorGobloon.tray,MonitorGobloon.panel') and (Waited < 15000) do
    begin
      Sleep(250);
      Waited := Waited + 250;
    end;
  end;
  Result := True;
end;
