<p align="center"><img src="crates/app/assets/brand/routgenie.svg" width="96" alt="Логотип Routgenie Explorer"></p>

<h1 align="center">Routgenie Explorer</h1>

<p align="center"><b>Проводник для Windows, Mac и Linux.</b><br>
Отрисовка на GPU, написан на Rust, один небольшой exe.</p>

<p align="center">
  <a href="https://github.com/rwroutegenie/Routgenie-Explorer/releases"><img src="https://img.shields.io/github/v/release/rwroutegenie/Routgenie-Explorer?include_prereleases?label=version&color=c2410c" alt="Последний выпуск"></a>
  <a href="https://github.com/rwroutegenie/Routgenie-Explorer/stargazers"><img src="https://img.shields.io/github/stars/rwroutegenie/Routgenie-Explorer?style=flat&label=stars&color=c2410c" alt="Звезды на GitHub"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 и 11">
  <a href="README.md#macos"><img src="https://img.shields.io/badge/macOS-preview-c2410c" alt="macOS preview"></a>
  <a href="#предварительная-версия-для-linux"><img src="https://img.shields.io/badge/Linux-beta-c2410c" alt="Linux (бета)"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <b>Русский</b> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a></p>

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
    <td align="center" width="25%"><h3>22 с</h3>чтобы скопировать 20 000 мелких файлов<br><sub>Проводник: 3½ мин</sub></td>
    <td align="center" width="25%"><h3>0,2 с</h3>папка с 20 000 файлов в Корзину<br><sub>Проводник: 22 с</sub></td>
    <td align="center" width="25%"><h3>3 с</h3>чтобы найти файл где угодно на C:<br><sub>Проводник: ничего через 90 с</sub></td>
    <td align="center" width="25%"><h3>0</h3>телеметрии, учетных записей<br>и рекламы<br><sub>бесплатно, с открытым кодом</sub></td>
  </tr>
</table>

## Почему Routgenie Explorer

- **Он остается отзывчивым.** Построение списка, сортировка, эскизы, поиск и файловые операции
  выполняются вне потока интерфейса. Недоступная сетевая папка или папка со 100 000 файлов не
  мешает прокручивать, печатать и переключать вкладки.
- **С файлами он тоже быстр.** Копирование идет сразу по нескольким файлам, а целая папка уходит в
  Корзину за один шаг, сколько бы файлов в ней ни было.
- **Он мгновенно находит что угодно.** Routgenie Explorer ведет индекс имен файлов на ваших локальных дисках,
  актуальный уже в момент открытия.
- **Он создан для работы со многими папками одновременно.** Вкладки на вертикальной боковой панели,
  рабочие области и две панели, которые синхронно перемещаются или сравнивают содержимое.
- **Он бережно относится к вашей системе.** В Windows ничего не меняется, пока вы сами не попросите
  ([что может измениться и как это отменить](docs/system-changes.md), на английском). Расширения
  оболочки других программ работают в отдельном процессе, поэтому ошибка в одном из них не обрушит
  Routgenie Explorer.

Если Routgenie Explorer вам полезен, звезда ⭐ на GitHub поможет другим найти его.

## Возможности

- **Поиск**: прямо по мере ввода, в папке или на всем компьютере, с фильтрами по типу, размеру и
  дате и поиском внутри файлов ([синтаксис поиска](docs/search.md), на английском).
- **Представления**: таблица, список, значки, столбцы и фотографии. Каждая папка помнит свое
  представление, сортировку, группировку и столбцы.
- **Файлы**: операции, которые можно приостанавливать по одной, отмена и повтор действий, пакетное
  переименование и полка для сбора файлов.
- **Расположения**: сетевые папки, которые быстро выдают ошибку, если сервер не в сети, и принимают
  много мелких файлов одновременно, состояние OneDrive, телефоны, SFTP и WebDAV (экспериментально), а также архивы zip, 7z, tar и RAR.
- **Windows**: по желанию открывает папки вместо Проводника, а сценарии и лаунчеры могут
  взаимодействовать с ним ([интеграция](docs/integration.md), на английском).
