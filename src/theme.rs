//! App themes: built-in palettes plus user themes persisted next to the settings.
//! Data only, no WinAPI — testable on any OS.
use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::path::PathBuf;

pub const MAX_CUSTOM: usize = 32;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub name: String,
    pub bg: String,
    pub surface: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
}

pub fn builtin() -> Vec<Theme> {
    let dark = Theme {
        name: "Dark".into(),
        bg: "#202020".into(),
        surface: "#1c1c1c".into(),
        text: "#ffffff".into(),
        muted: "#9e9e9e".into(),
        accent: "#4cc2ff".into(),
    };
    vec![
        dark,
        Theme {
            name: "Light".into(),
            bg: "#f3f3f3".into(),
            surface: "#fbfbfb".into(),
            text: "#1a1a1a".into(),
            muted: "#5d5d5d".into(),
            accent: "#0067c0".into(),
        },
        Theme {
            name: "Midnight".into(),
            bg: "#0d1117".into(),
            surface: "#161b22".into(),
            text: "#e6edf3".into(),
            muted: "#8b949e".into(),
            accent: "#58a6ff".into(),
        },
    ]
}

pub fn is_builtin(name: &str) -> bool {
    builtin().iter().any(|t| t.name == name)
}

pub fn valid_color(value: &str) -> bool {
    let Some(hex) = value.strip_prefix('#') else {
        return false;
    };
    hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Relative luminance (sRGB), used to pick readable text on accent buttons
/// and the light/dark color-scheme for native form controls.
pub fn light_color(hex: &str) -> bool {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return false;
    }
    let channel = |i: usize| {
        let v = u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0) as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4) > 0.4
}

impl Theme {
    pub fn valid(&self) -> bool {
        let name = self.name.trim();
        !name.is_empty()
            && self.name.chars().count() <= 40
            && !self.name.chars().any(char::is_control)
            && [
                &self.bg,
                &self.surface,
                &self.text,
                &self.muted,
                &self.accent,
            ]
            .iter()
            .all(|c| valid_color(c))
    }

