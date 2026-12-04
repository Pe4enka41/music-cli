# music-cli для Android

Нативный плеер для Android 8.0 (API 26) и новее. Вкладка «Локальные» показывает проиндексированные Android файлы FLAC, MP3, WAV, OGG, Opus, M4A и AAC. Можно фильтровать их по папке, названию, исполнителю и альбому. В YT MUSIC можно искать треки и слушать открытые аудиопотоки. Выбранный список становится очередью. Вкладка «Плеер» показывает обложку, очередь и перемотку, если она доступна для трека.

YouTube Music использует внутренний API YouTube и доступные без входа прямые потоки. Доступность зависит от трека, региона и ответа сервиса. Если YouTube требует вход или отклоняет выдачу потока, плеер показывает ошибку.

## Устройство приложения

- `library/LocalLibraryRepository.kt` читает Android MediaStore и передаёт плееру URI файла, теги и URI обложки альбома.
- `ytm/YtmClient.kt` отправляет запросы через OkHttp. `YtmParser.kt` извлекает результаты и выбирает прямой аудиопоток. Парсер проверяется обычными JVM-тестами без Android-устройства.
- `playback/PlaybackService.kt` держит ExoPlayer и MediaSession. Поток YouTube разрешается при загрузке трека. Очередью можно управлять из приложения, системного уведомления, с экрана блокировки и кнопками гарнитуры.
- `playback/PlayerController.kt` связывает MediaSession с Compose-интерфейсом. Сервис продолжает воспроизведение, когда открыто другое приложение или экран заблокирован.

## Разрешения

- `READ_MEDIA_AUDIO` на Android 13+ или `READ_EXTERNAL_STORAGE` на Android 8–12L разрешает чтение локальной библиотеки. Без него доступна вкладка YT MUSIC.
- `POST_NOTIFICATIONS` запрашивается отдельно на Android 13+. Системные уведомления MediaSession освобождены от этого требования.
- `INTERNET` нужен для YouTube Music и сетевых обложек. `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK` и `WAKE_LOCK` нужны для фонового воспроизведения.

## Локальная сборка

Нужны JDK 17, Gradle 8.11.1 и Android SDK. Укажи каталог SDK в `ANDROID_HOME` или `android/local.properties`, прими лицензии SDK через `sdkmanager --licenses` и установи платформу с инструментами сборки.

```sh
sdkmanager "platforms;android-35" "build-tools;34.0.0"
cd android
gradle testDebugUnitTest assembleRelease
```

Файл для установки появится в `app/build/outputs/apk/release/app-release.apk`. Для установки на подключённое устройство можно выполнить `adb install app/build/outputs/apk/release/app-release.apk`. На Windows используй пути к проекту и SDK без кириллицы, чтобы AAPT2 мог открыть все файлы.

Для постоянной подписи задай `ANDROID_KEYSTORE_PATH`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` и `ANDROID_KEY_PASSWORD`. Если все четыре переменные отсутствуют, сборка подписывается отладочным ключом. Чтобы установить новую версию поверх старой, обе должны быть подписаны одним ключом.

В GitHub Actions для тегов `v*` можно задать секрет `ANDROID_KEYSTORE_BASE64` с файлом ключей в Base64 и три секрета для паролей и псевдонима с теми же именами. Workflow запускает JVM-тесты и добавляет подписанный `music-cli-android.apk` и его SHA-256 в общий релиз.

## Что запланировано дальше

Интернет-радио, синхронные тексты, эквалайзер, Яндекс Музыка и SoundCloud.
