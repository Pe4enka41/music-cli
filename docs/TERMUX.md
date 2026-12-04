# music-cli в Termux

Тестовая терминальная версия собирается прямо в Termux из исходников. Для установки приложения с системным уведомлением и управлением с экрана блокировки скачай [Android APK](../README.md#android).

## Установка

В обычной сессии Termux установи инструменты сборки и PulseAudio:

```sh
pkg update
pkg install git rust clang pkg-config coreutils pulseaudio
cd "$HOME"
git clone https://github.com/noobsera13-hash/music-cli.git
cd music-cli
sh scripts/build-termux.sh
```

Скрипт использует Android-цель установленного Rust, например `aarch64-linux-android` на ARM64 или `armv7-linux-androideabi` на 32-битном ARM. Он собирает с `cargo build --release --locked` и устанавливает команду `music` в `$PREFIX/bin` рядом с маркером `music.music-cli.sha256`. Для проверки версии выполни `music --version`.

- Сборка без установки: `sh scripts/build-termux.sh --no-install`.
- Установка под другим именем: `sh scripts/build-termux.sh --name music-cli`.
- Для доступа к папке «Music» во внутреннем хранилище выполни `termux-setup-storage`, выдай разрешение Android и запусти `music "$HOME/storage/music"`. Исходники и `target` держи внутри `$HOME` Termux, где разрешён запуск бинарников.

## Звук и фон

```sh
pulseaudio --start
pactl info
termux-wake-lock
music "$HOME/storage/music"
# После выхода из плеера
termux-wake-unlock
```

CLI передаёт стерео PCM 48 кГц через `pacat` на системный выход PulseAudio. Пакет PulseAudio в Termux по умолчанию использует OpenSL ES. Если на Android 8.0+ с ним тишина, в `$PREFIX/etc/pulse/default.pa` можно отключить `load-module module-sles-sink`, включить `load-module module-aaudio-sink` и перезапустить PulseAudio командами `pulseaudio --kill` и `pulseaudio --start`. [Конфигурация пакета Termux](https://github.com/termux/termux-packages/blob/master/packages/pulseaudio/build.sh)

Оставь сессию Termux открытой. `termux-wake-lock` удерживает процессор активным при выключенном экране. Если Android останавливает Termux, проверь системные ограничения фоновой работы и экономии батареи.

## YouTube Music

Для воспроизведения и скачивания установи `yt-dlp` и поддерживаемый JS runtime в Termux:

```sh
pkg install python python-pip nodejs
python -m pip install -U 'yt-dlp[default]'
yt-dlp --version
```

Плеер найдёт `yt-dlp` и Node.js 22 или новее в `PATH`. Встроенная кнопка установки помощника в Termux подсказывает команду для Python. Данные Chrome и других Android-приложений закрыты их песочницами. Для входа можно использовать импорт уже подготовленного `cookies.txt`.

## Ограничения

- В терминальной версии доступны только общий выход PulseAudio и выбор маршрута средствами Android. CPAL AAudio используется в приложениях с Java-контекстом. Linux MPRIS, Windows WASAPI Exclusive и Discord Rich Presence в обычной сессии Termux недоступны.
- Android может завершить Termux при нехватке памяти или по правилам энергосбережения. Для системных медиакнопок и экрана блокировки есть нативный APK.
- Доступность потоков YouTube Music зависит от трека, сессии и ответа сервиса.
