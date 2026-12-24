# folders — Folders of Cronus

Depends on: —

## Purpose

Three places, each with one owner: the program folder belongs to the installation, the person's folder to the person, and the Cronus folder of a project to those who work on the project. This component says what lies where; how the program folder comes about is the matter of delivery.

## Requirements

### folders.1 — The person's folder

What Cronus keeps for the person lies in the folder `.cronus` in their home folder, under the same name on every operating system. It holds the settings, the interface file and, once there are such, the plugins the person installed and the files of the home workspace, for which it is what the Cronus folder is for a project. The variable of the environment `CRONUS_HOME`, when it holds a complete path, names another folder in its place, for a trial or a second set of settings; a value that is not a complete path is not used and the log says so. Nothing Cronus keeps for the person lies anywhere else, except secrets, which go to the secure store of the operating system.

- Accept: after a start with no such folder the settings are found in `.cronus` in the home folder; with `CRONUS_HOME` naming another folder everything is written there and nothing in the home folder changes; with `CRONUS_HOME` set to `here` the home folder is used and the log says why
- Rev: 1 — C94
- Assumption: the names of the folder and of the variable may change until the first published release — if wrong: the old names go on being read beside the new ones

### folders.2 — What travels and what stays

In the person's folder and in that of a project everything lies in one of two parts. Directly in the folder lies what may be copied to another computer or shared, and it holds true there. In the local part, the folder `local`, lies what is true on this device only: the open projects with their pictures and names, the place of the window, the comments of a development build, logs, caches and downloaded updates. Deleting the local part loses no setting. Cronus writes a file into the folder, beside the local part, that keeps out of version control the local part, unfinished files and the empty files by which programs wait for each other, which lie beside the file they are about; one that is there already is left as it is.

- Accept: after a session with a project, a picture and a changed theme, the folder itself holds the settings, the interface file, the file for version control and what that file leaves out, and all else is in the local part; with the local part deleted the program starts with the chosen theme and no projects; a repository made of the folder offers nothing of the local part
- Rev: 1 — C94

### folders.3 — The Cronus folder of a project

What belongs to a project and is for everyone who works on it lies in `.cronus` directly in the folder of the project. It is made when there is first something to keep in it, never by opening, showing or closing a project. It is looked for in the folder of the project alone, never in the folders above it. A project whose folder is the home folder of the person has none, because `.cronus` there is the person's own.

- Accept: opening and closing a project leaves its folder as it was; a project inside the home folder without a `.cronus` of its own does not get the person's; with the home folder open as a project nothing of the project is written to the person's folder
- Rev: 1 — C94
- Open: nothing is kept for a project in its folder yet; the first setting that is shared by those who work on it brings the first file

### folders.4 — The earlier place is taken over once

Versions before this one kept their files in the folder of application data of the operating system. When the person's folder does not exist and the earlier place holds such files, the first program of Cronus that starts copies each of them to where it belongs now, before it reads any. All of them are there at once or none is: an interruption leaves the earlier state, and the next start does it anew. The files of the earlier place are neither changed nor deleted, and the log says from where to where they were copied. When the copying fails, the program starts with the defaults, saves nothing, so that the next start can try again, and says so in the log. When the person's folder exists already, nothing is taken over.

- Accept: with files in the earlier place and no person's folder, the projects, their pictures and names, the theme, the interface file and the place of the window are as before, and the earlier files are byte for byte the same; a second start copies nothing; a copying that is cut off leaves no person's folder; two programs started at once leave one whole folder
- Rev: 1 — C94

### folders.5 — The program folder is not written to

The running program writes nothing into the program folder, wherever that is. It works the same when it may only read there.

- Accept: a session with the program folder closed to writing ends with the same files in it and no failure in the log
- Rev: 1 — C94
