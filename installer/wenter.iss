; Installs Wenter for everyone on this PC. Build it with scripts\build-installer.ps1,
; which passes Version, Files and Output in.

#define Name "Wenter"
#define Program "wenter.exe"
#define Settings "wenter-settings.exe"
#define Url "https://github.com/powoftech/wenter"

[Setup]
; Winget and later installers find Wenter by this. Never change it.
AppId=Wenter
AppName={#Name}
AppVersion={#Version}
AppVerName={#Name}
AppPublisher=Wenter
AppPublisherURL={#Url}
AppSupportURL={#Url}/issues
VersionInfoVersion={#Version}
DefaultDirName={autopf}\wenter
; The scheduled task runs this program as administrator, so it has to stay in a
; folder that only administrators can change.
DisableDirPage=yes
UsePreviousAppDir=no
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
; Windows 11
MinVersion=10.0.22000
SetupIconFile=..\assets\wenter.ico
UninstallDisplayIcon={app}\{#Program}
WizardStyle=modern dynamic
Compression=lzma2/max
SolidCompression=yes
OutputDir={#Output}
OutputBaseFilename=wenter-{#Version}-x64-setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "vi"; MessagesFile: "languages\Vietnamese.isl"

[CustomMessages]
en.StillOpen=Wenter could not be closed. Exit it from the notification area, then try again.
vi.StillOpen=Không đóng được Wenter. Hãy thoát Wenter ở khay hệ thống rồi thử lại.
en.TaskFailed=Wenter could not be set up to start with Windows (code %1).
vi.TaskFailed=Không thiết lập được để Wenter khởi động cùng Windows (mã %1).
en.OldHelper=Window Centering Helper is running. Both apps react to the same keys, so close it and turn off its startup before you use Wenter.%n%nContinue?
vi.OldHelper=Window Centering Helper đang chạy. Hai ứng dụng dùng chung phím, nên hãy đóng nó và tắt tự khởi động của nó trước khi dùng Wenter.%n%nTiếp tục?

[Files]
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Files}\THIRD-PARTY-LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Files}\{#Settings}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Files}\{#Program}"; DestDir: "{app}"; Flags: ignoreversion; AfterInstall: RegisterTask

[Icons]
Name: "{autoprograms}\{#Name}"; Filename: "{app}\{#Program}"

[Run]
Filename: "{app}\{#Program}"; Description: "{cm:LaunchProgram,{#Name}}"; Flags: postinstall nowait skipifsilent runasoriginaluser
; A silent update leaves Wenter as it found it.
Filename: "{app}\{#Program}"; Flags: nowait runasoriginaluser; Check: RestartsSilently

[UninstallDelete]
; So that settings open the first time after installing again.
Type: files; Name: "{userappdata}\wenter\opened"

[Code]
var
  WasRunning: Boolean;

{ Returns Wenter's exit code, or -1 if it could not start. }
function RunWenter(Option: String): Integer;
begin
  if not Exec(ExpandConstant('{app}\{#Program}'), Option, '', SW_HIDE, ewWaitUntilTerminated, Result) then
    Result := -1;
end;

function IsInstalled: Boolean;
begin
  Result := FileExists(ExpandConstant('{app}\{#Program}'));
end;

function IsOldHelperRunning: Boolean;
var
  Locator, Service, Processes: Variant;
begin
  Result := False;
  try
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Service := Locator.ConnectServer('.', 'root\CIMV2');
    Processes := Service.ExecQuery(
      'SELECT ProcessId FROM Win32_Process WHERE Name = "WindowCenteringHelper.exe"');
    Result := Processes.Count > 0;
  except
    { Only a warning depends on this. }
  end;
end;

function InitializeSetup: Boolean;
begin
  Result := True;
  if not WizardSilent and IsOldHelperRunning then
    Result := MsgBox(CustomMessage('OldHelper'), mbConfirmation, MB_YESNO) = IDYES;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  WasRunning := FindWindowByClassName('wenter-agent') <> 0;
  if IsInstalled and (RunWenter('--exit') <> 0) then
    Result := CustomMessage('StillOpen');
end;

function RestartsSilently: Boolean;
begin
  Result := WizardSilent and WasRunning;
end;

procedure RegisterTask;
var
  Code: Integer;
begin
  Code := RunWenter('--register-task');
  if Code <> 0 then
    RaiseException(FmtMessage(CustomMessage('TaskFailed'), [IntToStr(Code)]));
end;

function InitializeUninstall: Boolean;
begin
  Result := (not IsInstalled) or (RunWenter('--exit') = 0);
  if not Result then
    SuppressibleMsgBox(CustomMessage('StillOpen'), mbError, MB_OK, IDOK);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if (Step = usUninstall) and IsInstalled then
    RunWenter('--unregister-task');
end;
