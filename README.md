# music-cli

Терминальный Hi-Res плеер для Windows: локальный lossless, YouTube Music, радио, Яндекс Музыка и SoundCloud в одном окне. Один бинарник, внешние кодеки не нужны.

Форк оригинального v0.4.0 · Windows x64 и x86 · последний релиз v0.4.0-fork.5 (11 декабря 2026)

<p align="center">
  <a href="https://github.com/Pe4enka41/music-cli/releases/latest">
    <img src="https://img.shields.io/github/v/release/Pe4enka41/music-cli?style=for-the-badge&logo=github&color=3FE0A8&labelColor=0D1117" alt="Последний релиз" />
  </a>
  <a href="https://github.com/Pe4enka41/music-cli/actions/workflows/build.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/Pe4enka41/music-cli/build.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=CI&labelColor=0D1117" alt="Статус CI" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/github/license/Pe4enka41/music-cli?style=for-the-badge&color=7B8CFF&labelColor=0D1117" alt="Лицензия MIT" />
  </a>
  <img src="https://img.shields.io/badge/Windows-x64%20%7C%20x86-0078D6?style=for-the-badge&logo=windows&logoColor=white&labelColor=0D1117" alt="Windows x64 и x86" />
</p>

<p align="center">
  <a href="#установка"><b>Установка</b></a> ·
  <a href="#чем-отличается"><b>Чем отличается</b></a> ·
  <a href="#сборки-этого-форка"><b>Скачать</b></a> ·
  <a href="#возможности"><b>Возможности</b></a> ·
  <a href="#три-режима-обложки"><b>Обложки</b></a> ·
  <a href="#основные-клавиши"><b>Клавиши</b></a> ·
  <a href="#что-изменено-в-форке"><b>Изменения форка</b></a> ·
  <a href="docs/APPEARANCE.md"><b>Настройка вида</b></a> ·
  <a href="docs/SECURITY.md"><b>Безопасность</b></a>
</p>