- **Клавиатура и средства чтения с экрана**: все доступно с клавиатуры, любое сочетание клавиш можно
  изменить ([руководство по клавиатуре](docs/keyboard.md), на английском), а со средствами чтения с
  экрана Routgenie Explorer работает (проверено с NVDA).

[Все возможности](docs/features.md) (на английском) · [Журнал изменений](CHANGELOG.md)

## Производительность

Рядом друг с другом, на одном и том же ПК и с одними и теми же файлами, время отсчитывается от
нажатия клавиши (таймеры показывают реальные секунды):

| | Routgenie Explorer 0.14 | Для сравнения |
| --- | --- | --- |
| Скопировать 20 011 файлов (154 МБ) в другую папку | 22,2 с | Проводник: 208,1 с |
| Отправить папку с 20 011 файлов в Корзину | 0,2 с | Проводник: 22,0 с |
| Удалить папку с 20 011 файлов навсегда (Shift+Delete) | 9,1 с | Проводник: 35,3 с |
| Переместить 20 000 файлов в другую папку на том же диске | 33,6 с | Проводник: 82,1 с |
| Распаковать 10 019 файлов из ZIP | 7,7 с | Проводник: 120,2 с |
| Скопировать 2050 мелких файлов в сетевую папку‡ | 21,8 с | Проводник: 85,5 с |
| Скопировать текстовый лог в 1 ГБ в сетевую папку‡ | 15,8 с | Проводник: 46,0 с |
| Найти один файл где угодно на C:\* | 3,4 с | Проводник: нет результата через 90 с |
| Открыть папку с 1 000 000 файлов† | 2,5 с, 319 МБ | File Pilot 0.8.5: 3,1 с, 667 МБ · Проводник: 5,7 с |
| Проиндексировать диск ReFS (1,3 миллиона элементов) с нуля | 10,2 с | Everything 1.4.1: 118 с |

