# music-cli

Быстрый портативный Hi-Res аудиоплеер для терминала на Rust (`ratatui`, `symphonia`, `cpal`, `rustfft`). Есть отдельное приложение для Android.

## Официальные сборки

| Платформа | Что выбрать | Файл в релизе |
|---|---|---|
| Windows x64 | [PowerShell](#windows-powershell) | `music.exe` |
| Windows x86 (32 бита) | [Тот же установщик PowerShell](#windows-powershell) | `music-windows-x86.exe` |
| Arch Linux, Manjaro, EndeavourOS (x86_64) | [Готовый пакет, `pacman -U`](#arch-linux-manjaro-и-endeavouros-x86_64) | `music-cli-<версия>-1-x86_64.pkg.tar.zst` |
| Ubuntu, Debian, Fedora и другие Linux (x86_64) | [`install.sh`](#ubuntu-debian-fedora-и-другие-linux-x86_64) | `music-linux-x86_64` |
| Linux ARM64 и другие архитектуры | [Сборка из исходников](#сборка-из-исходников-на-linux) | Исходники |
| macOS Apple Silicon и Intel | [`install.sh`](#macos-apple-silicon-и-intel) | `music-macos-arm64`, `music-macos-x86_64` |
| Android 8.0+ | [Нативное приложение](#android) | `music-cli-android.apk` |
| Termux | [Сборка терминальной версии](docs/TERMUX.md) | `scripts/build-termux.sh` в исходниках |

[Файлы релиза и контрольные суммы][releases]

[releases]: https://github.com/noobsera13-hash/music-cli/releases

![music-cli demo](assets/demo.gif)

[Как настроить внешний вид как на видео](docs/APPEARANCE.md)

## Установка

### Ubuntu, Debian, Fedora и другие Linux (x86_64)

```sh
curl -fsSL https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.sh | sh
```

Скрипт скачивает готовый `music-linux-x86_64` и проверяет его по `SHA256SUMS`, если файл есть в релизе. Для запуска нужны совместимая glibc и ALSA (`libasound2` или `libasound2t64` в Debian/Ubuntu, `alsa-lib` в Fedora). Если команда `music` занята, передай `sh -s -- --name music-cli` вместо `sh`. Проверь имя командой `command -v music` в своей оболочке, где видны её алиасы и функции.

### Arch Linux, Manjaro и EndeavourOS (x86_64)

Скачай готовый `music-cli-<версия>-1-x86_64.pkg.tar.zst` из [GitHub Releases][releases]. Пакет собирает `arch-package.yml`. Установка через `pacman` обходится без Rust и сборки на твоём компьютере. Выполни команду в папке с одним скачанным пакетом.

```sh
sudo pacman -U ./music-cli-*-x86_64.pkg.tar.zst
```

### macOS (Apple Silicon и Intel)

```sh
curl -fsSL https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.sh | sh
```

Установщик выбирает `music-macos-arm64` для Apple Silicon или `music-macos-x86_64` для Intel и проверяет бинарник по `SHA256SUMS`. Если в последнем релизе нет нужного бинарника, установщик скачает исходники и запустит сборку. Для неё нужны Rust и Command Line Tools от Xcode. Для своего имени команды передай `sh -s -- --name music-cli` вместо `sh`.

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.ps1 | iex
```

Установщик выбирает `music.exe` для 64-битной Windows или `music-windows-x86.exe` для 32-битной. Для запуска может понадобиться распространяемый пакет Visual C++ той же разрядности.

### Windows (CMD / Командная строка)

```cmd
powershell -NoProfile -ExecutionPolicy Bypass -Command "irm https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.ps1 | iex"
```

Если `music` уже занят, установщик предложит `music-cli`. Для явного выбора имени скачай скрипт и запусти его с параметром `-CommandName`.

```powershell
irm https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -CommandName music-cli
```

Для обновления закрой плеер и запусти тот же установщик с тем же именем. Установщики проверяют SHA-256 готового бинарника по `SHA256SUMS`, когда файл есть в релизе, и проверяют запуск. Если команда ещё не видна, используй полный путь из вывода установщика. На Windows открой новое окно терминала для обновления PATH. На Linux и macOS добавь каталог `$HOME/.local/bin` в PATH командой `export PATH="$HOME/.local/bin:$PATH"`.

[Подпись Windows, проверка SHA-256 и доступ к cookies](docs/SECURITY.md)

## Android

На Android 8.0 и новее доступно отдельное приложение с локальной медиатекой, поиском в YouTube Music и фоновым воспроизведением. Скачай `music-cli-android.apk` и `SHA256SUMS` из [GitHub Releases][releases]. [Сборка и разрешения](android/README.md)

## Запуск в терминале

После установки открывай любой терминал и пиши:

```sh
music
```

- `music` восстанавливает выбранную папку, вкладку и вид. При первом запуске плеер подхватывает музыку из текущей папки.
- Можно передать папку явно: `music ~/Music` (Linux и macOS) или `music "D:\Music"` (Windows).
- `F1` «все треки» показывает музыку из всех папок библиотеки без дублей. Из копий выбирается та, что ближе к корню библиотеки.
- `F4` «плейлисты» открывает папки со всеми их треками. Раскладывай музыку по папкам в файловом менеджере.
- `F5` или «Играть папку» запускает открытую папку вместе с подпапками. `Backspace`, `..` и клик по пути ведут назад. Файлы `.m3u` и `.m3u8` открываются в режиме чтения.
- `F7` открывает импортированные плейлисты и импорт нового списка из файла (`.m3u`, `.m3u8`, `.csv` Exportify/Spotify, `.txt`, `.json`) или по публичной ссылке Spotify (`open.spotify.com/playlist/...`, `album/...`, `track/...`). Треки сопоставляются сначала с локальной библиотекой, затем с YouTube Music, а совпадения и пропуски показываются в сводке.

### Кэш и удаление

- `music --cache-info` показывает пути и размеры данных, настроек, кэшей и скачанных треков.
- `music --clear-cache` очищает индекс библиотеки и кэш текстов песен. Закрой другие экземпляры плеера перед очисткой, иначе они могут снова записать кэш.
- Windows: `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall`. Для команды с другим именем добавь `-CommandName music-cli`.
- Linux и macOS: `sh install.sh --uninstall`. Для команды с другим именем добавь `--name music-cli`. Если менял каталог установки через `BIN_DIR`, передай его и при удалении.
- Arch: `sudo pacman -Rns music-cli` удаляет пакет.

При удалении через установщик настройки, кэш и сохранённые сессии сохраняются. Чтобы очистить данные приложения, добавь `-PurgeData` на Windows или `--purge-data` на Linux и macOS. Локальная библиотека и скачанные треки остаются на диске.

### Сборка из исходников на Linux

Для ARM64 и других архитектур Linux собери плеер из исходников. Понадобятся актуальный Rust (`cargo`), C-компилятор, `pkg-config` и заголовки ALSA. Сборка может занять несколько гигабайт.

- Debian / Ubuntu: `sudo apt install libasound2-dev pkg-config`
- Fedora: `sudo dnf install alsa-lib-devel pkgconf-pkg-config`
- Arch: `sudo pacman -S alsa-lib pkgconf`

```sh
cargo build --release --locked
install -Dm755 target/release/term-player "$HOME/.local/bin/music"
```

### Сборка из исходников на macOS

Установи [Rust](https://rustup.rs/) и Command Line Tools от Xcode. Запусти скрипт из папки с исходниками.

```sh
xcode-select --install
./scripts/build-macos.sh
```

Скрипт собирает плеер для текущей архитектуры и устанавливает его в `~/.local/bin/music`. Можно задать `BIN_DIR` и `--name`, а для сборки без установки передать `--no-install`. Чтобы собрать Intel-бинарник на Apple Silicon с rustup, выполни `CARGO_TARGET=x86_64-apple-darwin ./scripts/build-macos.sh --no-install`.

## Возможности

- **Hi-Res локальный звук из коробки (один бинарник):** FLAC, WAV, ALAC, MP3, OGG, Opus, AAC/M4A, sinc-ресемплинг (`rubato`), на Linux вывод через ALSA / PipeWire / PulseAudio (F32/F64/I32/I16/U16), на Windows — WASAPI Shared + событийный **WASAPI Exclusive** с выбором ЦАП (`O`). На macOS плеер использует системный CoreAudio. Выбрать устройство или вернуться к системному выходу можно клавишей `O`.
- **Обложки и визуализация:** `ASCII` (цветные символы), `Pixel` (`▀`) и `HD` (графика Kitty, Sixel или iTerm2 с переходом на Pixel, если терминал её не поддерживает). Режимы `диск` / `3d ось` / `статика` (`V`), анимация сборки частицами, FFT-визуализатор (Вокруг обложки → Столбики → Выкл, клавиша `E`). В режимах «статика» и «3d ось» спектр обрамляет обложку сплошными полосами с градиентом.
- **Вид плеера (`Tab` / `F`):** Split → Обложка + караоке → Обложка | текст → Чистая обложка → Split. Караоке поддерживает подсветку активного слова (`.lrc`, встроенные теги, автопоиск `lrclib.net` + кэш).
- **Стриминг:**
  - **YouTube Music (`2`):** полноэкранный каталог с обложками, поиск треков и альбомов, кнопка **«Моя волна»** с автопродолжением, быстрый запуск, стрим с перемоткой (HTTP Range + LRU), скачивание трека (`D`) с сохранением тегов и обложки, установка `yt-dlp` с проверкой SHA-256 (`I`), вход в аккаунт через Настройки (`O` — импорт cookies из браузера / `cookies.txt` или OAuth по коду) и управление коллекциями (`F5`). Для чтения cookies из браузера сначала выбери профиль и подтверди доступ.
  - **Интернет-радио (`3`):** 21 кураторская станция (включая Radio Paradise FLAC, SomaFM, Nightride FM, Radio Record) + поиск по `radio-browser.info`, ICY-метаданные, избранное (`B`).
  - **Яндекс Музыка (`4`):** поиск, «Моя волна», лайки и плейлисты. Для функций аккаунта открой вход клавишей `L`.
  - **SoundCloud (`5`):** поиск и стриминг, лайки и плейлисты после входа через `L`.

На macOS HD-обложки работают в Kitty, iTerm2 и терминалах с поддержкой Sixel. При недоступности графического протокола плеер использует Pixel. Установщик помощника YouTube Music скачивает универсальный `yt-dlp_macos` и сверяет его SHA-256 с `SHA2-256SUMS` того же релиза yt-dlp. Если ставишь обычный скрипт `yt-dlp` вручную, ему нужен `python3`.

## Основные клавиши

| Клавиша | Действие |
|---|---|
| `Space` | Пауза / Пуск |
| `←` / `→` | Перемотка −10с / +10с |
| `N` / `P` | Следующий / Предыдущий трек |
| `Tab` / `F` | Сменить вид плеера · `Esc` возвращает в Split или в каталог YouTube Music |
| `V` / `G` / `E` | Режим обложки / ASCII → Pixel → HD / визуализатор |
| `H` / `Р` | Показать или скрыть руки в Zen с обложкой по центру |
| `1`–`5` | Локальные / YouTube Music / Радио / Яндекс Музыка / SoundCloud |
| `/` | Поиск · `S` / `Shift+S` — сортировка · `Z` / `R` — `⇄` / `↻` |
| `O` | Настройки (смена папки `C`, выбор ЦАП, WASAPI Shared/Exclusive `M`) |
| `F7` | Импортированные плейлисты (файлы M3U/CSV/TXT/JSON и ссылки Spotify) |
| `F8` | Скрыть или вернуть классическую консоль Windows через трей |
| `T` | Добавить текст к локальному треку |
| `?` / `Q` | Справка / Выход |

### ЦАП и медиаклавиши

При потере активного устройства плеер пробует открыть системный аудиовыход. Локальный трек с перемоткой продолжится примерно с прежней позиции, а поставленный на паузу останется на паузе. Если выход недоступен, подключи устройство, выбери его или «Системный выход» в `O`, затем нажми `Space`.

### Эквалайзер, Discord и тексты

- **Эквалайзер.** Открой `O → Эквалайзер` и включи его клавишей `Enter`. Стрелками `←` / `→` выбирай пресет или меняй усиление на выбранной полосе от −12 до +12 дБ. Редактирование полосы сохраняет профиль Custom. Доступны Flat, Bass Boost, Vocal, Rock, Electronic и Acoustic. Настройки действуют сразу и сохраняются между запусками.
- **Discord Rich Presence.** В `O → Фоновое управление` укажи Application ID своего приложения из [Discord Developer Portal](https://discord.com/developers/applications) и включи Discord Rich Presence. Пока трек играет, настольный Discord получает название, исполнителя, альбом и время воспроизведения. На паузе или после остановки статус очищается. По умолчанию интеграция выключена.
- **Локальный текст.** Нажми `T` на выделенном треке в локальном списке или во время прослушивания локального трека в Zen. Вставь путь к файлу UTF-8 `.lrc` или `.txt` и нажми `Enter`. Для вставки или набора текста переключись клавишей `Tab` и сохрани через `F2`. Плеер распознаёт таймкоды LRC и сразу обновляет караоке для текущего трека. Текст сохраняется рядом с аудио или в кэше приложения, если папка доступна только для чтения. При наличии текста плеер показывает его путь и отменяет сохранение.

### Фоновое управление

- **Windows.** Системная медиапанель (SMTC), медиаклавиши и кнопки гарнитуры работают при переключении в другое окно. В `O → Фоновое управление` можно поменять сочетания и включить или выключить значок в трее. Открой сочетание клавишей `Enter`, введи новое значение и нажми `Enter` для сохранения или `Esc` для отмены. Изменения действуют сразу. Ошибки регистрации видны в этом же разделе.
- **Трей Windows.** `F8` и щелчок по значку скрывают или возвращают окно классической консоли. Контекстное меню управляет воспроизведением и выходом. В Windows Terminal и других хостах ConPTY меню доступно, а скрытие общего окна отключено.
- **Linux.** Системные медиаклавиши и гарнитура работают через MPRIS2, если их маршрутизирует рабочий стол. Сочетания для фонового управления назначаются в настройках рабочего стола. Например, с установленным `playerctl` можно назначить `playerctl --player=music_cli play-pause`, `next` и `previous`. При отсутствии пользовательской шины D-Bus воспроизведение и клавиши внутри терминала продолжают работать. Терминалы с протоколом клавиатуры Kitty также могут передавать медиаклавиши напрямую.
- **macOS.** Медиаклавиши доступны внутри терминала, если он передаёт их плееру, например через клавиатурный протокол Kitty. Discord Rich Presence работает через локальный сокет настольного Discord.

| Поле в `config.json` | По умолчанию |
|---|---|
| `global_hotkeys_enabled` | `true` |
| `hotkey_play_pause` | `Ctrl+Alt+Space` |
| `hotkey_next` | `Ctrl+Alt+Right` |
| `hotkey_previous` | `Ctrl+Alt+Left` |
| `tray_enabled` | `true` (Windows) |

Поддерживаются модификаторы `Ctrl`, `Alt`, `Shift`, `Super` (`Win`) и клавиши `Space`, `Left`, `Right`, `Up`, `Down`, `A`–`Z`, `0`–`9`, `F1`–`F12`, `MediaPlayPause`, `MediaNext`, `MediaPrev`. Часть сочетаний может быть зарезервирована Windows или занята другим приложением.

Перемотка доступна для локальных файлов и потоков YouTube Music, когда источник поддерживает переход по позиции. У эфира радио перемотка отключена.

## Участники

- [@obezglavlen](https://github.com/obezglavlen) подготовил первую версию поддержки macOS. [PR #12](https://github.com/noobsera13-hash/music-cli/pull/12)
- [@mijock](https://github.com/mijock) предложил исправление для YouTube Music, когда новый поток сразу возвращает HTTP 403. [PR #15](https://github.com/noobsera13-hash/music-cli/pull/15)
- [@vrtxm](https://github.com/vrtxm) и [@scitchy](https://github.com/scitchy) поделились пользовательскими форками и идеями для Яндекс Музыки и SoundCloud.
- [@Namilsk](https://github.com/Namilsk) помог с пакетом Arch Linux. Спасибо ему и сообществу Telegram за тестирование, обратную связь и идеи для новых платформ. [PR #1](https://github.com/noobsera13-hash/music-cli/pull/1)