> [!IMPORTANT]
> **Это форк.** Оригинальный проект: [noobsera13-hash/music-cli](https://github.com/noobsera13-hash/music-cli).
> Здесь только Windows: системный TLS вместо rustls, исправления YouTube и радио, автообновление библиотеки.
> Подробный список отличий: [FORK.md](FORK.md).

---

<p align="center">
  <img src="assets/demo.gif" alt="music-cli: терминальный плеер с обложкой, FFT-визуализатором и списком треков" width="820" />
  <br/>
  <sub><a href="docs/APPEARANCE.md">Как настроить шрифт, цвета и HD-обложки как на видео →</a></sub>
</p>

---

## Чем отличается

Если нужен только локальный плейлист, подойдут foobar2000 или mpv. Этот плеер для случая, когда локальная музыка и стриминг должны жить в одном окне терминала.

- **Один бинарник.** Локальные FLAC, ALAC, WAV, MP3, OGG, Opus и AAC плюс четыре сетевых источника. Внешние кодеки ставить не нужно.
- **Работает в сетях с DPI.** Все HTTPS-запросы идут через системный стек Windows (Schannel), а не через rustls. Это YouTube Music, радио, SoundCloud, Яндекс Музыка и загрузка yt-dlp.
- **Терминальный интерфейс.** Обложки в трёх режимах, FFT-визуализатор, караоке с подсветкой слов, 5-полосный эквалайзер.

---

## Пять источников, один вывод

<p align="center">
  <img src="assets/screens/sources.svg" alt="Локальная библиотека, YouTube Music, радио, Яндекс Музыка и SoundCloud играют через один интерфейс и выводятся через WASAPI Shared или Exclusive" width="100%" />
</p>

Локальные файлы не перекодируются, сеть идёт через системный TLS Windows. Переключение источников — клавишами <code>1</code>–<code>5</code>.

---

## Сборки этого форка

Сборки только для Windows. Готовые файлы лежат в [GitHub Releases](https://github.com/Pe4enka41/music-cli/releases/latest) вместе с `SHA256SUMS`, подробный список изменений — в [FORK.md](FORK.md).

| Платформа | Файл в релизе |
|---|---|
| **Windows x64** | `music.exe` |
| **Windows x86 (32 бита)** | `music-windows-x86.exe` |

---

## Установка

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/Pe4enka41/music-cli/main/install.ps1 | iex
```

Установщик сам выбирает `music.exe` (x64) или `music-windows-x86.exe` (x86), проверяет `SHA256SUMS` и добавляет команду в `PATH`. Для запуска может понадобиться Visual C++ Redistributable той же разрядности.

<details>
<summary>Установка через CMD или с другим именем команды (<code>music-cli</code>)</summary>

**CMD (Командная строка):**
```cmd
powershell -NoProfile -ExecutionPolicy Bypass -Command "irm https://raw.githubusercontent.com/Pe4enka41/music-cli/main/install.ps1 | iex"
```

**Если команда `music` уже занята:**
```powershell
irm https://raw.githubusercontent.com/Pe4enka41/music-cli/main/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -CommandName music-cli
```

</details>

> [!NOTE]
> Для обновления закрой плеер и запусти тот же установщик. После первой установки открой новое окно терминала, чтобы подхватился обновлённый `PATH`.

---

## Запуск в терминале

```powershell
music                # восстановить прошлую папку и вкладку
music "D:\Music"     # Windows: открыть конкретную папку
```

- `F1` показывает **все треки** библиотеки без дублей. Копия ближе к корню имеет приоритет.
- `F4` открывает **плейлисты** по папкам. `F5` играет всю папку с подпапками.
- `F7` импортирует **плейлисты** из `.m3u/.m3u8`, `.csv` (Exportify/Spotify), `.txt`, `.json` и публичных ссылок Spotify (`open.spotify.com/...`). Импорт сопоставляет треки с локальной библиотекой и YouTube Music.

---

## Возможности

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>Hi-Res звук</h3>
      Один бинарник без внешних кодеков: <b>FLAC, WAV, ALAC, MP3, OGG, Opus, AAC/M4A</b>, sinc-ресемплинг (<code>rubato</code>).<br/>
      • <b>Windows:</b> WASAPI Shared + событийный <b>WASAPI Exclusive</b> с выбором ЦАП (<code>O</code>)
    </td>
    <td width="50%" valign="top">
      <h3>Обложки, FFT и Zen-караоке</h3>
      • Режимы обложек: <code>ASCII</code>, <code>Pixel</code> (<code>▀</code>) и <code>HD</code> (Kitty / Sixel / iTerm2)<br/>
      • Анимации: <code>диск</code>, <code>3d ось</code>, <code>статика</code> (<code>V</code>), сборка частицами<br/>
      • Живой <b>FFT-визуализатор</b> вокруг обложки или столбиками (<code>E</code>)<br/>
      • <b>Караоке</b> с подсветкой активного слова (<code>.lrc</code>, теги, <code>lrclib.net</code>, прикрепление <code>T</code>)
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>5 источников музыки</h3>
      • <b>[1] Локальная библиотека:</b> все треки (<code>F1</code>), папки-плейлисты (<code>F4</code>), индекс с кэшем по размеру и mtime<br/>
      • <b>[2] YouTube Music:</b> каталог, «Моя волна», стрим с перемоткой, скачивание с тегами и обложкой (<code>D</code>)<br/>
      • <b>[3] Интернет-радио:</b> 21+ станция (Radio Paradise FLAC, SomaFM, Nightride FM) + <code>radio-browser.info</code><br/>
      • <b>[4] Яндекс Музыка:</b> поиск, «Моя волна», лайки, плейлисты (<code>L</code>)<br/>
      • <b>[5] SoundCloud:</b> поиск, стриминг, лайки и плейлисты (<code>L</code>)
    </td>
    <td width="50%" valign="top">
      <h3>EQ, фон, плейлисты и Discord</h3>
      • <b>5-полосный эквалайзер</b> в реальном времени с пресетами (Flat, Bass Boost, Vocal, Rock, Electronic, Acoustic, Custom)<br/>
      • <b>Фоновое управление:</b> Windows SMTC + глобальные хоткеи + трей (<code>F8</code>)<br/>
      • <b>Импорт плейлистов (<code>F7</code>):</b> ссылки Spotify, <code>.m3u/.m3u8</code>, <code>.csv</code> Exportify, <code>.txt</code>, <code>.json</code><br/>
      • <b>Discord Rich Presence</b> в настройках (<code>O</code>) без сторонних библиотек
    </td>
  </tr>
</table>

---

## Три режима обложки

Одна и та же обложка в трёх режимах отрисовки. Клавиша <code>g</code> переключает их на ходу, вращение при этом не останавливается.

<p align="center">
  <img src="assets/demo.gif" alt="HD-обложка: полноценное изображение" width="32%" />
  <img src="assets/screens/cover-ascii.gif" alt="Обложка из ASCII-символов" width="32%" />
  <img src="assets/screens/cover-pixel.gif" alt="Обложка из цветных полублоков" width="32%" />
</p>
<p align="center">
  <sub><b>HD</b> — изображение · <b>Текст</b> — символы ASCII · <b>Пиксели</b> — полублоки <code>▀</code></sub>
</p>

---

## Что изменено в форке

База: оригинальный v0.4.0, коммит `2200bde`. Ниже все отличия этой сборки. Подробные причины и история версий есть в [FORK.md](FORK.md).

**Сеть и YouTube**

- **TLS через систему.** Все HTTPS-клиенты идут через Schannel и системное хранилище сертификатов: каталог и поиск YouTube Music, аудиопотоки `googlevideo.com`, обложки, тексты, радио, SoundCloud, Яндекс Музыка, импорт плейлистов и загрузка yt-dlp. В сетях, где DPI рвёт rustls, всё открывается так же, как в браузере.
- **Проба yt-dlp без ложной ошибки.** Таймаут поднят с 2 до 15 секунд: официальный `yt-dlp.exe` распаковывается при каждом запуске и тратит на это около 3 секунд. Результат пробы, версия и JS runtime кэшируются до конца работы процесса, поэтому каждый трек не ждёт распаковку. В настройках видно `yt-dlp · <версия>`, `JS runtime · node ...` и `yt-dlp-ejs · найден`.
- **Воспроизведение с импортированными cookies.** При входе в YouTube Music yt-dlp сам выбирает клиентов, совместимых с cookies. Раньше явный список клиентов сбивал помощник на внутренней ошибке `new_player_ytcfg`, и плеер показывал «yt-dlp не получил доступ к аудио». Для гостя список клиентов остался прежним.
- **Понятные ошибки YouTube.** Ответ 403, сбой загрузки и ошибка выбора клиента показываются отдельными сообщениями с подсказкой, а не общим «повтори попытку».
- **Один повтор при 403 и сетевом сбое.** Плеер сбрасывает кэш ссылки, получает новую и пробует снова. После успешного открытия старое сообщение об ошибке убирается.
- **Радио, которое отвечало 403.** `LiveIcySource` отправляет браузерный `User-Agent`, поэтому Radio Paradise FLAC/Ogg и SomaFM играют там, где раньше был отказ.

**Файлы и библиотека**

- **Битрейт AAC как в файле.** Если ES-дескриптор пустой, берётся битрейт контейнера: в списке `AAC 129k`, а не `AAC 6k`. Файлы не перекодируются.
- **Имена скачиваний без дубля исполнителя.** Имя строится из итоговых тегов: было `Rick Astley - Rick Astley - ...`, стало `Rick Astley - Never Gonna Give You Up [<video id>].m4a`.
- **Обложка и теги в скачанном файле.** При скачивании из YouTube Music теги и обложка записываются внутрь файла. Трек сразу виден в библиотеке с картинкой, и обложку показывают другие плееры, а не только этот.
- **Библиотека обновляется сама.** `notify` следит за папками; новые, изменённые и удалённые файлы появляются через 1,2 секунды без перезапуска, скан инкрементальный.

**Интерфейс**

- **Цвета и Unicode в `cmd`.** Классическая консоль Windows больше не переключается на ASCII: рамки, иконки и цвета те же, что в Windows Terminal. ASCII остался в режиме совместимости.
- **Шапка без наложений.** `F7 плейлисты` стоит после `5 soundcloud`, вкладка `4 яндекс` больше не перекрыта, зоны кликов не пересекаются.

**Платформа**

- **Сборка только под Windows.** CI собирает x64 и x86; Linux, macOS и Android в этом форке не собираются. Удалены Android-приложение, Termux- и Unix-установщики, Arch-пакет и macOS-скрипты.
- **Установщик и релизы форка.** `install.ps1` скачивает `music.exe` для x64 или `music-windows-x86.exe` для x86 из релизов этого форка и проверяет `SHA256SUMS`.
- **Версия с меткой форка.** `music --version` показывает `0.4.0+fork.5`, так сборку не спутать с оригинальной v0.4.0.
- **Оформление репозитория.** README переписан под Windows, добавлены схема пяти источников и гифки трёх режимов обложки.

---

## Основные клавиши

| Клавиша | Действие |
|---|---|
| `Space` | Пауза / Пуск |
| `←` / `→` | Перемотка −10с / +10с |
| `N` / `P` | Следующий / Предыдущий трек |
| `Tab` / `F` | Вид плеера: Split → Обложка + караоке → Обложка \| текст → Чистая обложка · `Esc` назад |
| `V` / `G` / `E` | Режим обложки (`диск` / `3d ось` / `статика`) · `ASCII → Pixel → HD` · FFT-визуализатор |
| `H` / `Р` | Показать или скрыть руки в Zen-режиме |
| `1`-`5` | Локальные / YouTube Music / Радио / Яндекс Музыка / SoundCloud |
| `/` · `S` · `Z` / `R` | Поиск · Сортировка (`Shift+S` включает обратную) · Перемешать (`⇄`) / Повтор (`↻`) |
| `D` / `B` / `L` | Скачать трек с тегами (YTM) · Избранное радио · Вход в аккаунт (Яндекс / SoundCloud) |
| `O` | Настройки: папка (`C`), ЦАП, WASAPI (`M`), эквалайзер, фоновое управление, Discord RPC |
| `F7` / `F8` / `T` | Импорт плейлистов · Трей Windows · Прикрепить локальный текст (`.lrc` / `.txt`) |
| `?` / `Q` | Справка / Выход |

---

## Подробности и тонкая настройка

<details>
<summary><b>Эквалайзер, Discord Rich Presence и локальные тексты</b></summary>

- **Эквалайзер (`O → Эквалайзер`):** включи клавишей `Enter`, стрелками `←` / `→` выбирай пресет (`Flat`, `Bass Boost`, `Vocal`, `Rock`, `Electronic`, `Acoustic`) или крути полосы от −12 до +12 дБ (сохраняется в `Custom`).
- **Discord Rich Presence (`O → Фоновое управление`):** укажи Application ID из [Discord Developer Portal](https://discord.com/developers/applications) и включи интеграцию. Показывает трек, исполнителя, альбом и таймер; на паузе очищается. По умолчанию выключено.
- **Локальный текст (`T`):** на выделенном локальном треке или в Zen укажи путь к UTF-8 `.lrc`/`.txt` или переключись по `Tab` для вставки текста и сохрани через `F2`. Таймкоды LRC подхватываются сразу.

</details>

<details>
<summary><b>Фоновое управление, трей и конфиг хоткеев</b></summary>

- **Windows:** системная медиапанель (SMTC), медиаклавиши и кнопки гарнитуры работают в фоне. В `O → Фоновое управление` можно переназначить сочетания и включить трей (`F8` скрывает/возвращает классическую консоль; в Windows Terminal меню трея активно без скрытия общего окна).
- **Восстановление ЦАП:** при отключении устройства плеер автоматически переключается на системный выход и сохраняет позицию локального трека.

| Поле в `config.json` | По умолчанию |
|---|---|
| `global_hotkeys_enabled` | `true` |
| `hotkey_play_pause` | `Ctrl+Alt+Space` |
| `hotkey_next` | `Ctrl+Alt+Right` |
| `hotkey_previous` | `Ctrl+Alt+Left` |
| `tray_enabled` | `true` (Windows) |

Поддерживаются модификаторы `Ctrl`, `Alt`, `Shift`, `Super` (`Win`) и клавиши `Space`, стрелки, `A`-`Z`, `0`-`9`, `F1`-`F12`, `MediaPlayPause`, `MediaNext`, `MediaPrev`.

</details>

<details>
<summary><b>Кэш и удаление</b></summary>

- `music --cache-info` показывает пути и размеры настроек, индекса, кэша текстов и скачанных треков.
- `music --clear-cache` очищает индекс библиотеки и кэш текстов. Перед очисткой закрой другие копии плеера.
- **Удаление:** `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall` (добавь `-PurgeData` для удаления настроек и кэша).

Локальная музыка и скачанные треки при удалении не трогаются.

</details>

<details>
<summary id="сборка-из-исходников"><b>Сборка из исходников (Windows)</b></summary>

Нужны [Rust](https://rustup.rs/) с MSVC-тулчейном и Visual Studio Build Tools с компонентом «Desktop development with C++».

```powershell
cargo build --release --locked
# готовый бинарник: target\release\term-player.exe
```

Скопируй его как `music.exe` в `%LOCALAPPDATA%\music-cli` и добавь эту папку в `PATH`. Или используй установщик из раздела [Установка](#windows-powershell).

</details>

---

<p align="center">
  <sub>Сделано на Rust · Распространяется под лицензией <a href="LICENSE">MIT</a></sub>
</p>
