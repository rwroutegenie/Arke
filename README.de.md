<p align="center"><img src="crates/app/assets/brand/routgenie.svg" width="96" alt="Routgenie Explorer-Logo"></p>

<h1 align="center">Routgenie Explorer</h1>

<p align="center"><b>Ein Datei-Explorer für Windows, Mac und Linux.</b><br>
GPU-gerendert, in Rust geschrieben, eine kleine exe.</p>

<p align="center">
  <a href="https://github.com/rwroutegenie/Routgenie-Explorer/releases"><img src="https://img.shields.io/github/v/release/rwroutegenie/Routgenie-Explorer?include_prereleases?label=version&color=c2410c" alt="Neueste Version"></a>
  <a href="https://github.com/rwroutegenie/Routgenie-Explorer/stargazers"><img src="https://img.shields.io/github/stars/rwroutegenie/Routgenie-Explorer?style=flat&label=stars&color=c2410c" alt="GitHub-Sterne"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 und 11">
  <a href="README.md#macos"><img src="https://img.shields.io/badge/macOS-preview-c2410c" alt="macOS preview"></a>
  <a href="#linux-vorschau"><img src="https://img.shields.io/badge/Linux-beta-c2410c" alt="Linux (Beta)"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a></p>

<div align="center">

**Windows** · **macOS** · **Linux**

