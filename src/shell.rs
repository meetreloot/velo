//! Only explicit UI actions can change the current user's shell preferences.
use std::{fs, io, path::PathBuf};
use serde_json::{json, Value};
use windows_sys::Win32::UI::{
    Shell::{SHAppBarMessage, APPBARDATA, ABM_GETSTATE, ABM_SETSTATE},
    WindowsAndMessaging::{FindWindowW, HWND_BROADCAST, WM_SETTINGCHANGE},
};
use winreg::{enums::*, RegKey};

const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const THEME: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const HIDE: u32 = 1;

pub fn build() -> u32 {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|key| key.get_value::<String, _>("CurrentBuildNumber"))
        .ok().and_then(|s| s.parse().ok()).unwrap_or(0)
}

fn taskbar(change: Option<bool>) -> io::Result<bool> {
    // The shell receives an initialized APPBARDATA; preserve unrelated state bits.
    unsafe {
        let mut data: APPBARDATA = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
        let class: Vec<u16> = "Shell_TrayWnd".encode_utf16().chain([0]).collect();
        data.hWnd = FindWindowW(class.as_ptr(), std::ptr::null());
        if data.hWnd.is_null() { return Err(io::Error::other("Панель задач не найдена")); }
        let state = SHAppBarMessage(ABM_GETSTATE, &mut data) as u32;
        if let Some(on) = change {
            data.lParam = ((state & !HIDE) | u32::from(on)) as isize;
            if SHAppBarMessage(ABM_SETSTATE, &mut data) == 0 {
                return Err(io::Error::other("Windows отклонила изменение панели задач"));
            }
        }
        Ok(state & HIDE != 0)
    }
}

struct Preference {
    id: &'static str,
    key: &'static str,
    value: &'static str,
    off: u32,
    on: u32,
    default: u32,
    build: u32,
    group: &'static str,
    title: &'static str,
    hint: &'static str,
}

