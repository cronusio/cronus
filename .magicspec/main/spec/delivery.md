# delivery — Installation and updates

Depends on: design, folders, settings, shell

## Purpose

The way of the program onto a computer, from one version to another and off it again. The first stage does it on Windows (P4); what is said here of the person's choices, of trust and of the way back holds for the other operating systems when they come, each with the form of installation that is usual there.

## Requirements

### delivery.1 — Installing

One file installs Cronus. It speaks English and Russian, in the language of the operating system at first, and asks in this order: for whom (delivery.2), into which folder, and three choices on one page: a shortcut on the desktop, the command `cronus` in the terminal (delivery.3) and whether Cronus may look for new versions (delivery.5). At its end it offers to start Cronus. It installs the window and the command line together. Started without questions, it takes the proposed answers, and looking for new versions is then not allowed.

- Accept: on a computer without Cronus each path through the questions ends with a program that starts from the menu of the system; the language follows that of the system; a run without questions installs for the person alone and does not allow the looking
- Rev: 1 — C95

### delivery.2 — For whom and where

The person installs for themselves, which is proposed and needs no rights of an administrator, or for everyone on the computer, which asks for them, also at each later update. Each has its usual folder of the operating system for programs, and the person may choose another folder with either. An installation over an earlier one proposes the folder and the audience of the earlier one and replaces it. A folder that holds other files is not taken without saying so, and never the person's folder or the folder of a project.

- Accept: each audience installs into its usual folder and into a chosen one with a space and a letter outside A to Z in its path; installing again goes to the same folder without asking for it anew; choosing the person's folder is refused with a reason
- Rev: 1 — C95

### delivery.3 — The command in the terminal

With the choice taken, `cronus` works in every terminal opened afterwards, in any folder. What the person had set up for their terminals stays. Removing Cronus takes back exactly what was added.

- Accept: a new terminal answers `cronus help`; the search path of the person is the same as before after installing and removing, also when it held entries with variables
- Rev: 1 — C95

### delivery.4 — Removing

Cronus is removed where the operating system lists its programs. The program folder, the shortcuts, the command and what was entered with the operating system go; files in the program folder that the installation did not put there stay. The person's folder and the Cronus folders of projects stay, and the last page says where the person's folder is. A running Cronus is asked to close first.

- Accept: after a removal the program is in no list and no menu, the person's folder is as before, and a new installation finds the projects and the settings
- Rev: 1 — C95

### delivery.5 — Looking for a new version

Cronus looks for a new version by itself only when the person allowed it: at the installation, or by the switch in a card `Updates` of the general section (settings.6), which shows what holds now and counts from then on. It then asks once a day at most, while the window is open. By the button of the version panel (shell.12) or by the command it looks at any time. The request says nothing about the person, their files or their computer beyond what every request over the network does. A failure to reach the list is no message to the person, unless they asked.

- Accept: with a list of releases replaced in a test, nothing is requested without the permission or a press; with it, a second start on the same day requests nothing and one on the next day does; the switch and the answer given at the installation show the same until the switch is used
- Rev: 1 — C95

### delivery.6 — Only what the product published

The list of releases is signed with the key of the product, whose public half is part of the program, and names each file with its length and digest. A file is used only when the signature of the list, the length and the digest are right, and only when its version is higher than the running one, except on the way back (delivery.8). Otherwise it is deleted, the running version stays and the person reads that the update was refused and why. No setting turns the check off. A file longer than the list says is given up while it is being received.

- Accept: each of these is refused, with the running version unchanged: a list changed by one character, a list signed with another key, a file changed by one byte, a file that goes on past its length, a list that offers an older version as new
- Rev: 1 — C95
- Open: how installed copies learn a new key when the old one has to be given up

### delivery.7 — Updating

When there is a newer version, the version panel shows its number, a link to what is new and a button `Update`. Pressing it downloads the version, with the progress shown and a way to cancel; then the button reads `Restart and update`. Nothing is installed before that press. It closes the window as the person would, so that everything is kept, replaces the program in its folder for the same audience and starts the new version with the same projects. When the replacing fails, the version from before starts again and the panel says what went wrong. An update writes to the program folder and to the local part of the person's folder, and nowhere else. A new version reads what the earlier ones kept.

- Accept: an installed version goes to the next one, for each audience and from a folder of the person's choosing, with the tabs, the theme and the place of the window as before; a download that is cut off or cancelled leaves the running version and can be begun again; a replacing that is made to fail ends with the earlier version running; between the versions the person's folder differs in nothing but the local part
- Rev: 1 — C95

### delivery.8 — The way back

An update keeps the version it replaced until the next update. The card `Updates` names that version and has a button `Go back`, which does what delivery.7 does, with that version. After it Cronus does not offer the version that was left again until a still newer one is published. What the newer version kept and the earlier one does not know stays in the files.

- Accept: after an update `Go back` starts the earlier version with the same projects and settings, and the left version is not offered; a setting that only the newer version knows is still in the file; without an update before there is no button
- Rev: 1 — C95

### delivery.9 — Who brings the updates

Only a copy that the installer of the product put there updates itself. A copy that a package manager of the operating system installed, and one built from the source, looks for a new version in the same way and says how it is updated instead of showing `Update`.

- Accept: a copy built from the source shows a newer version with the link and without the button `Update`
- Rev: 1 — C95

### delivery.10 — The publisher is known to the system

The installer and the programs of a published release carry a signature that the operating system checks and that names the publisher.

- Accept: the properties of the installer and of both programs of a published release show a valid signature
- Rev: 1 — C95
- Open: who signs, a foundation that does it free of charge for open projects and is then named as the publisher, or a certificate of one's own; it is settled with the user before the first published release, and until then a build is for trials
