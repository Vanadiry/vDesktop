//! 壳侧多语言解析

use serde_json::Value;
use std::fs;

const SHELL_LOCALES: &[(&str, &str)] = &[
    ("zh-CN", include_str!("../locales/zh-CN.json")),
    ("en-US", include_str!("../locales/en-US.json")),
];

#[derive(Clone, Copy, Debug)]
pub struct LocaleCatalog {
    pub code: &'static str,
    pub json: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct LocaleConfig {
    pub default: &'static str,
    pub catalogs: &'static [LocaleCatalog],
}

impl Default for LocaleConfig {
    fn default() -> Self {
        Self {
            default: "zh-CN",
            catalogs: &[],
        }
    }
}

#[derive(Clone, Debug)]
pub struct I18n {
    locale: String,
    default_locale: String,
    messages: Vec<(String, Value)>,
}

impl I18n {
    pub fn resolve(config: &LocaleConfig, pref_path: Option<&std::path::Path>, key: &str) -> Self {
        let mut pref = pref_path
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.get(key).and_then(|v| v.as_str()).map(String::from))
            .unwrap_or_else(|| "auto".to_string());
        if pref.is_empty() || pref == "auto" {
            pref = sys_locale::get_locale().unwrap_or_default();
        }
        let locale = normalize(&pref, config);
        let default_locale = normalize(config.default, config);
        let mut messages: Vec<(String, Value)> = Vec::new();
        for (code, json) in SHELL_LOCALES {
            if let Ok(value) = serde_json::from_str::<Value>(json) {
                merge_catalog(&mut messages, normalize(code, config), value);
            }
        }
        for catalog in config.catalogs {
            if let Ok(value) = serde_json::from_str::<Value>(catalog.json) {
                merge_catalog(&mut messages, normalize(catalog.code, config), value);
            }
        }
        Self {
            locale,
            default_locale,
            messages,
        }
    }

    pub fn locale(&self) -> &str {
        &self.locale
    }

    pub fn t(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut text = self
            .lookup(&self.locale, key)
            .or_else(|| self.lookup(&self.default_locale, key))
            .unwrap_or_else(|| key.to_string());
        for (name, value) in args {
            text = text.replace(&format!("{{{name}}}"), value);
        }
        text
    }

    fn lookup(&self, locale: &str, key: &str) -> Option<String> {
        let value = self
            .messages
            .iter()
            .find(|(code, _)| code == locale)
            .map(|(_, value)| value)?;
        let mut cur = value;
        for part in key.split('.') {
            cur = cur.get(part)?;
        }
        cur.as_str().map(String::from)
    }
}

fn merge_catalog(messages: &mut Vec<(String, Value)>, code: String, value: Value) {
    if let Some((_, existing)) = messages.iter_mut().find(|(c, _)| *c == code) {
        merge_value(existing, value);
    } else {
        messages.push((code, value));
    }
}

fn merge_value(base: &mut Value, overlay: Value) {
    match (base, overlay) {
        (Value::Object(base_map), Value::Object(overlay_map)) => {
            for (key, value) in overlay_map {
                match base_map.get_mut(&key) {
                    Some(existing) => merge_value(existing, value),
                    None => {
                        base_map.insert(key, value);
                    }
                }
            }
        }
        (base, overlay) => *base = overlay,
    }
}

fn normalize(tag: &str, config: &LocaleConfig) -> String {
    let tag = tag.trim();
    if tag.is_empty() {
        return default_code(config);
    }
    let cleaned = tag.replace('_', "-");
    let cleaned = cleaned
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    let codes = || {
        SHELL_LOCALES
            .iter()
            .map(|(code, _)| *code)
            .chain(config.catalogs.iter().map(|c| c.code))
    };
    if let Some(code) = codes().find(|code| code.to_lowercase() == cleaned) {
        return code.to_string();
    }
    let base = cleaned.split('-').next().unwrap_or("");
    if let Some(code) = codes().find(|code| {
        let code = code.to_lowercase();
        code == base || code.starts_with(&format!("{base}-"))
    }) {
        return code.to_string();
    }
    default_code(config)
}

fn default_code(config: &LocaleConfig) -> String {
    let default = config.default;
    if SHELL_LOCALES.iter().any(|(code, _)| *code == default)
        || config.catalogs.iter().any(|c| c.code == default)
    {
        default.to_string()
    } else {
        "zh-CN".to_string()
    }
}
