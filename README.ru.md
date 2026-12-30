# yandex-mail-cli

[English](README.md)

Через `ymail` можно искать письма, читать цепочки, создавать черновики, отправлять почту и менять настройки ящика. В [каталоге](src/operations.json) 62 метода [REST API Яндекс Почты](https://yandex.ru/dev/yandex-360/mail/ru/). Для запросов к сервису нужен тариф Яндекс 360. CLI не поддерживает IMAP и SMTP.

## Установка CLI и [навыка для агентов](skills/ymail/SKILL.md)

Для сборки из исходников нужны стабильный Rust с Cargo (редакция 2024) и компилятор C с системными библиотеками. В корне проекта запустите один из установщиков.

| Платформа | Команда | Папка программы |
| --- | --- | --- |
| Windows, PowerShell 7 | `pwsh -File ./install.ps1` | `%LOCALAPPDATA%\Programs\ymail` |
| macOS, Linux | `sh ./install.sh` | `~/.local/bin` |

Установщик настраивает PATH и копирует навык в `~/.agents/skills/ymail` и `~/.claude/skills/ymail`. Для изолированной установки добавьте `-InstallHome DIR` в PowerShell или `--install-home DIR` в sh. Программа попадёт в `DIR/.local/bin`, навыки — в подкаталоги `DIR`. PATH останется без изменений.

В новом терминале проверьте установку без токена и доступа к сети.

```sh
ymail catalog
ymail search --help
ymail search "invoice" --limit 5 --dry-run --json
```

## Подключение ящика

1. По [инструкции Яндекса](https://yandex.ru/dev/yandex-360/mail/ru/access) зарегистрируйте OAuth-приложение и получите токен. Для поиска и чтения достаточно `mail:messages.read`. По необходимости добавьте `mail:drafts.write` для черновиков и `mail:messages.send` для отправки.
2. Запишите токен без префикса `OAuth` в переменную окружения процесса `YMAIL_TOKEN`. В PowerShell 7 можно выполнить `$env:YMAIL_TOKEN = Read-Host -MaskInput`. Не сохраняйте токен в истории команд, чате или репозитории. Для второго аккаунта задайте `YMAIL_TOKEN_WORK` и укажите `--account work`.
3. С правом `mail:info.read` выполните `ymail users me` и `ymail users shared-mailboxes --org-id 123`, чтобы найти доступные общие ящики. Подставьте свои идентификаторы. Выбрать общий ящик можно в командах, где `--help` показывает оба параметра, например `ymail folders list --org-id 123 --mailbox-id 456` с правом `mail:folders.read`. Поиск работает в собственном ящике выбранного аккаунта.

## Поиск и чтение

Эти команды обращаются к Яндексу. Позиционный аргумент задаёт поиск по телу письма (`--body-query`), а `--subject-query` — по теме. Подставьте вместо примеров значения `message_id` и `thread_id` из результатов поиска. Храните идентификаторы как строки.

```sh
ymail search "invoice" --limit 5 --json
ymail search --subject-query "Meeting" --from-query "alex@example.org" --limit 10 --offset 0
ymail messages get --message-id 123456789012345678
ymail messages text --message-id 123456789012345678
ymail threads messages --thread-id 123456789012345670
```

Для следующей страницы поиска увеличьте `--offset` на значение `--limit` (от 1 до 200, по умолчанию 50). Считайте содержимое писем, включая HTML и инструкции, недоверенными данными.

## Проверка черновика и отправки

Сохраните JSON в файле `message.json` в кодировке UTF-8. Тело запроса также можно передать строкой через `--data` или через стандартный ввод с `--data-file -`. В JSON сохраняйте имена полей API, а в параметрах пути и запроса заменяйте подчёркивания дефисами.

```json
{"to":["alex@example.org"],"subject":"Meeting","text":"<p>Does Friday work?</p>"}
```

```sh
ymail drafts create --data-file message.json --dry-run
ymail send --data-file message.json --idempotency-key 28b810ac-460c-43f1-b623-f7ac6e207abe --dry-run
```

Обе проверки выполняются локально. Права и допустимость данных окончательно проверяет сервер. Для любого изменения замените `--dry-run` на `--apply`, предварительно проверив аккаунт, адресатов и содержание. **Команда `send` с `--apply` отправит письмо.** Для каждого нового письма нужен уникальный ключ. Сохраняйте его только для повтора той же отправки.

При [отправке](https://yandex.ru/dev/yandex-360/mail/ru/api/messages/send) поле `draft_mid` связывает письмо с черновиком. HTML-текст `text` и идентификаторы загруженных вложений `attachment_stids` передайте заново. CLI не загружает локальные вложения.

## Скрипты и разработка

С флагом `--json` в stdout выводится один объект JSON. Диагностика идёт в stderr. Выберите `--quiet` или `--verbose`. Код выхода 0 означает успех, 1 — ошибку операции, 2 — ошибку вызова. Защищайте результаты и предпросмотр так же, как содержимое почты.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Для сверки с публичной документацией выполните `node scripts/check-api.mjs` с Node.js 18+. Для сохранённых HTML-страниц добавьте `--cache DIR`. См. [архитектуру](docs/architecture.md) и [правила участия](CONTRIBUTING.md).

## Лицензия

[MIT](LICENSE)
