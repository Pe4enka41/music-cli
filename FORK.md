# Это форк

**Windows-only форк проекта [noobsera13-hash/music-cli](https://github.com/noobsera13-hash/music-cli).**

- Форк: https://github.com/Pe4enka41/music-cli
- Upstream: https://github.com/noobsera13-hash/music-cli
- Поддерживается только **Windows x64 / x86**. Сборки для Linux, macOS, Android и Termux здесь не выпускаются и не поддерживаются — за ними идите в upstream.
- Версия этой сборки: `music-cli 0.4.0+fork.1` (проверить: `music --version`).

## Зачем этот форк

В сети, где провайдер/DPI вмешивается в TLS (например, при работе zapret/winws), оригинальная v0.4.0 не могла подключиться к YouTube: rustls получал `Timeout(Connect)` или сброс соединения, хотя браузер, curl и yt-dlp работали. Из-за этого не открывался каталог YouTube Music, не играли потоки и радио. Форк переводит все HTTPS-запросы на системный TLS Windows (Schannel + системное хранилище сертификатов) и заодно чинит несколько найденных проблем.

## Что изменено относительно upstream (v0.4.0, коммит `2200bde`)

1. **Системный TLS на Windows.**
   Все HTTP-клиенты (`ureq`) создаются через новый модуль `src/core/http.rs` с `TlsProvider::NativeTls` и `RootCerts::PlatformVerifier`. Это касается каталога/поиска YouTube, аудиопотоков `googlevideo.com`, обложек, текстов, радио, SoundCloud, Яндекс Музыки, импорта плейлистов и загрузки yt-dlp.
   В `Cargo.toml` `ureq` для Windows собирается с `native-tls`; сборка вне Windows в этом форке не поддерживается.

2. **Исправлен ложный «yt-dlp устарел или не запускается».**
   Проба `yt-dlp --version` имела таймаут 2 секунды, а официальный самораспаковывающийся `yt-dlp.exe` на Windows стартует ~3,3 секунды (распаковка + антивирус). Таймаут поднят до 15 секунд, а результат пробы (путь, версия, JS runtime) кэшируется на время работы процесса, чтобы не платить 3+ секунды за каждый трек. Настройки теперь показывают `yt-dlp · <версия>`, `JS runtime · node ...`, `yt-dlp-ejs · найден`.

3. **Повтор при сетевом сбое аудиопотока.**
   Если открытие потока YouTube падает с `Network`/`Timeout`, плеер один раз сбрасывает кэш ссылки, получает свежий URL и пробует снова, вместо мгновенной ошибки.

4. **Радио работает там, где отдавали 403.**
   `LiveIcySource` отправляет браузерный `User-Agent` (некоторые станции, например Radio Paradise, блокируют не-браузерные клиенты). Проверено: Radio Paradise FLAC/Ogg и SomaFM играют.

5. **Честный битрейт в библиотеке.**
   Для некоторых AAC/MP4 с пустым ES-дескриптором lofty возвращал фиктивные `Some(4)`/`Some(6)` кбит/с, и в списке было `AAC 6k`. Теперь при подозрительно низком аудиобитрейте берётся битрейт контейнера: отображается `AAC 129k` и т.п. Файлы не перекодируются.

6. **Аккуратные имена скачанных файлов.**
   Имя строится из итоговых тегов и не дублирует исполнителя: было `Rick Astley - Rick Astley - Never Gonna Give You Up…`, стало `Rick Astley - Never Gonna Give You Up [<video id>].m4a`. Теги и обложка по-прежнему записываются в файл.

7. **Windows-only инфраструктура.**
   - CI (`.github/workflows/build.yml`) собирает только Windows x64 и x86 и публикует только Windows-ассеты.
   - Удалён workflow `arch-package.yml`.
   - `install.ps1` указывает на релизы этого форка.
   - README переписан под Windows, добавлено это описание форка.

8. **Маркер сборки.**
   Версия пакета — `0.4.0+fork.1`, поэтому `music --version` отличает форк от официальной v0.4.0.

## Установка

```powershell
irm https://raw.githubusercontent.com/Pe4enka41/music-cli/main/install.ps1 | iex
```

Установщик скачивает `music.exe` (x64) или `music-windows-x86.exe` (x86) из последнего релиза форка, проверяет `SHA256SUMS` и добавляет `%LOCALAPPDATA%\music-cli` в `PATH`.

## Сборка из исходников

Нужны Rust (MSVC) и Visual Studio Build Tools с компонентом «Desktop development with C++»:

```powershell
cargo build --release --locked
# target\release\term-player.exe
```

## Что НЕ менялось

- Аудиотракт: декодирование (symphonia), ресемплинг (rubato), вывод WASAPI, эквалайзер, FFT — без изменений.
- Музыкальные файлы не перекодируются и не изменяются.
- Лицензия — MIT, авторы upstream перечислены в README.
