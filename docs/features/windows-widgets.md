# Windows Widgets и MSIX

## Реализация

Vaultix содержит Win32 Windows App SDK provider, реализующий IWidgetProvider как out-of-process COM server. Он регистрируется в MSIX через com:ExeServer и uap3:AppExtension с именем com.microsoft.windows.widgets.

Приложение и provider обмениваются только статусом через локальный Windows named pipe:

- Имя канала: \\.\pipe\Vaultix.WidgetProvider.Status.v1.
- Provider создаёт канал с PipeOptions.CurrentUserOnly.
- Rust backend отправляет только version и одно из трёх состояний: locked, unlocked, unavailable.
- Сообщение ограничено 128 байтами; provider принимает только версию протокола 1 и фиксированный allowlist состояний.
- Provider не читает SQLite, DEK, мастер-пароль, DTO записей или содержимое записей.
- Backend повторяет публикацию каждые две секунды, поэтому не зависит от порядка запуска приложения и Windows Widgets Host.
- Если provider не получает свежий статус в течение шести секунд, он заменяет старое состояние на «Состояние недоступно». Это не позволяет показывать устаревшее «разблокировано» после аварийного завершения приложения.

Статус «разблокировано» может быть виден в Windows Widgets Board. Виджет никогда не показывает логины, пароли, заметки, названия записей или иные пользовательские данные. Не используйте этот статус как доказательство аутентификации для других операций: это только UI-сигнал.

## Сборка

Сначала соберите обычное приложение Tauri. Существующие MSI/NSIS установщики остаются отдельным путём поставки:

~~~powershell
npm ci
npm run tauri:build
~~~

Создайте сертификат подписи для локального тестирования (для публикации используйте доверенный сертификат издателя):

~~~powershell
$certificate = New-SelfSignedCertificate -Type Custom -Subject "CN=Vaultix Development" -KeyUsage DigitalSignature -CertStoreLocation "Cert:\CurrentUser\My" -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
New-Item -ItemType Directory -Path artifacts -Force | Out-Null
$password = Read-Host "Пароль PFX" -AsSecureString
Export-PfxCertificate -Cert $certificate -FilePath "artifacts/vaultix-dev.pfx" -Password $password
Export-Certificate -Cert $certificate -FilePath "artifacts/vaultix-dev.cer" | Out-Null
Import-Certificate -FilePath "artifacts/vaultix-dev.cer" -CertStoreLocation "Cert:\CurrentUser\TrustedPeople" | Out-Null
~~~

Соберите и подпишите MSIX:

~~~powershell
$password = Read-Host "Пароль PFX" -AsSecureString
.\scripts\package-windows-msix.ps1 -CertificatePath ".\artifacts\vaultix-dev.pfx" -CertificatePassword $password -Install
~~~

Скрипт собирает self-contained provider для win-x64, добавляет основной Tauri executable, логотипы и manifest, упаковывает через Windows SDK MakeAppx и подписывает через SignTool. MSIX будет создан в artifacts/windows-msix/Vaultix_x64.msix.

## Проверка на Windows 11

1. Убедитесь, что на устройстве доступна Windows Widgets Board и включён Developer Mode для тестового sideload.
2. Установите пакет через параметр -Install или командой Add-AppxPackage -Path .\artifacts\windows-msix\Vaultix_x64.msix.
3. Откройте Widgets Board и найдите Vaultix в каталоге доступных виджетов.
4. Закрепите виджет. При закрытом Vault он должен показывать «Хранилище заблокировано».
5. Разблокируйте Vault и дождитесь обновления статуса на «Хранилище разблокировано».
6. Заблокируйте Vault или дождитесь auto-lock и проверьте обратное обновление.
7. Закройте приложение полностью: виджет должен получить последнее состояние locked; если provider не получает свежие сообщения шесть секунд, он показывает «Состояние недоступно».
8. Перезапустите Windows Widgets host или систему и проверьте восстановление закреплённого экземпляра.

Фактическое появление виджета и корректность COM-активации необходимо проверить на Windows 11 с установленным Widgets Board. GitHub CI проверяет компиляцию provider и основной frontend/backend, но не заменяет системный тест Widgets host.

## Важные ограничения

- Пакет на этом этапе собирается для Windows x64.
- MSIX требует подписи. Тестовый сертификат подходит только для локальной проверки; для распространения нужен сертификат издателя, а его Publisher должен совпадать с Identity Publisher в manifest.
- Обычные Tauri MSI/NSIS сборки не удаляются и не заменяются.
- Named pipe ограничен текущим Windows-пользователем и передаёт только три статуса. Он не является каналом передачи секретов.
- Виджет не предоставляет кнопок копирования и не передаёт секреты через Adaptive Card.