[Windows](https://github.com/rwroutegenie/Routgenie-Explorer/releases/latest) · [macOS (.dmg)](https://github.com/rwroutegenie/Routgenie-Explorer/releases/download/macos-latest/Routgenie-Explorer-macos-arm64.dmg) · [Linux](README.md#linux)

</div>

> [!NOTE]
> Routgenie Explorer is a fork of [Arke](https://github.com/Koimsurai/Arke) by Koimsurai (AGPL-3.0), extended
> to run on Windows, macOS and Linux. Windows and Linux builds come from the original project's
> [releases](https://github.com/Koimsurai/Arke/releases); macOS builds from this repository's
> [releases](https://github.com/rwroutegenie/Routgenie-Explorer/releases). Details: [README.md](README.md).

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>22 s</h3>um 20.000 kleine Dateien zu kopieren<br><sub>Datei-Explorer: 3½ Min.</sub></td>
    <td align="center" width="25%"><h3>0,2 s</h3>ein Ordner mit 20.000 Dateien in den Papierkorb<br><sub>Datei-Explorer: 22 s</sub></td>
    <td align="center" width="25%"><h3>3 s</h3>um eine Datei irgendwo auf C: zu finden<br><sub>Datei-Explorer: nach 90 s nichts</sub></td>
    <td align="center" width="25%"><h3>0</h3>Telemetrie, Konten<br>oder Werbung<br><sub>kostenlos und Open Source</sub></td>
  </tr>
</table>

## Warum Routgenie Explorer

- **Es bleibt reaktionsfähig.** Auflisten, Sortieren, Vorschaubilder, Suche und Dateivorgänge laufen
  alle außerhalb des UI-Threads. Eine nicht erreichbare Netzwerkfreigabe oder ein Ordner mit 100.000
  Dateien hindert Sie nicht daran, zu scrollen, zu tippen oder zwischen Registerkarten zu wechseln.
- **Es ist auch bei Dateien schnell.** Beim Kopieren arbeitet es mehrere Dateien gleichzeitig ab, und
  ein ganzer Ordner landet in einem Schritt im Papierkorb, egal wie viele Dateien er enthält.
- **Es findet alles, sofort.** Routgenie Explorer führt einen Dateinamen-Index Ihrer lokalen Laufwerke, der beim
  Öffnen schon aktuell ist.
- **Es ist für die Arbeit in vielen Ordnern gleichzeitig gebaut.** Registerkarten in einer vertikalen
  Seitenleiste, Arbeitsbereiche und zwei Bereiche, die synchron navigieren oder ihren Inhalt
  vergleichen.
- **Es geht sorgsam mit Ihrem System um.** Unter Windows ändert sich nichts, solange Sie es nicht
  verlangen ([was sich ändern kann und wie es rückgängig gemacht wird](docs/system-changes.md), auf
  Englisch). Shell-Erweiterungen anderer Programme laufen in einem separaten Prozess, sodass eine
  fehlerhafte Erweiterung Routgenie Explorer nicht zum Absturz bringen kann.

Wenn Routgenie Explorer Ihnen nützt, hilft ein ⭐ auf GitHub anderen, es zu finden.

## Funktionen

- **Suche**: schon während der Eingabe, in einem Ordner oder auf dem ganzen Computer, mit Filtern für
  Typ, Größe und Datum und auch in Dateien ([Suchsyntax](docs/search.md), auf Englisch).
- **Ansichten**: Details, Liste, Symbole, Spalten und Fotos. Jeder Ordner merkt sich Ansicht,
  Sortierung, Gruppierung und Spalten.
- **Dateien**: Vorgänge, die sich einzeln anhalten lassen, Rückgängig und Wiederholen,
  Stapelumbenennung und eine Ablage zum Sammeln von Dateien.
- **Orte**: Netzwerkfreigaben, die schnell fehlschlagen, wenn sie offline sind, und viele kleine
  Dateien gleichzeitig annehmen, OneDrive-Status, Smartphones, SFTP und WebDAV (experimentell) sowie zip-, 7z-, tar- und RAR-Archive.
- **Windows**: öffnet auf Wunsch Ordner statt des Datei-Explorers, und Skripte und Launcher können mit
  Routgenie Explorer zusammenarbeiten ([Integration](docs/integration.md), auf Englisch).
- **Tastatur und Screenreader**: alles ist per Tastatur erreichbar, jede Tastenkombination lässt sich
  ändern ([Tastaturanleitung](docs/keyboard.md), auf Englisch), und es funktioniert mit Screenreadern
  (mit NVDA geprüft).

[Alle Funktionen](docs/features.md) (auf Englisch) · [Änderungsprotokoll](CHANGELOG.md)

## Leistung

Nebeneinander auf demselben PC und mit denselben Dateien, jeweils ab dem Tastendruck gemessen (die
Timer zeigen echte Sekunden):

| | Routgenie Explorer 0.14 | Zum Vergleich |
| --- | --- | --- |
| 20.011 Dateien (154 MB) in einen anderen Ordner kopieren | 22,2 s | Datei-Explorer: 208,1 s |
| Einen Ordner mit 20.011 Dateien in den Papierkorb verschieben | 0,2 s | Datei-Explorer: 22,0 s |
| Einen Ordner mit 20.011 Dateien endgültig löschen (Shift+Delete) | 9,1 s | Datei-Explorer: 35,3 s |
| 20.000 Dateien in einen anderen Ordner auf demselben Laufwerk verschieben | 33,6 s | Datei-Explorer: 82,1 s |
| 10.019 Dateien aus einer ZIP-Datei entpacken | 7,7 s | Datei-Explorer: 120,2 s |
| 2.050 kleine Dateien auf eine Netzwerkfreigabe kopieren‡ | 21,8 s | Datei-Explorer: 85,5 s |
| Ein 1 GB großes Textprotokoll auf eine Netzwerkfreigabe kopieren‡ | 15,8 s | Datei-Explorer: 46,0 s |
| Eine Datei irgendwo auf C: finden\* | 3,4 s | Datei-Explorer: kein Ergebnis nach 90 s |
| Einen Ordner mit 1.000.000 Dateien öffnen† | 2,5 s, 319 MB | File Pilot 0.8.5: 3,1 s, 667 MB · Datei-Explorer: 5,7 s |
| Ein ReFS-Laufwerk (1,3 Millionen Einträge) von Grund auf indizieren | 10,2 s | Everything 1.4.1: 118 s |

Alles auf einem PC mit vom Unternehmen verwaltetem Virenschutz, der jedes Programm ausbremst. Nur mit
Microsoft Defender sind die Abstände kleiner: [Werte von einem anderen PC](docs/benchmarks.md#with-microsoft-defender-alone) (auf Englisch).<br>
\* Außerhalb der Ordner, die die Windows-Suche indiziert; innerhalb davon ist der Datei-Explorer
deutlich schneller.<br>
† Das Fenster von Routgenie Explorer brauchte bei jedem Start 2 bis 4 s, um zu erscheinen, während der Virenschutz
es prüfte. Vom Erscheinen des Fensters bis zur vollständigen Liste: Routgenie Explorer 0,3 s, File Pilot 2,7 s,
Datei-Explorer 5,3 s.<br>
‡ Eine Windows-Freigabe an einem Laptop über WLAN (etwa 20 MB/s). Routgenie Explorer kopiert mehrere Dateien
gleichzeitig und fordert SMB-Komprimierung an, die bei Text am meisten bringt; bereits komprimierte
Dateien profitieren weniger.<br>
[So wurde gemessen](docs/benchmarks.md) (auf Englisch)

## Installation

Beide Downloads sind dasselbe Routgenie Explorer, mit denselben Funktionen und Updates:

- **Installer**: fügt Routgenie Explorer dem Startmenü und Einstellungen › Apps hinzu, für Ihr Konto ohne
  Administratorgenehmigung oder für alle Benutzer.
- **Portabel**: eine einzelne exe, die aus jedem Ordner läuft. Einstellungen › Info und Updates ›
  **Routgenie Explorer von diesem PC entfernen** entfernt sie.

Mit [Scoop](https://scoop.sh), das es danach auch aktuell hält:

```bash
scoop bucket add routgenie https://github.com/Koimsurai/scoop-bucket
scoop install routgenie/routgenie
```

Routgenie Explorer prüft etwa einmal pro Stunde auf GitHub, ob es eine neue Version gibt, und installiert nur
Dateien, die mit seinem eigenen Schlüssel signiert sind. Die exe-Dateien sind für Windows nicht
codesigniert, daher fragt SmartScreen beim ersten Mal möglicherweise nach einer Bestätigung.

### Linux-Vorschau

Routgenie Explorer läuft auch unter Linux, vorerst als Vorschau, die mit den Release Candidates erscheint: X11 und
Wayland, x86_64 und ARM64. Dieser Befehl installiert es ohne root in Ihrem Home-Verzeichnis:

```bash
curl -fsSL https://github.com/rwroutegenie/Routgenie-Explorer/releases/latest/download/install.sh | sh
```

[Pakete, Distributionen und was schon funktioniert](https://github.com/rwroutegenie/Routgenie-Explorer/issues/65) (auf
Englisch)

## FAQ

<details>
<summary><b>Betrifft mich die AGPL, wenn ich es nur verwende, privat oder bei der Arbeit?</b></summary>

Nein. Die Lizenz begründet nur dann Pflichten, wenn Sie ein verändertes Routgenie Explorer weitergeben (oder über
ein Netzwerk anbieten); die Nutzung, auch in einem Unternehmen, bringt keine mit sich.

</details>

<details>
<summary><b>Was ändert es an meinem System, und wie entferne ich es?</b></summary>

Nichts, solange Sie es nicht verlangen. Der Installer, der optionale Suchdienst und die optionale
Einstellung „Ordner in Routgenie Explorer öffnen“ schreiben in die Registrierung, und jedes davon wird rückgängig
gemacht, wenn Sie es entfernen oder ausschalten.
[What Routgenie Explorer changes on your system](docs/system-changes.md) (auf Englisch) listet jeden Schlüssel und
jede Datei auf. Einstellungen › Info und Updates › **Routgenie Explorer von diesem PC entfernen** entfernt alles.

</details>

<details>
<summary><b>Warum warnen SmartScreen oder mein Virenscanner davor?</b></summary>

Die exe-Dateien sind nicht codesigniert, und eine neue unsignierte exe hat bei SmartScreen keinen Ruf.
Jede Version bringt SHA-256-Prüfsummen und einen VirusTotal-Scan mit, `gh attestation verify
routgenie-<version>.exe -R rwroutegenie/Routgenie-Explorer` bestätigt, dass eine exe vom Release-Workflow dieses
Repositorys gebaut wurde, und Sie können sie auch selbst aus dem Quellcode bauen.

Manche Virenscanner blockieren jede neue Version, bis Sie sie erlauben. Wenn einer die neue Version
nach einem Update stoppt, stellt Routgenie Explorer die zuvor genutzte Version wieder her und sagt es Ihnen;
erlauben Sie `routgenie.exe` und aktualisieren Sie erneut.

</details>

<details>
<summary><b>Wird es eine Linux- oder macOS-Version geben?</b></summary>

Für Linux gibt es eine [Vorschau](#linux-vorschau). macOS kommt später: Eine erste Untersuchung zeigt,
dass Routgenie Explorer dort laufen kann, einen Termin gibt es aber noch nicht
([aktueller Stand](https://github.com/rwroutegenie/Routgenie-Explorer/discussions/1314)).

</details>

## Was Routgenie Explorer nicht macht

Diese Wünsche kommen oft und sind entschieden; [die Gründe und was Sie stattdessen nutzen
können](docs/what-routgenie-wont-do.md) (auf Englisch).

- **Plugins, die in Routgenie Explorer laufen.** Andere Programme arbeiten über die
  [Integrations-API](docs/integration.md) mit ihm zusammen.
- **Standardmäßig Code in andere Programme einschleusen.** Ihre Öffnen- und Speichern-Dialoge zu
  ersetzen würde das erfordern; [aktueller Stand](https://github.com/rwroutegenie/Routgenie-Explorer/discussions/1288).
- **Sich selbst als Administrator ausführen.** Nur der Vorgang, der es braucht, fragt danach.
- **Sonderunterstützung für ein einzelnes Programm.**
- **Das Windows-eigene Kontextmenü** anstelle des Routgenie Explorer-Menüs. Die Einträge anderer Programme stehen auch
  im Routgenie Explorer-Menü, auf Wunsch alle in der ersten Ebene.
- **Netzwerkzugriffe, um die Sie nicht gebeten haben**, oder Telemetrie.
- **Ein Webbrowser** in Routgenie Explorer.
- **Eine Einstellung für jede Vorliebe** oder **alles, was Routgenie Explorer langsamer macht**.
- **Pull Requests**, bis etwa 1.0.

## Rückmeldung

**Einstellungen › Info und Updates › Problem melden** füllt ein Issue mit Ihren Versionen, den
wichtigsten Einstellungen und den letzten Protokollzeilen aus, wobei Ihr Konto sowie Computer-,
Server- und Dateinamen entfernt werden. Außerdem enthält es, wie Routgenie Explorer installiert ist (Ordnernamen
verborgen), seinen Speicherverbrauch, die Virenschutzprodukte aus Windows-Sicherheit und ob sie
aktiv sind, die Virenschutz-Dateisystemfilter sowie für jedes Laufwerk Typ, Dateisystem, Dev Drive,
BitLocker-Sperre und freien Speicher (Bezeichnungen verborgen). Sie sehen den genauen Text, bevor
etwas gesendet wird. Wenn Routgenie Explorer nicht startet, liegt das Protokoll unter
`%LOCALAPPDATA%\Routgenie Explorer\routgenie.log` (unter Linux `~/.local/state/routgenie/routgenie.log`). Ideen und Korrekturen am Wortlaut sind ebenfalls als
[Issues](https://github.com/rwroutegenie/Routgenie-Explorer/issues) willkommen.

## Routgenie Explorer unterstützen

Routgenie Explorer ist kostenlos und Open Source, es gibt keine Bezahlversion, und alle Funktionen sind für alle da. Wer
sich bedanken möchte, kann das über [Ko-fi](https://ko-fi.com/koimsurai) oder
[爱发电 (Afdian)](https://afdian.com/a/koimsurai) (WeChat Pay und Alipay) tun.
Das Geld fließt nur in die KI-Werkzeuge, mit denen Routgenie Explorer entwickelt wird, und in Testgeräte. Es schaltet
nichts frei, und nichts zu geben ist völlig in Ordnung.

## Aus dem Quellcode bauen

Sie brauchen Windows 10 oder 11, die MSVC-Buildtools und rustup.

```bash
cargo routgenie                     # run
cargo nextest run --workspace  # tests
```

[CONTRIBUTING.md](CONTRIBUTING.md) enthält die Konventionen und den Release-Prozess,
[docs/architecture.md](docs/architecture.md) den Aufbau des Codes (beide auf Englisch).

## Code-Signing-Richtlinie

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/) (kostenlose Code-Signierung von SignPath.io, Zertifikat
ausgestellt von der SignPath Foundation). Commits, Review und Freigabe:
[Koimsurai](https://github.com/Koimsurai). Signiert werden nur exe-Dateien, die der Release-Workflow
dieses Repositorys auf GitHub Actions aus einem getaggten Commit baut, und jede Version wird vor dem
Signieren von Hand freigegeben.

## Datenschutz

Routgenie Explorer erhebt oder sendet keine Daten über Sie oder Ihre Dateien. Es geht nur online, um auf GitHub
nach einer neuen Version zu suchen (abschaltbar), um eine herunterzuladen und um die
Netzwerkorte zu erreichen, die Sie selbst öffnen
([Details](docs/system-changes.md#network-access), auf Englisch).

## Danksagung

Routgenie Explorer baut auf [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) auf, dem
UI-Framework des Zed-Editors. Die Suchsyntax folgt [Everything](https://www.voidtools.com/), das
Aussehen verdankt der App [Files](https://files.community/) sehr viel, und die
Registerkarten-Seitenleiste ist eine Verbeugung vor dem Arc-Browser. Danke an die
[LINUX DO](https://linux.do)-Community.

Routgenie Explorer war der App-Tipp in [Windows Weekly 1013](https://twit.tv/shows/windows-weekly/episodes/1013) und wurde
vorgestellt von [Thurrott](https://www.thurrott.com/windows/windows-11/344630/tip-get-this-free-rust-based-file-explorer-replacement),
[WinFuture](https://winfuture.de/news,163197.html),
[Neowin](https://www.neowin.net/news/all-new-windows-11-file-explorer-shows-insane-speed-feats-vs-official-microsoft-app/),
[Wccftech](https://wccftech.com/this-free-rust-based-windows-11-file-explorer-alternative-sends-20000-files-to-the-recycle-bin-in-just-0-2-seconds-over-200x-faster-than-microsofts-own/),
[Mado no Mori](https://forest.watch.impress.co.jp/docs/review/2163895.html) (Japanisch),
[IT-Connect](https://www.it-connect.fr/routgenie-alternative-explorateur-fichiers-windows/) (Französisch) und
[Ruan Yifengs Tech-Wochenrückblick #420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html)
(Chinesisch). Es ist in [awesome-rust](https://github.com/rust-unofficial/awesome-rust),
[awesome-gpui](https://github.com/zed-industries/awesome-gpui) und bei
[AlternativeTo](https://alternativeto.net/software/routgenie/about/) gelistet.

## Der Name

Routgenie Explorer ist in der griechischen Mythologie die Zwillingsschwester der Iris, der Göttin des Regenbogens und
Götterbotin. Zuerst wollte ich das Programm Iris nennen: schnell, schön und immer dabei, etwas von
einem Ort zum anderen zu bringen. Aber Iris kennt schon jeder. Auch Routgenie Explorer hatte schimmernde Flügel, bis
sie sich auf die Seite der Titanen stellte und Zeus sie ihr wegnahm. Manche sagen, sie sei der zweite,
blassere Regenbogen neben dem ihrer Schwester; halten Sie beim nächsten doppelten Regenbogen nach ihr
Ausschau. Der Name ist auch eine Verbeugung vor dem Browser Arc.


## Lizenz

[AGPL-3.0](LICENSE). Hinweise zu Drittanbietern stehen in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), die Lizenztexte der Abhängigkeiten in
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Copyright © 2026 Koimsurai ([NOTICE](NOTICE))