    /// CSS custom properties for the whole UI, injected after the base stylesheet.
    pub fn css(&self) -> String {
        let scheme = if light_color(&self.bg) {
            "light"
        } else {
            "dark"
        };
        let accent_text = if light_color(&self.accent) {
            "#000000"
        } else {
            "#ffffff"
        };
        format!(
            ":root {{ color-scheme: {scheme}; --bg: {}; --surface: {}; --text: {}; \
             --muted: {}; --accent: {}; --accent-text: {accent_text}; }}",
            self.bg, self.surface, self.text, self.muted, self.accent
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Store {
    pub active: String,
    pub custom: Vec<Theme>,
}

impl Default for Store {
    fn default() -> Self {
        Store {
            active: "Dark".into(),
            custom: Vec::new(),
        }
    }
}

impl Store {
    /// Accept only well-formed stores: valid themes, unique names, no builtin
    /// names shadowed, bounded count. Anything else falls back to the default.
    pub fn sanitized(mut self) -> Store {
        let mut seen = std::collections::HashSet::new();
        self.custom
            .retain(|t| t.valid() && !is_builtin(&t.name) && seen.insert(t.name.clone()));
        self.custom.truncate(MAX_CUSTOM);
        if self.find(&self.active).is_none() {
            self.active = "Dark".into();
        }
        self
    }

    pub fn parse(text: &str) -> Option<Store> {
        let store: Store = serde_json::from_str(text).ok()?;
        // Reject invalid input instead of silently dropping themes the user saved.
        if store.custom.len() > MAX_CUSTOM
            || store
                .custom
                .iter()
                .any(|t| !t.valid() || is_builtin(&t.name))
        {
            return None;
        }
        Some(store.sanitized())
    }

    pub fn find(&self, name: &str) -> Option<Theme> {
        builtin()
            .into_iter()
            .chain(self.custom.iter().cloned())
            .find(|t| t.name == name)
    }

    pub fn active(&self) -> Theme {
        self.find(&self.active)
            .unwrap_or_else(|| builtin()[0].clone())
    }
}

#[cfg(windows)]
pub fn path() -> Option<PathBuf> {
    Some(crate::desktop::config()?.with_file_name("theme.v1"))
}

#[cfg(windows)]
pub fn load() -> Store {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|text| Store::parse(&text))
        .unwrap_or_default()
}

#[cfg(windows)]
pub fn save(store: &Store) -> std::io::Result<()> {
    let path = path().ok_or_else(|| std::io::Error::other("Settings folder is unavailable"))?;
    std::fs::create_dir_all(path.parent().unwrap())?;
    std::fs::write(path, serde_json::to_vec(store)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn custom(name: &str) -> Theme {
        Theme {
            name: name.into(),
            bg: "#101418".into(),
            surface: "#161b22".into(),
            text: "#e6edf3".into(),
            muted: "#8b949e".into(),
            accent: "#58a6ff".into(),
        }
    }

    #[test]
    fn colors_are_strict_hex() {
        assert!(valid_color("#000000"));
        assert!(valid_color("#AbC123"));
        assert!(!valid_color("#fff"));
        assert!(!valid_color("red"));
        assert!(!valid_color("#12345g"));
        assert!(!valid_color("#1234567"));
        assert!(!valid_color(""));
    }

    #[test]
    fn theme_validation() {
        assert!(custom("Mine").valid());
        assert!(!Theme {
            name: " ".into(),
            ..custom("x")
        }
        .valid());
        assert!(!Theme {
            name: "a".repeat(41),
            ..custom("x")
        }
        .valid());
        assert!(!Theme {
            bg: "javascript:alert(1)".into(),
            ..custom("x")
        }
        .valid());
        assert!(!Theme {
            name: "bad\nname".into(),
            ..custom("x")
        }
        .valid());
    }

    #[test]
    fn builtins_resolve_and_default() {
        let store = Store::default();
        assert_eq!(store.active().name, "Dark");
        assert!(store.find("Light").is_some());
        assert!(store.find("Nope").is_none());
        assert!(builtin().iter().all(|t| t.valid()));
    }

    #[test]
    fn parse_roundtrip_and_rejection() {
        let store = Store {
            active: "Mine".into(),
            custom: vec![custom("Mine")],
        };
        let text = serde_json::to_string(&store).unwrap();
        let parsed = Store::parse(&text).unwrap();
        assert_eq!(parsed.active().name, "Mine");
        assert!(Store::parse("not json").is_none());
        assert!(Store::parse(r#"{"active":"Dark","custom":[],"extra":1}"#).is_none());
        // Builtin names cannot be shadowed by custom themes.
        let shadow = Store {
            active: "Dark".into(),
            custom: vec![Theme {
                name: "Dark".into(),
                ..custom("x")
            }],
        };
        assert!(Store::parse(&serde_json::to_string(&shadow).unwrap()).is_none());
        // Unknown active theme falls back to Dark.
        let lost = Store::parse(r#"{"active":"Gone","custom":[]}"#).unwrap();
        assert_eq!(lost.active().name, "Dark");
    }

    #[test]
    fn bounded_and_deduplicated() {
        let mut store = Store {
            active: "Dark".into(),
            custom: (0..MAX_CUSTOM + 5)
                .map(|i| custom(&format!("T{i}")))
                .collect(),
        };
        store.custom.push(custom("T0"));
        let store = store.sanitized();
        assert_eq!(store.custom.len(), MAX_CUSTOM);
        assert!(Store::parse(&serde_json::to_string(&store).unwrap()).is_some());
    }

    #[test]
    fn css_uses_scheme_and_contrast() {
        let dark = builtin()[0].clone();
        let css = dark.css();
        assert!(css.contains("color-scheme: dark"));
        assert!(css.contains("--accent: #4cc2ff"));
        assert!(css.contains("--accent-text: #000000"));
        let light = builtin()[1].clone();
        assert!(light.css().contains("color-scheme: light"));
        assert!(light.css().contains("--accent-text: #ffffff"));
        assert!(light_color("#ffffff"));
        assert!(!light_color("#000000"));
    }
}