const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
const SEARCH: &str = r"Software\Microsoft\Windows\CurrentVersion\Search";
const PREFS: &[Preference] = &[
    Preference { id: "hide", key: ADVANCED, value: "", off: 0, on: 1, default: 0, build: 0,
        group: "Панель задач", title: "Автоматически скрывать", hint: "Показывать при наведении на край экрана." },
    Preference { id: "left", key: ADVANCED, value: "TaskbarAl", off: 1, on: 0, default: 1, build: 22000,
        group: "Панель задач", title: "Значки слева", hint: "Отключите для выравнивания по центру." },
    Preference { id: "tasks", key: ADVANCED, value: "ShowTaskViewButton", off: 0, on: 1, default: 1, build: 0,
        group: "Панель задач", title: "Представление задач", hint: "Кнопка переключения рабочих столов." },
    Preference { id: "seconds", key: ADVANCED, value: "ShowSecondsInSystemClock", off: 0, on: 1, default: 0, build: 0,
        group: "Панель задач", title: "Секунды в часах", hint: "Windows 10 и обновлённые версии Windows 11 22H2+." },
    Preference { id: "badges", key: ADVANCED, value: "TaskbarBadges", off: 0, on: 1, default: 1, build: 0,
        group: "Панель задач", title: "Счётчики уведомлений", hint: "Показывать значки событий на кнопках программ." },
    Preference { id: "monitors", key: ADVANCED, value: "MMTaskbarEnabled", off: 0, on: 1, default: 1, build: 0,
        group: "Панель задач", title: "Все мониторы", hint: "Отображать панель задач на дополнительных экранах." },
    Preference { id: "animations", key: ADVANCED, value: "TaskbarAnimations", off: 0, on: 1, default: 1, build: 0,
        group: "Панель задач", title: "Анимации", hint: "Анимация элементов панели задач." },
    Preference { id: "search", key: SEARCH, value: "SearchboxTaskbarMode", off: 0, on: 1, default: 1, build: 0,
        group: "Панель задач", title: "Кнопка поиска", hint: "Вкл. — значок, выкл. — скрыть. Откат возвращает и режим поля поиска." },
    Preference { id: "labels", key: ADVANCED, value: "TaskbarGlomLevel", off: 0, on: 2, default: 0, build: 0,
        group: "Панель задач", title: "Не объединять кнопки", hint: "Раздельные кнопки с подписями на поддерживаемых сборках." },
    Preference { id: "files", key: ADVANCED, value: "HideFileExt", off: 1, on: 0, default: 1, build: 0,
        group: "Проводник", title: "Расширения файлов", hint: "Показывать расширения известных типов файлов." },
    Preference { id: "hidden", key: ADVANCED, value: "Hidden", off: 2, on: 1, default: 2, build: 0,
        group: "Проводник", title: "Скрытые файлы", hint: "Не затрагивает защищённые файлы ОС." },
    Preference { id: "computer", key: ADVANCED, value: "LaunchTo", off: 2, on: 1, default: 2, build: 0,
        group: "Проводник", title: "Этот компьютер", hint: "Открывать вместо домашней страницы." },
    Preference { id: "compact", key: ADVANCED, value: "UseCompactMode", off: 0, on: 1, default: 0, build: 22000,
        group: "Проводник", title: "Компактный режим", hint: "Уменьшить интервалы между элементами." },
    Preference { id: "checks", key: ADVANCED, value: "AutoCheckSelect", off: 0, on: 1, default: 0, build: 0,
        group: "Проводник", title: "Флажки выбора", hint: "Выбирать несколько файлов мышью." },
    Preference { id: "thumbs", key: ADVANCED, value: "IconsOnly", off: 1, on: 0, default: 0, build: 0,
        group: "Проводник", title: "Миниатюры файлов", hint: "Показывать эскизы вместо значков." },
    Preference { id: "separate", key: ADVANCED, value: "SeparateProcess", off: 0, on: 1, default: 0, build: 0,
        group: "Проводник", title: "Отдельный процесс", hint: "Может увеличить потребление памяти." },
    Preference { id: "status", key: ADVANCED, value: "ShowStatusBar", off: 0, on: 1, default: 1, build: 0,
        group: "Проводник", title: "Строка состояния", hint: "Информация о выбранных объектах." },
    Preference { id: "recent", key: EXPLORER, value: "ShowRecent", off: 0, on: 1, default: 1, build: 0,
        group: "Проводник", title: "Недавние файлы", hint: "Показывать на домашней странице." },
    Preference { id: "frequent", key: EXPLORER, value: "ShowFrequent", off: 0, on: 1, default: 1, build: 0,
        group: "Проводник", title: "Частые папки", hint: "Показывать в быстром доступе." },
    Preference { id: "icons", key: ADVANCED, value: "HideIcons", off: 1, on: 0, default: 0, build: 0,
        group: "Рабочий стол", title: "Значки рабочего стола", hint: "Скрытие не удаляет файлы." },
    Preference { id: "shadow", key: ADVANCED, value: "ListviewShadow", off: 0, on: 1, default: 1, build: 0,
        group: "Рабочий стол", title: "Тени подписей", hint: "Тени под названиями значков." },
    Preference { id: "selection", key: ADVANCED, value: "ListviewAlphaSelect", off: 0, on: 1, default: 1, build: 0,
        group: "Рабочий стол", title: "Прозрачная рамка выделения", hint: "Полупрозрачный прямоугольник при выделении." },
    Preference { id: "dark", key: THEME, value: "SystemUsesLightTheme", off: 1, on: 0, default: 1, build: 0,
        group: "Оформление", title: "Тёмная оболочка", hint: "Панель задач и меню «Пуск»." },
    Preference { id: "apps", key: THEME, value: "AppsUseLightTheme", off: 1, on: 0, default: 1, build: 0,
        group: "Оформление", title: "Тёмные приложения", hint: "Для программ, следующих теме Windows." },
    Preference { id: "glass", key: THEME, value: "EnableTransparency", off: 0, on: 1, default: 1, build: 0,
        group: "Оформление", title: "Прозрачность", hint: "Эффекты прозрачности Windows." },
    Preference { id: "accent", key: THEME, value: "ColorPrevalence", off: 0, on: 1, default: 0, build: 0,
        group: "Оформление", title: "Акцентный цвет", hint: "Панель задач и «Пуск» в тёмном режиме." },
];

pub fn known(id: &str) -> bool { PREFS.iter().any(|p| p.id == id) }

impl Preference {
    fn valid(&self, n: u32) -> bool {
        n == self.on || n == self.off || match self.id {
            "search" => n <= 3, "labels" => n == 1, "computer" => matches!(n, 3 | 4), _ => false,
        }
    }

