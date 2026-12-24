{ What the installer decides about folders and about the search path. It changes nothing by itself,
  so that tests.iss can run all of it without installing anything. }

function SameFolder(const One, Other: String): Boolean;
begin
  Result := CompareText(RemoveBackslashUnlessRoot(Trim(One)), RemoveBackslashUnlessRoot(Trim(Other))) = 0;
end;

{ Where the last entry of a search path that names this folder begins, or 0. }
function EntryAt(const Paths, Folder: String): Integer;
var
  Start, Position: Integer;
begin
  Result := 0;
  Start := 1;
  for Position := 1 to Length(Paths) + 1 do
    if (Position > Length(Paths)) or (Paths[Position] = ';') then
    begin
      if (Position > Start) and SameFolder(Copy(Paths, Start, Position - Start), Folder) then
        Result := Start;
      Start := Position + 1;
    end;
end;

{ The search path with this folder at its end; unchanged when the folder is there already. }
function WithEntry(const Paths, Folder: String): String;
begin
  if EntryAt(Paths, Folder) > 0 then
    Result := Paths
  else if Paths = '' then
    Result := Folder
  else
    { Also after a separator that is there already: WithoutEntry then gives back the same text. }
    Result := Paths + ';' + Folder;
end;

{ The search path without this folder, every other character as it was. }
function WithoutEntry(const Paths, Folder: String): String;
var
  Start, Next: Integer;
begin
  Result := Paths;
  Start := EntryAt(Paths, Folder);
  if Start = 0 then
    Exit;
  Next := Start;
  while (Next <= Length(Paths)) and (Paths[Next] <> ';') do
    Next := Next + 1;
  if Start > 1 then
    { With the separator before it. }
    Delete(Result, Start - 1, Next - Start + 1)
  else
    { With the one after it. }
    Delete(Result, Start, Next - Start + 1);
end;

{ Why the program cannot be in this folder: the name of a message, or nothing when it can. }
function Refusal(const Folder, NamedByPerson: String): String;
var
  Whole: String;
begin
  Whole := AddBackslash(Folder);
  Result := '';
  if (Pos(';', Folder) > 0) or (Pos('%', Folder) > 0) then
    { The search path would read these characters as something else. }
    Result := 'RefusedCharacters'
  else if Pos('\.cronus\', Lowercase(Whole)) > 0 then
    Result := 'RefusedPersonal'
  else if (NamedByPerson <> '') and (Pos(Lowercase(AddBackslash(NamedByPerson)), Lowercase(Whole)) = 1) then
    Result := 'RefusedPersonal'
  else if DirExists(Whole + '.cronus') or DirExists(Whole + '.git') or FileExists(Whole + '.git') then
    { The home folder of a person, or a project. }
    Result := 'RefusedProject';
end;

{ Whether a program runs from this file: the system lets nobody write to it then. }
function IsRunning(const Program_: String): Boolean;
var
  Stream: TFileStream;
begin
  Result := False;
  if not FileExists(Program_) then
    Exit;
  try
    Stream := TFileStream.Create(Program_, fmOpenReadWrite or fmShareDenyNone);
    Stream.Free;
  except
    Result := True;
  end;
end;
