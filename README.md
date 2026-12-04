# music-cli

Быстрый портативный Hi-Res аудиоплеер для терминала (Windows и Linux) на Rust (`ratatui` + `symphonia` + `cpal` / `wasapi` + `rustfft`).

![music-cli demo](assets/demo.gif)

[Как настроить внешний вид как на видео](docs/APPEARANCE.md)

## Установка одной командой

### Linux (x86_64)

```sh
curl -fsSL https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.sh | sh
```

Проверь `command -v music` в своей оболочке. Если имя занято другой программой, алиасом или функцией, передай установщику `sh -s -- --name music-cli` вместо `sh`. Алиасы и функции интерактивной оболочки могут быть недоступны дочернему `sh`.

### Arch Linux (x86_64, pacman) (починил многое https://github.com/Namilsk)

Скачай пакет `music-cli-0.3.1-1-x86_64.pkg.tar.zst` и установи его через `pacman`. [Пакет из релиза v0.3.1](https://github.com/noobsera13-hash/music-cli/releases/download/v0.3.1/music-cli-0.3.1-1-x86_64.pkg.tar.zst)

```sh
sudo pacman -U ./music-cli-0.3.1-1-x86_64.pkg.tar.zst
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.ps1 | iex
```

### Windows (CMD / Командная строка)

```cmd
powershell -NoProfile -ExecutionPolicy Bypass -Command "irm https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.ps1 | iex"
```

Если `music` уже занят, установщик предложит `music-cli`. Для явного выбора имени скачай скрипт и запусти его с параметром `-CommandName`.

```powershell
irm https://raw.githubusercontent.com/noobsera13-hash/music-cli/main/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -CommandName music-cli
```

Для обновления закрой плеер и запусти тот же установщик с тем же именем. Установщики скачивают готовый бинарник, проверяют SHA-256 по `SHA256SUMS`, когда файл есть в релизе, и проверяют запуск. Если команда ещё не видна, используй полный путь из вывода установщика. На Windows открой новое окно терминала для обновления PATH. На Linux выполни в своей оболочке `export PATH="$HOME/.local/bin:$PATH"; hash -r` для bash/zsh.

После установки открывай любой терминал и пиши:

```sh
music
```

- `music` восстанавливает выбранную папку, вкладку и вид. При первом запуске плеер подхватывает музыку из текущей папки.
- Можно передать папку явно: `music ~/Music` (Linux) или `music "D:\Music"` (Windows).
- `F1` «все треки» показывает музыку из всех папок библиотеки без дублей. Из копий выбирается та, что ближе к корню библиотеки.
- `F4` «плейлисты» открывает папки со всеми их треками. Раскладывай музыку по папкам в файловом менеджере.
- `F5` или «Играть папку» запускает открытую папку вместе с подпапками. `Backspace`, `..` и клик по пути ведут назад. Файлы `.m3u` и `.m3u8` открываются в режиме чтения.

### Кэш и удаление

- `music --cache-info` показывает пути и размеры данных, настроек, кэшей и скачанных треков.
- `music --clear-cache` очищает индекс библиотеки и кэш текстов песен. Закрой другие экземпляры плеера перед очисткой, иначе они могут снова записать кэш.
- Windows: `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall`. Для команды с другим именем добавь `-CommandName music-cli`.
- Linux: `sh install.sh --uninstall`. Для команды с другим именем добавь `--name music-cli`.
- Arch: `sudo pacman -Rns music-cli` удаляет пакет.

При удалении через установщик настройки, кэш и сохранённая сессия сохраняются. Чтобы удалить и их, добавь `-PurgeData` на Windows или `--purge-data` на Linux. Локальная библиотека и скачанные треки остаются на диске.

### Сборка из исходников на Linux

Установщики используют готовые релизы. Ручная сборка и сборка через Arch PKGBUILD могут занять несколько гигабайт из-за Rust, зависимостей Cargo и каталога `target`. Для установки без сборки используй бинарник с GitHub Releases или готовый пакет Arch.

Нужны `rust` (`cargo`), `pkg-config` и заголовочные файлы ALSA:
- Debian / Ubuntu: `sudo apt install libasound2-dev pkg-config`
- Fedora: `sudo dnf install alsa-lib-devel pkgconf-pkg-config`
- Arch: `sudo pacman -S alsa-lib pkgconf`

```sh
cargo build --release --locked
cp target/release/term-player ~/.local/bin/music
```

## Возможности

- **Hi-Res локальный звук из коробки (один бинарник):** FLAC, WAV, ALAC, MP3, OGG, Opus, AAC/M4A, sinc-ресемплинг (`rubato`), на Linux вывод через ALSA / PipeWire / PulseAudio (F32/F64/I32/I16/U16), на Windows — WASAPI Shared + событийный **WASAPI Exclusive** с выбором ЦАП (`O`).
- **Обложки и визуализация:** `ASCII` (цветные символы), `Pixel` (`▀`) и `HD` (графика Kitty, Sixel или iTerm2 с переходом на Pixel, если терминал её не поддерживает). Режимы `диск` / `3d ось` / `статика` (`V`), анимация сборки частицами, FFT-визуализатор (Вокруг обложки → Столбики → Выкл, клавиша `E`). В режимах «статика» и «3d ось» спектр обрамляет обложку сплошными полосами с градиентом.
- **Вид плеера (`Tab` / `F`):** Split → Обложка + караоке → Обложка | текст → Чистая обложка → Split. Караоке поддерживает подсветку активного слова (`.lrc`, встроенные теги, автопоиск `lrclib.net` + кэш).
- **Стриминг:**
  - **YouTube Music (`2`):** полноэкранный каталог с обложками, поиск треков и альбомов, кнопка **«Моя волна»** с автопродолжением, быстрый запуск, стрим с перемоткой (HTTP Range + LRU), скачивание трека (`D`), установка `yt-dlp` с проверкой SHA-256 (`I`), вход в аккаунт через Настройки (`O` — импорт cookies из браузера / `cookies.txt` или OAuth по коду) и управление коллекциями (`F5`). Для чтения cookies из браузера сначала выбери профиль и подтверди доступ.
  - **Интернет-радио (`3`):** 21 кураторская станция (включая Radio Paradise FLAC, SomaFM, Nightride FM, Radio Record) + поиск по `radio-browser.info`, ICY-метаданные, избранное (`B`).

## Основные клавиши

| Клавиша | Действие |
|---|---|
| `Space` | Пауза / Пуск |
| `←` / `→` | Перемотка −10с / +10с |
| `N` / `P` | Следующий / Предыдущий трек |
| `Tab` / `F` | Сменить вид плеера · `Esc` возвращает в Split или в каталог YouTube Music |
| `V` / `G` / `E` | Режим обложки / ASCII → Pixel → HD / визуализатор |
| `H` / `Р` | Показать или скрыть руки в Zen с обложкой по центру |
| `1` / `2` / `3` | Локальные / YouTube Music / Радио |
| `/` | Поиск · `S` / `Shift+S` — сортировка · `Z` / `R` — `⇄` / `↻` |
| `O` | Настройки (смена папки `C`, выбор ЦАП, WASAPI Shared/Exclusive `M`) |
| `?` / `Q` | Справка / Выход |
