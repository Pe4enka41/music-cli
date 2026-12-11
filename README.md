> [!IMPORTANT]
> **Это форк.** Оригинальный проект: [noobsera13-hash/music-cli](https://github.com/noobsera13-hash/music-cli).
> Форк работает только в Windows (x64 и x86). Системный TLS заменяет rustls, а проверка yt-dlp учитывает медленный старт. Потоки YouTube и радио работают в сетях с DPI. Библиотека показывает реальный битрейт, имена скачанных файлов не дублируют исполнителя.
> Коротко об отличиях: [Что изменено в форке](#что-изменено-в-форке). Подробно: [FORK.md](FORK.md).

<p align="center">
  <a href="https://github.com/Pe4enka41/music-cli/releases/latest">
    <img src="https://img.shields.io/github/v/release/Pe4enka41/music-cli?style=for-the-badge&logo=github&color=3FE0A8&labelColor=0D1117" alt="Latest Release" />
  </a>
  <a href="https://github.com/Pe4enka41/music-cli/actions/workflows/build.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/Pe4enka41/music-cli/build.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=CI&labelColor=0D1117" alt="CI Status" />
  </a>
  <a href="https://github.com/noobsera13-hash/music-cli/stargazers">
    <img src="https://img.shields.io/github/stars/noobsera13-hash/music-cli?style=for-the-badge&logo=starship&logoColor=FFBD2E&color=FFBD2E&labelColor=0D1117" alt="Upstream Stars" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/github/license/Pe4enka41/music-cli?style=for-the-badge&color=7B8CFF&labelColor=0D1117" alt="License MIT" />
  </a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square&logo=rust&logoColor=white&labelColor=121A24" alt="Rust" />
  <img src="https://img.shields.io/badge/Windows-x64%20%7C%20x86-0078D6?style=flat-square&logo=windows&logoColor=white&labelColor=121A24" alt="Windows" />
  <img src="https://img.shields.io/badge/Fork-Windows-3FE0A8?style=flat-square&logo=github&logoColor=white&labelColor=121A24" alt="Fork for Windows" />
</p>

<p align="center">
  <b>Быстрый портативный Hi-Res аудиоплеер для терминала на Rust</b> (<code>ratatui</code>, <code>symphonia</code>, <code>cpal</code>, <code>rustfft</code>)<br/>
  Локальный lossless, YouTube Music, Яндекс Музыка, SoundCloud, интернет-радио, караоке и 5-полосный EQ. Только Windows.
</p>

<p align="center">
  <a href="#сборки-этого-форка"><b>Скачать</b></a> ·
  <a href="#что-изменено-в-форке"><b>Что изменено в форке</b></a> ·
  <a href="#возможности"><b>Возможности</b></a> ·
  <a href="#установка"><b>Установка</b></a> ·
  <a href="#основные-клавиши"><b>Клавиши</b></a> ·
  <a href="docs/APPEARANCE.md"><b>Настройка вида</b></a> ·
  <a href="docs/SECURITY.md"><b>Безопасность</b></a>
</p>

---

<p align="center">
  <img src="assets/demo.gif" alt="music-cli demo" width="820" />
  <br/>
  <sub><a href="docs/APPEARANCE.md">Как настроить шрифт, цвета и HD-обложки как на видео →</a></sub>
</p>

---

## Возможности

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>Hi-Res звук из коробки</h3>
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
      • <b>[1] Локальная библиотека:</b> все треки (<code>F1</code>), папки-плейлисты (<code>F4</code>), мгновенная индексация<br/>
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

## Что изменено в форке

База — оригинальный v0.4.0, коммит `2200bde`. Ниже отличия, которые заметны в работе. Полный список с деталями лежит в [FORK.md](FORK.md).

- **TLS через систему.** Все HTTPS-запросы идут через Schannel и системное хранилище сертификатов. В сетях, где DPI рвёт rustls, каталог YouTube Music, аудиопотоки, обложки, тексты, радио, SoundCloud и Яндекс Музыка открываются так же, как в браузере.
- **Проверка yt-dlp без ложной ошибки.** Таймаут пробы поднят с 2 до 15 секунд, результат кэшируется до конца работы процесса, поэтому каждый трек не ждёт распаковку yt-dlp.
- **Один повтор при 403 и сетевом сбое.** Плеер сбрасывает кэш ссылки, получает новую и пробует снова. После успешного открытия старое сообщение об ошибке убирается.
- **Радио, которое отвечало 403.** `LiveIcySource` отправляет браузерный `User-Agent`, поэтому Radio Paradise FLAC/Ogg и SomaFM играют там, где раньше был отказ.
- **Битрейт AAC как в файле.** Если ES-дескриптор пустой, берётся битрейт контейнера: в списке `AAC 129k`, а не `AAC 6k`. Файлы не перекодируются.
- **Имена скачиваний без дубля исполнителя.** Имя строится из итоговых тегов: было `Rick Astley - Rick Astley - ...`, стало `Rick Astley - Never Gonna Give You Up [<video id>].m4a`.
- **Обложка в скачанном файле.** При скачивании из YouTube Music теги и обложка записываются внутрь файла. Трек сразу виден в библиотеке с картинкой, и обложку показывают другие плееры, а не только этот.
- **Цвета и Unicode в `cmd`.** Классическая консоль Windows больше не переключается на ASCII: рамки, иконки и цвета те же, что в Windows Terminal. ASCII остался в режиме совместимости.
- **Библиотека обновляется сама.** `notify` следит за папками; новые, изменённые и удалённые файлы появляются через 1,2 секунды без перезапуска, скан инкрементальный.
- **Версия с меткой форка.** `music --version` показывает `0.4.0+fork.4`, так сборку не спутать с оригинальной v0.4.0.
- **Сборка только под Windows.** CI собирает x64 и x86; Linux, macOS и Android в этом форке не собираются.

---

## Сборки этого форка

> [!IMPORTANT]
> Это сборка только для Windows. Сборок для других платформ здесь нет. Они остались в [оригинальном проекте](https://github.com/noobsera13-hash/music-cli).
> Готовые бинарники лежат в [GitHub Releases форка](https://github.com/Pe4enka41/music-cli/releases/latest) вместе с `SHA256SUMS`.
> Список изменений: [FORK.md](FORK.md).

| Платформа | Файл в релизе |
|---|---|
| **Windows x64** | `music.exe` |
| **Windows x86 (32 бита)** | `music-windows-x86.exe` |

<p align="center">
  <a href="https://github.com/Pe4enka41/music-cli/releases/latest">
    <img src="https://img.shields.io/badge/Скачать_релиз_форка-GitHub_Releases-3FE0A8?style=for-the-badge&logo=github&logoColor=0D1117&labelColor=102924" alt="Скачать релиз форка" />
  </a>
  <a href="docs/SECURITY.md">
    <img src="https://img.shields.io/badge/SHA--256_и_Безопасность-docs%2FSECURITY.md-5CE1E6?style=for-the-badge&logo=shield&logoColor=0D1117&labelColor=132232" alt="Безопасность и SHA-256" />
  </a>
</p>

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

## Участники

- [@obezglavlen](https://github.com/obezglavlen): первая версия поддержки macOS ([PR #12](https://github.com/noobsera13-hash/music-cli/pull/12))
- [@mijock](https://github.com/mijock): исправление HTTP 403 при старте нового потока YouTube Music ([PR #15](https://github.com/noobsera13-hash/music-cli/pull/15))
- [@vrtxm](https://github.com/vrtxm) и [@scitchy](https://github.com/scitchy): идеи и пользовательские форки для Яндекс Музыки и SoundCloud
- [@Namilsk](https://github.com/Namilsk): помощь с пакетом Arch Linux ([PR #1](https://github.com/noobsera13-hash/music-cli/pull/1))

---

<p align="center">
  <sub>Сделано на Rust · Распространяется под лицензией <a href="LICENSE">MIT</a></sub>
</p>
