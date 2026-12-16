# Расширения Velo

`.velo` — ZIP (Store или Deflate) с файлами в корне, без внешней папки. [Готовый пример](examples/focus.velo) · [Исходники](examples/focus).

## Профиль Windows

Создайте `manifest.json` в UTF-8 и непустой `main.rs` (для профиля достаточно комментария). Пример:

```json
{"id":"focus","name":"Фокус","version":"1.0","desktop":{"hide":true,"tasks":false,"dark":true,"glass":false}}
```

| Ключ `desktop` | Что означает `true` |
|---|---|
| `hide` | Автоматически скрывать панель задач |
| `left` | Значки слева (Windows 11) |
| `tasks` | Показывать кнопку представления задач |
| `dark` | Тёмный режим оболочки |
| `glass` | Разрешить эффекты прозрачности |

Пропущенные параметры не предлагаются. Установка и запуск модуля сами по себе не меняют Windows. Кнопка **Профиль** показывает рекомендации, каждое изменение подтверждается отдельным нажатием. Откат доступен и после удаления пакета.

Из каталога `examples/focus` в PowerShell:

```powershell
Compress-Archive -Path manifest.json,main.rs -DestinationPath focus.zip
Rename-Item focus.zip focus.velo
```

Загрузите файл через **Настроить Windows → Расширения**. Пакет с тем же ID не перезаписывается. Удаление из библиотеки удаляет копию и индивидуальные настройки из `%LOCALAPPDATA%\Velo\extensions`.

## Вычислительные модули

Для кнопки **Запуск** добавьте `main.wasm` (до 512 КиБ). Velo не компилирует исходники на машине пользователя. Пример `main.rs`:

```rust
#[link(wasm_import_module = "velo")]
extern "C" { fn get(index: i32, offset: i32) -> i32; }

#[no_mangle]
pub extern "C" fn velo_run() -> i32 {
    unsafe { get(0, 0).saturating_mul(2) }
}
```

```json
{"id":"double","name":"Удвоение","version":"1","settings":[{"key":"number","type":"integer","default":21}]}
```

```powershell
rustup target add wasm32-unknown-unknown
rustc --edition=2021 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=z -C strip=symbols main.rs -o main.wasm
Compress-Archive -Path manifest.json,main.rs,main.wasm -DestinationPath double.zip
Rename-Item double.zip double.velo
```

Ожидаемый результат на карточке: `42`. При следующем запуске создаётся новый экземпляр. Автозапуск включается в настройках модуля. Нет WASI, доступа к Windows, файлам или сети. Бюджет: 500 000 единиц топлива wasmi и 4 МиБ линейной памяти.

- `velo.get(index, offset) -> i32`: индекс в `settings` с нуля. Для `boolean` — 0/1, для `integer` — i32, для `string` — байт UTF-8 по смещению либо −1 за пределами строки.
- `velo.put(code: i32)` добавляет символ Unicode к тексту результата (около 2 КиБ). Если текста нет, показывается число из `velo_run`.
- Настройки сохраняются в `.json`, флаги — в `.options`. После изменения запустите модуль снова.

## Ограничения

До 128 записей, архив и распакованные данные — до 8 МиБ каждый. Манифест до 64 КиБ. ID и ключи: 1–64 символа `A-Z a-z 0-9 _ -`. До 64 уникальных настроек, строки до 4096 байт. Допускаются `hooks.rs`, `settings.rs`, `lib/*.rs`. Исходные файлы не исполняются. Поля `architecture`, `include`, `exclude`, `compilerOptions` — только метаданные. Структурная проверка не удостоверяет автора пакета.

## Дополнения Velo 0.2

Манифест принимает `author`, `description`, `category` (строки) и `minBuild` (номер сборки Windows). Если сборка слишком старая, установленный пакет отображается с предупреждением; профиль и выполнение недоступны. Поиск учитывает автора и категорию. Конфликты булевых рекомендаций с включёнными профилями отмечены на карточках; выбор остаётся за пользователем.

Примеры дополнительных полей массива `settings`:

```json
[
  {"key":"scale","type":"slider","min":10,"max":100,"default":50,"title":"Размер","description":"В процентах"},
  {"key":"tone","type":"color","default":"#4cc2ff"},
  {"key":"mode","type":"select","options":["Compact","Normal"],"default":"Normal"}
]
```

`slider` — целое i32, `min < max`. `color` — строка `#RRGGBB`. `select` — одно из максимум 64 строковых значений. Для WASM действуют те же правила, что для чисел и строк. Эти поля передаются модулю и сами не изменяют Windows.

Дополнительные ключи `desktop` (значение `true`):

| Группа | Ключи |
|---|---|
| Панель задач | `seconds` секунды, `badges` счётчики, `monitors` все дисплеи, `animations` анимации, `search` значок поиска, `labels` раздельные кнопки |
| Проводник | `files` расширения, `hidden` скрытые файлы, `computer` этот компьютер, `compact` компактность, `checks` флажки, `thumbs` эскизы, `separate` отдельный процесс, `status` строка состояния, `recent` недавние, `frequent` частые |
| Рабочий стол | `icons` показать значки, `shadow` тени подписей, `selection` прозрачное выделение |
| Оформление | `apps` тёмные приложения, `accent` акцент на панели задач |

Неизвестные ключи отклоняются. В Portable установленные модули лежат в `data/extensions` рядом с программой.