Всё на одном ПК с корпоративным антивирусом, который замедляет любые программы. Только с Microsoft
Defender разница меньше: [результаты с другого ПК](docs/benchmarks.md#with-microsoft-defender-alone) (на английском).<br>
\* Вне папок, которые индексирует поиск Windows; внутри них Проводник находит файлы намного быстрее.<br>
† Окно Routgenie Explorer появлялось от 2 до 4 с при каждом запуске, пока его проверял антивирус. От появления
окна до полного списка: Routgenie Explorer 0,3 с, File Pilot 2,7 с, Проводник 5,3 с.<br>
‡ Общая папка Windows, ноутбук по Wi-Fi (около 20 МБ/с). Routgenie Explorer копирует несколько файлов одновременно
и запрашивает сжатие SMB, которое лучше всего помогает с текстом; уже сжатые файлы выигрывают меньше.<br>
[Как это измерялось](docs/benchmarks.md) (на английском)

## Установка

Обе загрузки — один и тот же Routgenie Explorer, с теми же возможностями и обновлениями:

- **Установщик**: добавляет Routgenie Explorer в меню «Пуск» и в Параметры › Приложения, для вашей учетной записи
  без разрешения администратора или для всех пользователей.
- **Портативная версия**: один exe, который запускается из любой папки. Параметры › О программе и
  обновления › **Удалить Routgenie Explorer с этого компьютера** удаляет его.

Через [Scoop](https://scoop.sh), который потом сам обновляет Routgenie Explorer:

```bash
scoop bucket add routgenie https://github.com/Koimsurai/scoop-bucket
scoop install routgenie/routgenie
```

Routgenie Explorer проверяет GitHub на наличие новой версии примерно раз в час и устанавливает только файлы,
подписанные его собственным ключом. Для exe нет подписи кода Windows, поэтому при первом запуске
SmartScreen может запросить подтверждение.

### Предварительная версия для Linux

Routgenie Explorer работает и в Linux, пока как предварительная версия, которая выходит вместе с кандидатами в релизы
(RC): X11 и Wayland, x86_64 и ARM64. Эта команда устанавливает его в домашнюю папку, без root:

```bash
curl -fsSL https://github.com/rwroutegenie/Routgenie-Explorer/releases/latest/download/install.sh | sh
```

[Пакеты, дистрибутивы и что уже работает](https://github.com/rwroutegenie/Routgenie-Explorer/issues/65) (на английском)

## Вопросы и ответы

<details>
<summary><b>Затрагивает ли меня AGPL, если я просто пользуюсь программой дома или на работе?</b></summary>

Нет. Лицензия накладывает обязательства только тогда, когда вы распространяете измененный Routgenie Explorer (или
предоставляете его по сети); использование, в том числе внутри компании, никаких обязательств не
налагает.

</details>

<details>
<summary><b>Что он меняет в моей системе и как это убрать?</b></summary>

Ничего, пока вы сами не попросите. Установщик, дополнительная служба поиска и дополнительный
параметр «Открывать папки в Routgenie Explorer» пишут в реестр, и каждое из этих изменений отменяется, когда вы
удаляете Routgenie Explorer или отключаете параметр. В документе
[What Routgenie Explorer changes on your system](docs/system-changes.md) (на английском) перечислены все ключи и
файлы. Параметры › О программе и обновления › **Удалить Routgenie Explorer с этого компьютера** удаляет все.

</details>

<details>
<summary><b>Почему SmartScreen или мой антивирус предупреждает об этом?</b></summary>

Для exe нет подписи кода, а у нового неподписанного exe нет репутации в SmartScreen. К каждому
выпуску прилагаются контрольные суммы SHA-256 и результат проверки в VirusTotal, команда
`gh attestation verify routgenie-<version>.exe -R rwroutegenie/Routgenie-Explorer` подтверждает, что exe собран рабочим
процессом выпуска этого репозитория, а собрать Routgenie Explorer можно и самостоятельно из исходного кода.

Некоторые антивирусы блокируют каждую новую версию, пока вы ее не разрешите. Если антивирус
останавливает новую версию после обновления, Routgenie Explorer возвращает прежнюю версию и сообщает об этом;
разрешите `routgenie.exe` и обновитесь снова.

</details>

<details>
<summary><b>Будет ли версия для Linux или macOS?</b></summary>

Для Linux есть [предварительная версия](#предварительная-версия-для-linux). Версия для macOS будет
позже: первое исследование показало, что Routgenie Explorer может там работать, но сроков пока нет
([текущее состояние](https://github.com/rwroutegenie/Routgenie-Explorer/discussions/1314)).

</details>

## Чего Routgenie Explorer делать не будет

Эти просьбы возникают часто, и ответ на них определен; [причины и чем пользоваться
вместо этого](docs/what-routgenie-wont-do.md) (на английском).

- **Плагины, работающие внутри Routgenie Explorer.** Другие программы работают с ним через
  [API интеграции](docs/integration.md).
- **Внедрение кода в другие программы по умолчанию.** Без него не заменить их диалоги «Открыть» и
  «Сохранить»; [текущее состояние](https://github.com/rwroutegenie/Routgenie-Explorer/discussions/1288).
- **Самостоятельный запуск от имени администратора.** Разрешение запрашивает только та операция,
  которой оно нужно.
- **Особая поддержка отдельной программы.**
- **Собственное контекстное меню Windows** вместо меню Routgenie Explorer. Пункты других программ есть и в меню Routgenie Explorer,
  при желании все на первом уровне.
- **Доступ к сети, о котором вы не просили**, и телеметрия.
- **Веб-браузер** внутри Routgenie Explorer.
- **Параметр на каждое предпочтение** и **все, что замедляет Routgenie Explorer.**
- **Pull request** — примерно до версии 1.0.

## Обратная связь

**Параметры › О программе и обновления › Сообщить о проблеме** заполняет задачу вашими версиями,
основными параметрами и последними строками журнала, удаляя из них вашу учетную запись, а также
имена компьютера, серверов и файлов. Еще в нем указано, как установлен Routgenie Explorer (имена папок скрыты), и
сколько памяти он занимает, какие антивирусы видит «Безопасность Windows» и включены ли они,
антивирусные фильтры файловой системы, а для каждого диска — тип, файловая система, Dev Drive,
блокировка BitLocker и свободное место (метки скрыты). Перед отправкой вы видите точный текст.
Если Routgenie Explorer не запускается, журнал находится в
`%LOCALAPPDATA%\Routgenie Explorer\routgenie.log` (в Linux — `~/.local/state/routgenie/routgenie.log`). Идеи и правки формулировок тоже приветствуются в виде
[задач](https://github.com/rwroutegenie/Routgenie-Explorer/issues).

## Поддержать Routgenie Explorer

Routgenie Explorer бесплатен, его код открыт, платной версии нет, и все функции доступны всем. Если хотите сказать
спасибо, это можно сделать на [Ko-fi](https://ko-fi.com/koimsurai) или на
[爱发电 (Afdian)](https://afdian.com/a/koimsurai), где принимают WeChat Pay и Alipay.
Деньги идут только на ИИ-инструменты для разработки Routgenie Explorer и на компьютеры для тестирования. Они ничего не
открывают, и не поддерживать деньгами совершенно нормально.

## Сборка из исходного кода

Нужны Windows 10 или 11, инструменты сборки MSVC и rustup.

```bash
cargo routgenie                     # run
cargo nextest run --workspace  # tests
```

В [CONTRIBUTING.md](CONTRIBUTING.md) (на английском) описаны соглашения и процесс выпуска, в
[docs/architecture.md](docs/architecture.md) (на английском) — устройство кода.

## Политика подписи кода

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/) (бесплатная подпись кода от SignPath.io, сертификат
выдан SignPath Foundation). Коммиты, ревью и утверждение: [Koimsurai](https://github.com/Koimsurai).
Подписываются только exe, собранные процессом выпуска этого репозитория на GitHub Actions из коммита
с тегом, и каждый выпуск перед подписью утверждается вручную.

## Конфиденциальность

Routgenie Explorer не собирает и не отправляет никаких данных о вас или ваших файлах. Он выходит в сеть только
для проверки новой версии на GitHub (можно отключить), для ее скачивания и для доступа к сетевым
расположениям, которые вы открываете сами
([подробности](docs/system-changes.md#network-access), на английском).

## Благодарности

Routgenie Explorer построен на [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), UI-фреймворке
редактора Zed. Синтаксис поиска следует [Everything](https://www.voidtools.com/), внешний вид многим
обязан приложению [Files](https://files.community/), а боковая панель вкладок — поклон браузеру Arc.
Спасибо сообществу [LINUX DO](https://linux.do).

Routgenie Explorer стал приложением недели в [Windows Weekly 1013](https://twit.tv/shows/windows-weekly/episodes/1013).
О нем писали [Thurrott](https://www.thurrott.com/windows/windows-11/344630/tip-get-this-free-rust-based-file-explorer-replacement),
[Neowin](https://www.neowin.net/news/all-new-windows-11-file-explorer-shows-insane-speed-feats-vs-official-microsoft-app/),
[Wccftech](https://wccftech.com/this-free-rust-based-windows-11-file-explorer-alternative-sends-20000-files-to-the-recycle-bin-in-just-0-2-seconds-over-200x-faster-than-microsofts-own/),
[Mado no Mori](https://forest.watch.impress.co.jp/docs/review/2163895.html) (на японском),
[WinFuture](https://winfuture.de/news,163197.html) (на немецком),
[IT-Connect](https://www.it-connect.fr/routgenie-alternative-explorateur-fichiers-windows/) (на французском) и
[техническая рассылка Жуаня Ифэна №420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html) (на
китайском). Routgenie Explorer включен в [awesome-rust](https://github.com/rust-unofficial/awesome-rust),
[awesome-gpui](https://github.com/zed-industries/awesome-gpui) и
[AlternativeTo](https://alternativeto.net/software/routgenie/about/).

## Название

В греческой мифологии Арка (Routgenie Explorer) — сестра-близнец Ириды, богини радуги и вестницы богов. Сначала я
хотел назвать программу Iris: быстрая, красивая и всегда переносит что-то с места на место. Но Ириду и
так все знают. У Арки тоже были сияющие крылья, пока она не встала на сторону титанов и Зевс не отнял
их. Говорят, что она — вторая, более бледная радуга рядом с радугой сестры: поищите ее, когда в
следующий раз увидите двойную. Название — еще и дань уважения браузеру Arc.


## Лицензия

[AGPL-3.0](LICENSE). Уведомления о сторонних компонентах находятся в
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), а тексты лицензий зависимостей — в
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Copyright © 2026 Koimsurai ([NOTICE](NOTICE))