    fn read(&self) -> io::Result<Option<u32>> {
        if self.id == "hide" { return Ok(Some(u32::from(taskbar(None)?))); }
        match RegKey::predef(HKEY_CURRENT_USER).open_subkey(self.key)
            .and_then(|k| k.get_value(self.value)) {
            Ok(n) if self.valid(n) => Ok(Some(n)),
            Ok(_) => Err(io::Error::other("Нестандартное значение параметра")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn write(&self, raw: Option<u32>) -> io::Result<()> {
        if self.id == "hide" {
            taskbar(Some(raw == Some(1)))?;
        } else {
            let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(self.key)?;
            match raw {
                Some(n) => key.set_value(self.value, &n)?,
                None => match key.delete_value(self.value) {
                    Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                    other => other?,
                },
            }
            // Synchronous broadcast with a bounded wait: lParam is a UTF-16 string.
            let section = if self.key == THEME { "ImmersiveColorSet" } else { self.key };
            let wide: Vec<u16> = section.encode_utf16().chain([0]).collect();
            unsafe {
                use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, SMTO_ABORTIFHUNG};
                SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, wide.as_ptr() as isize,
                    SMTO_ABORTIFHUNG, 100, std::ptr::null_mut());
            }
        }
        if self.read()? != raw { return Err(io::Error::other("Изменение не подтверждено Windows")); }
        Ok(())
    }

    fn backup(&self) -> io::Result<PathBuf> {
        if let Some(root) = crate::desktop::portable() {
            let mut id = 14695981039346656037u64;
            for field in ["COMPUTERNAME", "USERDOMAIN", "USERNAME"] {
                let value = std::env::var(field).map_err(|_| io::Error::other("Нет данных пользователя"))?;
                for byte in value.bytes().chain([0]) {
                    id = (id ^ u64::from(byte)).wrapping_mul(1099511628211);
                }
            }
            return Ok(root.join("backups").join(format!("{id:016x}")).join(format!("shell-{}.json", self.id)));
        }
        Ok(crate::desktop::config().ok_or_else(|| io::Error::other("Нет LOCALAPPDATA"))?
            .with_file_name(format!("shell-{}.json", self.id)))
    }

    fn apply(&self, action: &str) -> io::Result<()> {
        let path = self.backup()?;
        let before = self.read()?;
        if action == "restore" {
            let original: Option<u32> = serde_json::from_slice(&fs::read(&path)?)?;
            if original.is_some_and(|n| !self.valid(n)) || (self.id == "hide" && original.is_none()) {
                return Err(io::Error::other("Некорректная резервная копия"));
            }
            self.write(original)?;
            return fs::remove_file(path);
        }
        if !matches!(action, "on" | "off") { return Err(io::Error::other("Неизвестное действие")); }
        if !path.try_exists()? {
            let dir = path.parent().unwrap();
            fs::create_dir_all(dir)?;
            let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer(&mut tmp, &before)?;
            tmp.persist_noclobber(&path).map_err(|e| e.error)?;
        }
        self.write(Some(if action == "on" { self.on } else { self.off }))
    }
}

pub fn handle(command: &str) -> Value {
    let version = build();
    let mut result = json!({});
    for pref in PREFS {
        if version < pref.build || (matches!(pref.id, "seconds" | "labels") && (22000..22621).contains(&version)) { continue; }
        if command == "restore" && pref.backup().is_ok_and(|p| p.is_file()) {
            if let Err(e) = pref.apply("restore") { result["error"] = json!(e.to_string()); }
        }
        if let Some((id, action)) = command.split_once(':') {
            if id == pref.id {
                if let Err(err) = pref.apply(action) { result["error"] = json!(err.to_string()); }
            }
        }
        result[pref.id] = match pref.read() {
            Ok(raw) => json!({"on": raw.unwrap_or(pref.default) == pref.on,
                "backup": pref.backup().is_ok_and(|p| p.is_file())}),
            Err(err) => json!({"error": err.to_string()}),
        };
        result[pref.id]["group"] = json!(pref.group);
        result[pref.id]["title"] = json!(pref.title);
        result[pref.id]["hint"] = json!(pref.hint);
    }
    result["order"] = json!(PREFS.iter().map(|p| p.id).collect::<Vec<_>>());
    result
}

#[test]
fn names_and_defaults() {
    let mut keys = std::collections::HashSet::new();
    for pref in PREFS {
        assert!(keys.insert(pref.id));
        assert_ne!(pref.on, pref.off);
        assert!(pref.valid(pref.default));
        assert!(!pref.valid(99));
    }
}
