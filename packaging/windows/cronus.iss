; The installer of Cronus for Windows. build.ps1 makes it and gives the values it does not know:
; AppVersion, Programs (the folder with the built programs), Picture and, for a signed one, Signed.

#define AppName "Cronus"
#define Window "cronus-desktop.exe"
#define Command "cronus.exe"
; By this the program that is started again knows why it was not replaced.
#define StillRunning "--still-running"
#define Repository "https://github.com/cronusio/cronus"

[Setup]
; By this an installation is recognised by the next one. It never changes.
AppId={{6E0B7C55-2F0D-4C58-9C0B-3D9B5B0E4A71}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppName}
AppPublisherURL={#Repository}
AppSupportURL={#Repository}/issues
VersionInfoVersion={#AppVersion}
OutputBaseFilename=cronus-{#AppVersion}-x64-setup

SetupArchitecture=x64
MinVersion=10.0.17763

; For the person alone, or for everyone; an earlier installation is replaced where it is.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
DefaultDirName={autopf}\{#AppName}
DisableDirPage=auto
DisableProgramGroupPage=yes

ShowLanguageDialog=no
WizardStyle=modern dynamic
SetupIconFile=..\..\crates\cronus-desktop\assets\icon.ico
WizardSmallImageFile={#Picture}
WizardSmallImageFileDynamicDark={#Picture}
UninstallDisplayIcon={app}\{#Window}
UninstallDisplayName={#AppName}
; The script asks for a running program to be closed, the same way before removing.
CloseApplications=no
ChangesEnvironment=yes

#ifdef Signed
SignTool=product
SignedUninstaller=yes
  #define SignFlag " signonce"
#else
  #define SignFlag ""
#endif

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[Messages]
en.UninstalledAll=%1 was removed from your computer.%n%nYour settings and the list of your projects stay in the folder .cronus in your home folder. Your projects were not touched.
ru.UninstalledAll=Программа %1 удалена с вашего компьютера.%n%nВаши настройки и список проектов остались в папке .cronus в вашей домашней папке. Сами проекты не тронуты.

[CustomMessages]
en.TerminalCommand=Use the command "cronus" in the terminal
ru.TerminalCommand=Команда «cronus» в терминале
en.TerminalGroup=Terminal:
ru.TerminalGroup=Терминал:
en.UpdatesGroup=Updates:
ru.UpdatesGroup=Обновления:
en.LookForVersions=Look for new versions once a day
ru.LookForVersions=Искать новые версии раз в день
en.RefusedPersonal=Cronus keeps your settings and the list of your projects in this folder, so the program cannot be in it. Choose another one.
ru.RefusedPersonal=В этой папке Cronus хранит ваши настройки и список проектов, поэтому программу сюда поставить нельзя. Выберите другую.
en.RefusedProject=This is a home folder or the folder of a project, so the program cannot be in it. Choose another one, for example a new folder inside it.
ru.RefusedProject=Это домашняя папка или папка проекта, поэтому программу сюда поставить нельзя. Выберите другую, например новую папку внутри неё.
en.RefusedCharacters=The folder cannot have ";" or "%" in its path: the terminal would not find Cronus there. Choose another one.
ru.RefusedCharacters=В пути к папке не должно быть знаков «;» и «%»: терминал не найдёт там Cronus. Выберите другую.
; The system names the buttons of this message in its own words, so the text does not.
en.StillRunning=Cronus is running. Close it and try again.
ru.StillRunning=Cronus запущен. Закройте его и попробуйте снова.
en.StillRunningEnd=Cronus is running. Close it and start again.
ru.StillRunningEnd=Cronus запущен. Закройте его и начните снова.
; Read only in a log: these end an update, which asks nobody.
en.NoSign=The program that asked for the update is not there.
ru.NoSign=Нет программы, которая запросила обновление.
en.NotKept=The programs that are there could not be copied for the way back.
ru.NotKept=Не удалось скопировать имеющиеся программы на случай возврата.
en.CommandFailed=The command "cronus" could not be set up for the terminal. Everything else is installed.
ru.CommandFailed=Не удалось настроить команду «cronus» для терминала. Всё остальное установлено.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "command"; Description: "{cm:TerminalCommand}"; GroupDescription: "{cm:TerminalGroup}"
Name: "look"; Description: "{cm:LookForVersions}"; GroupDescription: "{cm:UpdatesGroup}"; Flags: unchecked

[Files]
Source: "{#Programs}\{#Window}"; DestDir: "{app}"; Flags: ignoreversion{#SignFlag}
Source: "{#Programs}\{#Command}"; DestDir: "{app}\bin"; Flags: ignoreversion{#SignFlag}
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[UninstallDelete]
; Written by the script below.
Type: files; Name: "{app}\installation.json"

[InstallDelete]
; The shortcut of an earlier installation, when it is not wanted any more.
Type: files; Name: "{autodesktop}\{#AppName}.lnk"; Tasks: not desktopicon

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#Window}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#Window}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#Window}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[Code]
#include "folders.iss"

const
  { How long an update waits for the program that asked for it to close. }
  ClosesWithin = 60000;
  AsksEvery = 200;

var
  { The file by which the program that asked for an update sees that the installer is ready. }
  Sign: TFileStream;
  { The program was told to close, so one is started again, whatever comes of the update. }
  IsOwed: Boolean;
  { A program went on running, so nothing was replaced. The one that is started says so. }
  IsHeldUp: Boolean;
  { Files are being replaced, and all of them are. }
  IsBegun, IsDone: Boolean;

{ The program itself asked for this installation, and names the file it watches. }
function SignOfUpdate: String;
begin
  Result := ExpandConstant('{param:update}');
end;

function AnyRuns: Boolean;
begin
  Result := IsRunning(ExpandConstant('{app}\{#Window}')) or IsRunning(ExpandConstant('{app}\bin\{#Command}'));
end;

{ What keeps this folder from being used, in words, or nothing. }
function RefusalInWords(const Folder: String): String;
begin
  Result := Refusal(Folder, GetEnv('CRONUS_HOME'));
  if Result <> '' then
    Result := CustomMessage(Result);
end;

{ Asks until no program runs from the folder. False when the person gives up, and at once when
  nobody can be asked. }
function AllClosed: Boolean;
begin
  Result := True;
  while AnyRuns do
    if SuppressibleMsgBox(CustomMessage('StillRunning'), mbError, MB_RETRYCANCEL, IDCANCEL) <> IDRETRY then
    begin
      Result := False;
      Exit;
    end;
end;

{ Tells the program that asked for the update to close, and waits for it. What went wrong, or
  nothing. }
function ClosedForUpdate: String;
var
  Waited: Integer;
begin
  Result := '';
  try
    Sign := TFileStream.Create(SignOfUpdate, fmOpenRead or fmShareExclusive);
  except
    Result := CustomMessage('NoSign');
    Exit;
  end;
  IsOwed := True;
  Waited := 0;
  while AnyRuns and (Waited < ClosesWithin) do
  begin
    Sleep(AsksEvery);
    Waited := Waited + AsksEvery;
  end;
  IsHeldUp := AnyRuns;
  if IsHeldUp then
    Result := CustomMessage('StillRunningEnd');
end;

{ Copies one program, when it is there. }
function CopyProgram(const From, Into: String): Boolean;
begin
  Result := not FileExists(From) or (ForceDirectories(ExtractFileDir(Into)) and CopyFile(From, Into, False));
end;

{ Copies the programs that are there, for an installation that breaks off between them. }
function KeepPrograms: Boolean;
begin
  Result := CopyProgram(ExpandConstant('{app}\{#Window}'), ExpandConstant('{tmp}\before\{#Window}'))
    and CopyProgram(ExpandConstant('{app}\bin\{#Command}'), ExpandConstant('{tmp}\before\bin\{#Command}'));
end;

procedure PutProgramsBack;
begin
  if not CopyProgram(ExpandConstant('{tmp}\before\{#Window}'), ExpandConstant('{app}\{#Window}'))
    or not CopyProgram(ExpandConstant('{tmp}\before\bin\{#Command}'), ExpandConstant('{app}\bin\{#Command}')) then
    Log('The programs from before could not be put back.');
end;

{ Puts the command into the search path of those it is installed for, or takes it out. }
function SetCommand(const Wanted: Boolean): Boolean;
var
  Root: HKEY;
  Key, Before, After: String;
begin
  if IsAdminInstallMode then
  begin
    Root := HKEY_LOCAL_MACHINE;
    Key := 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';
  end
  else
  begin
    Root := HKEY_CURRENT_USER;
    Key := 'Environment';
  end;

  Before := '';
  if RegValueExists(Root, Key, 'Path') and not RegQueryStringValue(Root, Key, 'Path', Before) then
  begin
    { It is there and cannot be read: writing would lose it. }
    Result := False;
    Exit;
  end;

  if Wanted then
    After := WithEntry(Before, ExpandConstant('{app}\bin'))
  else
    After := WithoutEntry(Before, ExpandConstant('{app}\bin'));

  if After = Before then
    Result := True
  else if After = '' then
    Result := RegDeleteValue(Root, Key, 'Path')
  else
    { It keeps the type of a value that is there, so entries with variables go on working. }
    Result := RegWriteStringValue(Root, Key, 'Path', After);
end;

{ Leaves word for the program: who put it here, for whom, and whether it may look for new
  versions. Not in the folder of the person, who may be somebody else than the administrator. }
function LeaveWord: Boolean;
var
  Audience, Look: String;
begin
  if IsAdminInstallMode then Audience := 'everyone' else Audience := 'person';
  if WizardIsTaskSelected('look') then Look := 'true' else Look := 'false';
  Result := SaveStringToFile(ExpandConstant('{app}\installation.json'),
    '{"version": 1, "origin": "installer", "audience": "' + Audience + '", "look_for_versions": ' + Look + '}' + #13#10,
    False);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  Reason: String;
begin
  Result := True;
  if (CurPageID <> wpSelectDir) or WizardSilent then
    Exit;
  Reason := RefusalInWords(WizardDirValue);
  if Reason <> '' then
  begin
    MsgBox(Reason, mbError, MB_OK);
    Result := False;
  end;
end;

{ Also reached when no page was shown. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := RefusalInWords(WizardDirValue);
  if Result <> '' then
    Exit;
  if SignOfUpdate <> '' then
    Result := ClosedForUpdate
  else if not AllClosed then
    Result := CustomMessage('StillRunningEnd');
  if (Result = '') and not KeepPrograms then
    Result := CustomMessage('NotKept');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
    IsBegun := True;
  if CurStep <> ssPostInstall then
    Exit;
  IsDone := True;
  if not SetCommand(WizardIsTaskSelected('command')) then
    SuppressibleMsgBox(CustomMessage('CommandFailed'), mbError, MB_OK, IDOK);
  if not LeaveWord then
    { The program then takes itself for a build from the source, which looks for nothing. }
    Log('installation.json could not be written.');
end;

procedure DeinitializeSetup;
var
  Code: Integer;
  Word: String;
begin
  if IsBegun and not IsDone then
    PutProgramsBack;
  if not IsOwed then
    Exit;
  Sign.Free;
  if IsHeldUp then
    Word := '{#StillRunning}';
  { For the person, also when an administrator installed it. }
  if not ExecAsOriginalUser(ExpandConstant('{app}\{#Window}'), Word, '', SW_SHOWNORMAL, ewNoWait, Code) then
    Log('Cronus could not be started again: ' + SysErrorMessage(Code));
end;

function InitializeUninstall: Boolean;
begin
  Result := AllClosed;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if (CurUninstallStep = usUninstall) and not SetCommand(False) then
    Log('The search path could not be changed.');
end;
