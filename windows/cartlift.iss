; The installer for Windows. windows/build.sh says the version and where the result goes.

[Setup]
AppId=io.github.ferrichrome.cartlift
AppName=Cartlift
AppVersion={#Version}
AppPublisher=Ferrichrome
AppPublisherURL=https://github.com/ferrichrome/cartlift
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
DefaultDirName={code:Place}
DisableProgramGroupPage=yes
; The language of Windows, like Cartlift itself.
ShowLanguageDialog=no

[Languages]
Name: en; MessagesFile: compiler:Default.isl
Name: de; MessagesFile: compiler:Languages\German.isl
Name: es; MessagesFile: compiler:Languages\Spanish.isl
Name: fr; MessagesFile: compiler:Languages\French.isl
Name: ja; MessagesFile: compiler:Languages\Japanese.isl

[Dirs]
; The uninstaller takes an empty folder away, also one that was there already.
Name: {app}; Flags: uninsalwaysuninstall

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
const
  Programs = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\';
  { Up to 0.2.1 Cartlift had this ID, so for Windows it is another program. }
  Before = Programs + 'io.github.mindus1.cartlift_is1';

function ValueBefore(Name: String): String;
begin
  Result := '';
  RegQueryStringValue(HKCU, Before, Name, Result);
end;

{ Where it is already, or there would be two. }
function Place(Param: String): String;
begin
  Result := ValueBefore('Inno Setup: App Path');
  if Result = '' then
    Result := ExpandConstant('{autopf}\Cartlift');
end;

{ What was just installed has replaced it. Its uninstaller would remove the new one. }
procedure ForgetBefore;
var
  Uninstaller: String;
begin
  if CompareText(ValueBefore('Inno Setup: App Path'), ExpandConstant('{app}')) <> 0 then
    Exit;
  Uninstaller := RemoveQuotes(ValueBefore('UninstallString'));
  DeleteFile(Uninstaller);
  DeleteFile(ChangeFileExt(Uninstaller, '.dat'));
  RegDeleteKeyIncludingSubkeys(HKCU, Before);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    ForgetBefore;
    { Windows would show this version for ever, also after Cartlift has updated itself. }
    RegDeleteValue(HKCU, Programs + '{#SetupSetting("AppId")}_is1', 'DisplayVersion');
  end;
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
