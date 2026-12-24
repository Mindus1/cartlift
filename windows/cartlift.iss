; The installer for Windows. windows/build.sh says the version and where the result goes.

[Setup]
AppId=io.github.mindus1.cartlift
AppName=Cartlift
AppVersion={#Version}
AppPublisher=Mindus1
AppPublisherURL=https://github.com/Mindus1/cartlift
UninstallDisplayName=Cartlift
UninstallDisplayIcon={app}\Cartlift.exe
OutputBaseFilename=Cartlift-v{#Version}-windows-x64-setup
SetupIconFile=..\assets\app.ico
WizardStyle=modern dynamic
Compression=lzma2/max
SolidCompression=yes
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Into the user's own folder, because Cartlift replaces its own file when it updates itself.
PrivilegesRequired=lowest
DefaultDirName={autopf}\Cartlift
DisableProgramGroupPage=yes
; The language of Windows, like Cartlift itself.
ShowLanguageDialog=no

[Languages]
Name: en; MessagesFile: compiler:Default.isl
Name: de; MessagesFile: compiler:Languages\German.isl
Name: es; MessagesFile: compiler:Languages\Spanish.isl
Name: fr; MessagesFile: compiler:Languages\French.isl
Name: ja; MessagesFile: compiler:Languages\Japanese.isl

[Files]
Source: ..\target\release\Cartlift.exe; DestDir: {app}; Flags: ignoreversion
Source: ..\LICENSE; DestDir: {app}; Flags: ignoreversion
Source: ..\THIRD-PARTY.md; DestDir: {app}; Flags: ignoreversion

[Icons]
Name: {autoprograms}\Cartlift; Filename: {app}\Cartlift.exe

[Run]
Filename: {app}\Cartlift.exe; Description: {cm:LaunchProgram,Cartlift}; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; What an update left. Keys that somebody put beside the program stay.
Type: files; Name: {app}\~cartlift-old.tmp

[Code]
{ Windows would show this version for ever, also after Cartlift has updated itself. }
procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#SetupSetting("AppId")}_is1', 'DisplayVersion');
end;

function IsRunning(Name: String): Boolean;
begin
  Result := False;
  if FileExists(Name) then
    try
      TFileStream.Create(Name, fmOpenReadWrite).Free;
    except
      Result := True;
    end;
end;

{ Windows keeps the file of a running program, so the uninstaller would leave it behind. }
function InitializeUninstall: Boolean;
begin
  Result := True;
  while Result and IsRunning(ExpandConstant('{app}\Cartlift.exe')) do
    Result := SuppressibleMsgBox(FmtMessage(SetupMessage(msgUninstallAppRunningError), ['Cartlift']), mbError, MB_OKCANCEL, IDCANCEL) = IDOK;
end;
