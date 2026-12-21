# What Routgenie Explorer changes on your system

Nothing unless you ask. This page lists what each choice changes and how it is undone.

## Files and shortcuts

- Settings live in `%APPDATA%\Routgenie Explorer`; the search index, the log and downloaded updates in
  `%LOCALAPPDATA%\Routgenie Explorer`, and so do the names and icons of the items other programs had in the last
  context menus, without names of files. Nothing is kept of those while "Remember folders you visit" is
  off.
- "Start when I sign in to Windows" is a shortcut in your Startup folder, and "Show Routgenie Explorer in the Start
  menu" one in your Start menu folder.
- Passwords for SFTP, WebDAV and FTP locations go to Windows Credential Manager, and only when you tick
  "Remember".

## The installer

The installer, if you use it, adds the uninstall entry Windows lists in Settings › Apps, for your
account, or for all users when you install it there. Only an all-users install asks for administrator
approval; it also writes the COM class described below.

## The search service

Settings › Search › Live updates installs a small Windows service, with administrator approval. It
reads only the file system's change journal and master file table, never file contents, and never
reports names inside other users' profile folders. Windows keeps it under
`HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\RoutgenieIndex`. You can remove it from the same
place.

## Open folders in Routgenie Explorer

The optional "Open folders in Routgenie Explorer" setting makes Routgenie Explorer the folder handler for your Windows account.

**For your account**, under `HKEY_CURRENT_USER\Software\Classes`: the `open` and `explore` verbs of
`Folder`, so every folder the shell opens ("Show in folder" of browsers and editors included) starts
Routgenie Explorer instead of File Explorer, and its `opennewwindow` verb, so File Explorer's "Open in new window"
opens a new Routgenie Explorer window. For the places Win+E opens (Quick access, Home and This PC) that verb is
set to Windows' own value under their `CLSID`, so Win+E stays as it was. Whatever Routgenie Explorer can't show, such as Control Panel, is handed straight to
File Explorer. Only with "Win+E and the File Explorer icon open Routgenie Explorer too", the Win+E handler as well.

**For programs running as administrator**, such as Task Manager's "Open file location": they don't
read per-user registrations, so turning the setting on also asks once for administrator approval to
register Routgenie Explorer's folder-open COM class under `HKEY_LOCAL_MACHINE\Software\Classes` (`CLSID` and `AppID`
`{8F3B6C21-4E7A-4D2B-9C5E-A1D04F7E3340}`, with "run as the signed-in user", so Routgenie Explorer never runs as
administrator). Declined, only those programs keep using File Explorer.

**Undoing it.** Whatever was there before is saved to `%APPDATA%\Routgenie Explorer\folder-handler-backup.json` and
put back exactly when you turn the setting off or run `routgenie --restore-explorer`. Turning it off or
removing Routgenie Explorer asks to remove the COM class again.

Routgenie Explorer also keeps watching for new File Explorer windows for the cases the registration can't reach,
such as `explorer.exe /select,...`. On PCs where Windows sends Win+E straight to File Explorer without
asking the registration (a change Windows has been rolling out since late 2026), Routgenie Explorer takes Win+E with
a keyboard hook while it runs in the background: it only reacts to E while a Windows key is held and
never records what you type. When File Explorer opens at Home or This PC anyway, the log gets one line
saying how long ago a key and a Windows key reached the hook, and whether Shift, Ctrl or Alt was held
with a Win+E; when the program in front ran as administrator (Windows passes none of its keys to
the hook then), also that program's file name. Where no hook runs, the line says instead what Routgenie Explorer
read to decide that Windows doesn't send Win+E straight to File Explorer. Each Win+E Routgenie Explorer takes gets
a line too: how long the hook took, and whether another program's keyboard hook kept the key or sent
it again. The same Windows change sends the taskbar's File Explorer icon straight to File Explorer,
which Routgenie Explorer does not work around: Settings › Integration says so under the setting, and the way to
have the icon open Routgenie Explorer is to unpin File Explorer from the taskbar and pin Routgenie Explorer instead.

## Folders you have no permission to open

A folder whose permissions refuse your account says so, with **Get access permanently…**, as File
Explorer's "Click Continue to permanently get access to this folder" does. After administrator
approval it adds your account to the folder's permissions with Full control, passed on to its
subfolders and files: the same change File Explorer makes. It stays after Routgenie Explorer is removed; take it
back in the folder's Properties › Security. Folders Windows keeps to itself (System Volume
Information, WindowsApps, what TrustedInstaller owns, and folders that are both hidden and system) get
no button.

**On Linux**, the setting makes Routgenie Explorer the app that opens folders (`inode/directory`) in your
`mimeapps.list` under `~/.config` (the desktop's own, such as `kde-mimeapps.list`, where it has
one), and lets Routgenie Explorer answer for the desktop's file manager on the session bus
(`org.freedesktop.FileManager1`), which browsers' "Show in folder" and the desktops' own tools call.
With no Routgenie Explorer running, the bus starts one for the call, through an activation file under
`~/.local/share/dbus-1/services`. Turning the setting off puts back what was there before. Nothing
outside your home folder changes.

GNOME's Home folder key (Super+E) opens whatever app opens folders, so it opens Routgenie Explorer with the
setting on. KDE Plasma's Meta+E is a shortcut of Dolphin itself and keeps opening it. To have it
open Routgenie Explorer: System Settings › Keyboard › Shortcuts, find Dolphin and remove Meta+E from it, then
Add New › Application, choose Routgenie Explorer, and give it Meta+E.

## Network access

Routgenie Explorer goes online only to check GitHub for a new version (about once an hour, can be turned off in
Settings › About and updates), to download one, and to reach the network shares, SFTP, WebDAV and
FTP locations you open yourself.

If GitHub is slow or blocked where you are, Settings › About and updates › Download route sends update
checks and downloads through a mirror (an `https://` address put in front of GitHub's) or an HTTP
proxy (`host:port`) you choose. Routgenie Explorer ships none of its own and uses one only if you type it in.
Whoever runs it sees your IP address and which Routgenie Explorer version you check for or download; nothing else
goes through it. When it fails, Routgenie Explorer asks GitHub directly and says so under the setting. Routgenie Explorer installs
only downloads signed with its own key, so a mirror or proxy can't slip in a changed or older version.

## Removing Routgenie Explorer

Settings › About and updates › **Remove Routgenie Explorer from this PC**. It turns off "Open folders in Routgenie Explorer" and
puts the previous folder handler back, removes the search service if you installed it (Windows asks
for administrator approval for that part), the shortcuts, saved SFTP, WebDAV and FTP passwords, the jump
list, `%LOCALAPPDATA%\Routgenie Explorer`, `%APPDATA%\Routgenie Explorer` (unless you tick "Keep my settings") and finally the exe
itself, then shows what it removed.

From a terminal or a script: `routgenie --uninstall`, with `--keep-settings`, `--quiet` (no dialogs, only
the administrator prompt) or `--dry-run` (only lists what it would remove). Installed with Scoop?
`routgenie --uninstall` leaves the exe to it; remove it with `scoop uninstall routgenie`.

Removing Routgenie Explorer by hand instead? Turn "Open folders in Routgenie Explorer" off (or run `routgenie --restore-explorer`)
**before** deleting the exe, so folders keep opening in File Explorer. Already deleted it and folders
don't open? Run `routgenie --restore-explorer` with any copy of Routgenie Explorer, a portable one too.
