; Checks folders.iss. The program made from this writes what it found to the file named by /RESULTS=
; and ends before it would install anything.

[Setup]
AppName=Tests of the Cronus installer
AppVersion=0
CreateAppDir=no
Uninstallable=no
SetupArchitecture=x64
PrivilegesRequired=lowest
OutputBaseFilename=tests

[Code]
#include "folders.iss"

var
  Results: TArrayOfString;

procedure Check(const Name: String; const Holds: Boolean);
begin
  SetArrayLength(Results, GetArrayLength(Results) + 1);
  if Holds then
    Results[GetArrayLength(Results) - 1] := 'ok      ' + Name
  else
    Results[GetArrayLength(Results) - 1] := 'FAILED  ' + Name;
end;

{ After adding and removing, the search path is the same to the character. }
procedure CheckRound(const Paths: String);
var
  Added: String;
begin
  Added := WithEntry(Paths, 'C:\Cronus\bin');
  Check('added to "' + Paths + '"', EntryAt(Added, 'C:\Cronus\bin') > 0);
  Check('begins as before: "' + Paths + '"', Copy(Added, 1, Length(Paths)) = Paths);
  Check('taken back from "' + Paths + '"', WithoutEntry(Added, 'C:\Cronus\bin') = Paths);
end;

procedure CheckSearchPath;
begin
  CheckRound('');
  CheckRound('C:\Tools');
  CheckRound('C:\Tools;');
  CheckRound('C:\Tools;;D:\More;');
  CheckRound('%USERPROFILE%\bin;%JAVA_HOME%\bin');
  CheckRound('C:\Cronus;C:\Cronus\bin2;D:\Cronus\bin');
  CheckRound('C:\Инструменты и прочее;"C:\Quoted one"');
  Check('stands alone in an empty one', WithEntry('', 'C:\Cronus\bin') = 'C:\Cronus\bin');
  Check('is added once', WithEntry('A;c:\cronus\BIN\;B', 'C:\Cronus\bin') = 'A;c:\cronus\BIN\;B');
  Check('is taken from the middle', WithoutEntry('A;C:\Cronus\bin;B', 'C:\Cronus\bin') = 'A;B');
  Check('is taken from the start', WithoutEntry('C:\Cronus\bin;B', 'C:\Cronus\bin') = 'B');
  Check('what is not there is not taken', WithoutEntry('A;C:\Cronus\bin2', 'C:\Cronus\bin') = 'A;C:\Cronus\bin2');
end;

procedure CheckFolders;
var
  Root: String;
begin
  Root := ExpandConstant('{tmp}\');
  ForceDirectories(Root + 'Программы и другое\Cronus');
  ForceDirectories(Root + 'home\.cronus');
  ForceDirectories(Root + 'project\.git');
  ForceDirectories(Root + 'worktree');
  SaveStringToFile(Root + 'worktree\.git', 'gitdir: elsewhere', False);

  Check('a usual folder', Refusal('C:\Program Files\Cronus', '') = '');
  Check('a space and other letters', Refusal(Root + 'Программы и другое\Cronus', '') = '');
  Check('the folder of the person', Refusal(Root + 'home\.cronus', '') = 'RefusedPersonal');
  Check('in the folder of the person', Refusal(Root + 'home\.Cronus\local\app', '') = 'RefusedPersonal');
  Check('a name that only begins like it', Refusal('C:\.cronus-app', '') = '');
  Check('the folder the person named', Refusal('D:\Mine\', 'd:\mine') = 'RefusedPersonal');
  Check('in the folder the person named', Refusal('D:\Mine\app', 'D:\mine') = 'RefusedPersonal');
  Check('beside the folder the person named', Refusal('D:\Mine2', 'D:\mine') = '');
  Check('the home folder', Refusal(Root + 'home', '') = 'RefusedProject');
  Check('a project', Refusal(Root + 'project', '') = 'RefusedProject');
  Check('another working tree of a project', Refusal(Root + 'worktree', '') = 'RefusedProject');
  Check('a separator of the search path', Refusal('C:\One;Two', '') = 'RefusedCharacters');
  Check('a sign of a variable', Refusal('C:\100%', '') = 'RefusedCharacters');
end;

procedure CheckRunning;
var
  File_: String;
begin
  File_ := ExpandConstant('{tmp}\still.exe');
  SaveStringToFile(File_, 'nothing', False);
  Check('a program that runs', IsRunning(ExpandConstant('{srcexe}')));
  Check('a program that does not run', not IsRunning(File_));
  Check('a program that is not there', not IsRunning(File_ + '.none'));
end;

function InitializeSetup: Boolean;
begin
  CheckSearchPath;
  CheckFolders;
  CheckRunning;
  SaveStringsToUTF8File(ExpandConstant('{param:RESULTS}'), Results, False);
  Result := False;
end;
