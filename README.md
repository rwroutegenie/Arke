<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Routgenie Explorer logo"></p>

<h1 align="center">Routgenie Explorer</h1>

<p align="center"><b>An Explorer built for Windows, Mac, and Linux.</b><br>
Fast, never freezes, GPU-rendered and written in Rust.</p>

<p align="center">
  <a href="https://github.com/rwroutegenie/Routgenie-Explorer/releases"><img src="https://img.shields.io/github/v/release/rwroutegenie/Routgenie-Explorer?include_prereleases&label=version&color=c2410c" alt="Latest release"></a>
  <a href="https://github.com/rwroutegenie/Routgenie-Explorer/stargazers"><img src="https://img.shields.io/github/stars/rwroutegenie/Routgenie-Explorer?style=flat&label=stars&color=c2410c" alt="GitHub stars"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 and 11">
  <a href="#macos"><img src="https://img.shields.io/badge/macOS-preview-c2410c" alt="macOS preview"></a>
  <a href="#linux"><img src="https://img.shields.io/badge/Linux-beta-c2410c" alt="Linux beta"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center"><b>English</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Routgenie Explorer showing a folder with the preview pane and its context menu">
</picture>

> [!NOTE]
> **Routgenie Explorer is a fork of [Arke](https://github.com/Koimsurai/Arke) by Koimsurai** (AGPL-3.0),
> renamed and extended to run on Windows, macOS and Linux. The file explorer is the original author's
> work; the macOS code is new and **experimental**, written with Claude. This fork is not affiliated
> with or endorsed by the original project.

<div align="center">

### Download

| Platform | Where |
| --- | --- |
| **Windows** (x64, ARM64) | [releases of the original project](https://github.com/Koimsurai/Arke/releases/latest): installer or portable exe |
| **macOS** (Apple silicon) | [**Routgenie-Explorer-macos-arm64.dmg**](https://github.com/rwroutegenie/Routgenie-Explorer/releases/download/macos-latest/Routgenie-Explorer-macos-arm64.dmg) · [.zip](https://github.com/rwroutegenie/Routgenie-Explorer/releases/download/macos-latest/Routgenie-Explorer-macos-arm64.zip) · updated with every change · [How to open it](#macos) |
| **Linux** (x86_64, ARM64) | [Linux install script](#linux) |

Most Windows PCs are x64.

[Windows releases](https://github.com/Koimsurai/Arke/releases) · [macOS releases](https://github.com/rwroutegenie/Routgenie-Explorer/releases) · [Scoop](#install) · [Linux](#linux) · [macOS](#macos)

</div>

> [!IMPORTANT]
> Download Windows and Linux builds only from the original project's
> [GitHub Releases](https://github.com/Koimsurai/Arke/releases) or its
> [Scoop bucket](https://github.com/Koimsurai/scoop-bucket), and macOS builds only from this repository's
> [releases page](https://github.com/rwroutegenie/Routgenie-Explorer/releases) (built by the
> [macos-package workflow](.github/workflows/macos-package.yml), with SHA-256 checksums). Other download
> sites aren't run by the authors; `arke-explorer.com` and `github.com/arke-file-explorer`
> [serve malware](https://github.com/Koimsurai/Arke/issues/1034).

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>22 s</h3>to copy 20,000 small files<br><sub>File Explorer: 3½ min</sub></td>
    <td align="center" width="25%"><h3>0.2 s</h3>a folder of 20,000 files to the Recycle Bin<br><sub>File Explorer: 22 s</sub></td>
    <td align="center" width="25%"><h3>3 s</h3>to find a file anywhere on C:<br><sub>File Explorer: nothing after 90 s</sub></td>
    <td align="center" width="25%"><h3>0</h3>telemetry, accounts<br>or ads<br><sub>free and open source</sub></td>
  </tr>
</table>

## Why Routgenie Explorer

- **It stays responsive.** Listing, sorting, thumbnails, search and file operations all run off the UI
  thread. An offline network share or a folder with 100,000 files doesn't stop you from scrolling,
  typing or switching tabs.
- **It's quick with files too.** Copies run several files at once, and a whole folder goes to the
  Recycle Bin in one step, however many files it holds.
- **It finds anything, instantly.** Routgenie Explorer keeps a file name index of your local drives, current the
  moment you open it.
- **It's built for many folders at once.** Tabs in a vertical sidebar, workspaces, and two panes that
  browse in sync or compare their contents.
- **It's safe with your system.** Nothing in Windows changes unless you ask for it ([what can change,
  and how it is undone](docs/system-changes.md)). Shell extensions from other programs run in a
  separate process, so a buggy one can't take Routgenie Explorer down.

If Routgenie Explorer is useful to you, a ⭐ on GitHub helps other people find it.

## Features

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="Dragging the Delete button from the toolbar into the layout editor's bin"></picture><br><b>Layout editor</b><br>Drag the toolbar's buttons and the sidebar's sections right on the window, and hide what you don't use.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="Scrolling through the Photos view, the months and years beside it"></picture><br><b>Photos view</b><br>Pictures at their own shapes, none cropped, with the months and years beside them.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="A tab split into two panes, details on the left and icons on the right"></picture><br><b>Split view</b><br>Two panes in a tab that browse in sync or compare their contents.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="Quick Look showing a Markdown file"></picture><br><b>Quick Look</b><br>Space previews images, camera raw files, PDF, Office, Markdown, code, archives, videos and audio.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Routgenie Explorer's context menu"></picture><br><b>A fast context menu</b><br>Routgenie Explorer's own, with the full Windows menu one click away.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="Theme and accent color settings, light and dark"></picture><br><b>Your colors</b><br>Light, dark and dark gray themes, accent colors, and a background tint or image.</td>
  </tr>
</table>

- **Search**: as you type, in a folder or the whole computer, with filters for type, size and date, and
  inside files ([search syntax](docs/search.md)).
- **Views**: Details, List, icons, columns and Photos. Each folder remembers its view, sorting, grouping
  and columns.
- **Files**: jobs you can pause one by one, undo and redo, batch rename, and a shelf for collecting
  files.
- **Places**: network shares that fail fast when offline and take many small files at once, OneDrive
  status, phones, SFTP, WebDAV and FTP (experimental), and zip, 7z, tar and RAR archives.
- **Windows**: optionally opens folders instead of File Explorer, and scripts and launchers can talk to
  it ([integration](docs/integration.md)).
- **Keyboard and screen readers**: everything can be reached from the keyboard, every shortcut can be
  changed ([keyboard guide](docs/keyboard.md)), and it works with screen readers (checked with NVDA).

[All features](docs/features.md) · [Questions and known limitations](docs/faq.md) · [All documentation](docs/README.md) · [Changelog](CHANGELOG.md)

## Performance

<p align="center"><img src=".github/assets/responsive.gif" alt="Routgenie Explorer on a folder of 100,000 files: scrolling, reversing the sort and opening search while it lists them, then reporting an offline server while browsing goes on (real time)"></p>

Side by side on the same PC and the same files, each timed from the key press (the timers show real
seconds):

<p align="center"><img src=".github/assets/copy-compare.gif" alt="Copying a folder of 20,011 files (154 MB) into another folder: Routgenie Explorer in 22.2 s, File Explorer in 208.1 s (8× speed; the timers show real seconds)"><br><sub>Copying 20,011 files (154 MB) into another folder · 8× speed</sub></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="Sending a folder of 20,011 files to the Recycle Bin: Routgenie Explorer in 0.2 s, File Explorer in 22.0 s (2× speed; the timers show real seconds)"><br><sub>Sending that folder to the Recycle Bin · 2× speed</sub></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="Searching all of C: for mintty.exe, outside the folders Windows Search indexes: Routgenie Explorer finds it in 3.4 s, File Explorer has no result after 90 s (6× speed; the timers show real seconds)"><br><sub>Finding one file anywhere on C: · 6× speed</sub></p>

| | Routgenie Explorer 0.14 | For comparison |
| --- | --- | --- |
| Copy 20,011 files (154 MB) into another folder | 22.2 s | File Explorer: 208.1 s |
| Send a folder of 20,011 files to the Recycle Bin | 0.2 s | File Explorer: 22.0 s |
| Delete a folder of 20,011 files permanently (Shift+Delete) | 9.1 s | File Explorer: 35.3 s |
| Move 20,000 files into another folder on the same drive | 33.6 s | File Explorer: 82.1 s |
| Extract 10,019 files from a ZIP | 7.7 s | File Explorer: 120.2 s |
| Copy 2,050 small files to a network share‡ | 21.8 s | File Explorer: 85.5 s |
| Copy a 1 GB text log to a network share‡ | 15.8 s | File Explorer: 46.0 s |
| Find one file anywhere on C:\* | 3.4 s | File Explorer: no result after 90 s |
| Open a folder with 1,000,000 files† | 2.5 s, 319 MB | File Pilot 0.8.5: 3.1 s, 667 MB · File Explorer: 5.7 s |
| Index a ReFS drive (1.3 million items) from scratch | 10.2 s | Everything 1.4.1: 118 s |

All on one PC with company-managed antivirus, which slows every program down. With Microsoft Defender
alone the gaps are smaller: [numbers from another PC](docs/benchmarks.md#with-microsoft-defender-alone).<br>
\* Outside the folders Windows Search indexes; inside them, File Explorer is much faster.<br>
† Routgenie Explorer's window took 2 to 4 s to appear at each start while the antivirus checked it. From the
window appearing to the full list: Routgenie Explorer 0.3 s, File Pilot 2.7 s, File Explorer 5.3 s.<br>
‡ A Windows share on a laptop over Wi-Fi (about 20 MB/s). Routgenie Explorer copies several files at once and asks
for SMB compression, which helps text most; already compressed files gain less.<br>
[How this was measured](docs/benchmarks.md)

## Install

Both downloads are the same Routgenie Explorer, with the same features and updates:

- **Installer**: adds Routgenie Explorer to the Start menu and to Settings › Apps, for your account without
  administrator approval, or for all users.
- **Portable**: a single exe that runs from any folder. Settings › About and updates › **Remove Routgenie Explorer
  from this PC** removes it.

With [Scoop](https://scoop.sh), which then keeps it up to date:

```bash
scoop bucket add arke https://github.com/Koimsurai/scoop-bucket
scoop install arke/arke
```

Routgenie Explorer checks GitHub for a new version about once an hour and installs only files signed with its own
key. The exes aren't code-signed for Windows, so SmartScreen may ask for confirmation the first time.

### Linux

Routgenie Explorer runs on Linux too, as a preview that comes with the release candidates for now: X11 and Wayland,
x86_64 and ARM64. This installs it in your home folder, without root:

```bash
curl -fsSL https://github.com/Koimsurai/Arke/releases/latest/download/install.sh | sh
```

[Packages, distributions and what works so far](https://github.com/Koimsurai/Arke/issues/65)

### macOS

Routgenie Explorer runs on macOS too, for **Apple silicon Macs (M1 or later)** on macOS 12 or later.
It is an early preview: it opens and browses folders on the one Mac it has been tried on, but most of it hasn't been tried on a real Mac yet, so
expect rough edges and please [open an issue](https://github.com/rwroutegenie/Routgenie-Explorer/issues) for what breaks.

**Install**

1. Download [`Routgenie-Explorer-macos-arm64.dmg`](https://github.com/rwroutegenie/Routgenie-Explorer/releases/download/macos-latest/Routgenie-Explorer-macos-arm64.dmg), always the newest build
   (check it against the `.sha256` file on the release page).
2. Open it and drag **Routgenie Explorer** onto **Applications**.
3. The app isn't notarized by Apple, so macOS blocks a downloaded copy. Run this once, then open Routgenie Explorer
   normally (or open System Settings › Privacy & Security and choose **Open Anyway**; on macOS 15 and
   later right-click › Open no longer works):

   ```bash
   xattr -dr com.apple.quarantine "/Applications/Routgenie Explorer.app"
   ```

Routgenie Explorer asks to control Finder the first time you move something to the Trash or use Get Info; allow it.
Give it **Full Disk Access** in System Settings › Privacy & Security for search to see everything.

**What is ported**

- Places (home folders, startup disk, `/Volumes`), opening files, Reveal in Finder
- Trash (through Finder, so Put Back works), rename, new folder and file, copy and move with undo
- File clipboard shared with Finder (copy and paste between the two; cut works within Routgenie Explorer)
- Finder icons, Quick Look thumbnails and PDF pages
- Change tracking for the search index from the system's FSEvents (no service to install)
- "More options": Open With, Get Info, Open in Terminal
- Menu bar icon, a global search hotkey , local time zone

**Not yet**

- Opening a second window from a second launch (single-instance handoff), and "Open folders in Routgenie Explorer"
  for Finder
- Video playback, drag-out to other apps, the Share sheet, Finder's Services menu
- Some wording is still Windows' in languages other than English
- Menu labels added for macOS are English only; Settings still mentions a search service to install
- Intel Macs, an Apple Developer ID signature and notarization, and in-app updates

**Build it yourself**

```bash
rustup target add aarch64-apple-darwin
ARKE_UNPORTED=1 cargo build --release -p arke-app --bin arke
sh packaging/macos/bundle.sh 0.14.0 arm64 target/release/arke dist
```

`packaging/macos/bundle.sh` makes `Routgenie Explorer.app`, a `.zip` and the `.dmg`; see its header for signing with
your own Developer ID. The port's code is in `crates/app/src/platform/macos/` and
`crates/platform/src/macos/`.

## FAQ

<details>
<summary><b>Does AGPL affect me if I just use it, at home or at work?</b></summary>

No. The license only adds obligations when you distribute a modified Routgenie Explorer (or offer it over a
network); using it, including inside a company, carries none.

</details>

<details>
<summary><b>What does it change on my system, and how do I remove it?</b></summary>

Nothing unless you ask. The installer, the optional search service and the optional "Open folders in
Routgenie Explorer" setting write to the registry, and each is undone when you remove it or turn it off.
[What Routgenie Explorer changes on your system](docs/system-changes.md) lists every key and file. Settings › About
and updates › **Remove Routgenie Explorer from this PC** removes it all.

</details>

<details>
<summary><b>Why does SmartScreen or my antivirus warn about it?</b></summary>

The exes aren't code-signed, and a new unsigned exe has no reputation with SmartScreen. Each release
comes with SHA-256 checksums and a VirusTotal scan, `gh attestation verify arke-<version>.exe -R
Koimsurai/Arke` confirms that an exe was built by this repository's release workflow, and you can
build it from source yourself.

Some antivirus software blocks each new version until you allow it. If it stops the new version after
an update, Routgenie Explorer puts the version you had back and says so; allow `arke.exe` and update again.

</details>

<details>
<summary><b>Does it run on Mac and Linux, or only Windows?</b></summary>

All three. Windows is the most complete, Linux is in [beta](#linux) and macOS is an experimental
[preview](#macos). The original project's own plans are in its
[discussion](https://github.com/Koimsurai/Arke/discussions/1314).

</details>

## What Routgenie Explorer won't do

These come up often and are settled; [the reasons and what to use instead](docs/what-arke-wont-do.md).

- **Plugins that run inside Routgenie Explorer.** Other programs work with it through the
  [integration API](docs/integration.md).
- **Put code into other programs by default.** Replacing their Open and Save dialogs would need it;
  [where that stands](https://github.com/Koimsurai/Arke/discussions/1288).
- **Run as administrator on its own.** Only the operation that needs it asks.
- **Special support for a single program.**
- **Windows' own context menu** in place of Routgenie Explorer's. Other programs' items are in Routgenie Explorer's menu too, all in
  the first level if you like.
- **Network access you didn't ask for**, or telemetry.
- **A web browser** inside Routgenie Explorer.
- **A setting for every preference**, or **anything that makes Routgenie Explorer slower**.
- **Pull requests**, until around 1.0.

## Feedback

**Settings › About and updates › Report a problem** fills in an issue with your versions, the main
settings and the latest log lines, with your account, computer, server and file names taken out. On
Windows it also says how Routgenie Explorer is installed (folder names hidden) and its memory use, the antivirus
products Windows Security lists and whether they are on, the antivirus file system filters, and each
drive's type, file system, Dev Drive, BitLocker lock and free space (labels hidden). You see the exact
text before anything is sent. If Routgenie Explorer won't start, the log is `%LOCALAPPDATA%\Arke\arke.log` (on
Linux, `~/.local/state/arke/arke.log`). Ideas and wording corrections are welcome as
[issues](https://github.com/Koimsurai/Arke/issues) too.

## Supporting Routgenie Explorer

Routgenie Explorer is free and open source, with no paid version, and every feature is for everyone. If you'd like to
say thanks, you can on [Ko-fi](https://ko-fi.com/koimsurai) or, with WeChat Pay or Alipay, on
[爱发电 (Afdian)](https://afdian.com/a/koimsurai).
The money goes only to the AI tools Routgenie Explorer is built with and to machines to test it on. It unlocks nothing,
and not supporting is completely fine.

## Building from source

You need rustup, plus the MSVC build tools on Windows (10 or 11), Xcode's command line tools on a Mac (see [macOS](#macos) for the build), or a C toolchain and the
[Linux build packages](packaging/linux/README.md) on Linux.

```bash
cargo arke                     # run
cargo nextest run --workspace  # tests
```

[CONTRIBUTING.md](CONTRIBUTING.md) has the conventions and the release process,
[docs/architecture.md](docs/architecture.md) how the code is laid out.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/). Committers, reviewers and approvers:
[Koimsurai](https://github.com/Koimsurai). Only exes built by this repository's release workflow on
GitHub Actions from a tagged commit are signed, and each release is approved by hand before it is
signed.

## Privacy

Routgenie Explorer doesn't collect or send any data about you or your files. It goes online only to check GitHub for
a new version (can be turned off), to download one, and to reach the network locations you open
yourself ([details](docs/system-changes.md#network-access)).

## Acknowledgements

Routgenie Explorer is built on [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the UI framework
of the Zed editor. The search syntax follows [Everything](https://www.voidtools.com/), the look owes a
lot to the [Files](https://files.community/) app, and the tab sidebar is a nod to the Arc browser.
Thanks to the [LINUX DO](https://linux.do) community.

The original Arke was the app pick of [Windows Weekly 1013](https://twit.tv/shows/windows-weekly/episodes/1013) and has
been covered by [Thurrott](https://www.thurrott.com/windows/windows-11/344630/tip-get-this-free-rust-based-file-explorer-replacement),
[Neowin](https://www.neowin.net/news/all-new-windows-11-file-explorer-shows-insane-speed-feats-vs-official-microsoft-app/),
[Wccftech](https://wccftech.com/this-free-rust-based-windows-11-file-explorer-alternative-sends-20000-files-to-the-recycle-bin-in-just-0-2-seconds-over-200x-faster-than-microsofts-own/),
[Mado no Mori](https://forest.watch.impress.co.jp/docs/review/2163895.html) (Japanese),
[WinFuture](https://winfuture.de/news,163197.html) (German),
[IT-Connect](https://www.it-connect.fr/arke-alternative-explorateur-fichiers-windows/) (French) and
[Ruan Yifeng's tech weekly #420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html) (Chinese).
It is listed in [awesome-rust](https://github.com/rust-unofficial/awesome-rust),
[awesome-gpui](https://github.com/zed-industries/awesome-gpui) and on
[AlternativeTo](https://alternativeto.net/software/arke/about/).

## The name

Routgenie Explorer (AR-kee) is the twin sister of Iris, the Greek goddess of the rainbow and messenger of the gods.
I first wanted to call it Iris: fast, beautiful, and always carrying things from one place to another.
But everyone already knows Iris. Routgenie Explorer had shimmering wings too, until she sided with the Titans and
Zeus took them away. Some say she is the second, fainter rainbow beside her sister's, so look for her
next time you see a double one. The name is also a nod to the Arc browser.

## Star history

<a href="https://www.star-history.com/#Koimsurai/Arke&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Koimsurai/Arke&type=Date&theme=dark">
    <img src="https://api.star-history.com/svg?repos=Koimsurai/Arke&type=Date" alt="Routgenie Explorer's GitHub stars over time">
  </picture>
</a>

## License

[AGPL-3.0](LICENSE). Third-party notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), the
dependencies' license texts in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Copyright © 2026 Koimsurai ([NOTICE](NOTICE))
