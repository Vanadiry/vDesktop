//! 壳侧多语言解析

use serde_json::Value;

const SHELL_LOCALES: &[(&str, &str)] = &[
    ("zh-CN", include_str!("../locales/zh-CN.json")),
    ("en-US", include_str!("../locales/en-US.json")),
];
const FALLBACK_LOCALE: &str = "en-US";

#[derive(Clone, Debug)]
pub struct I18n {
    locale: String,
    messages: Vec<(String, Value)>,
}

impl I18n {
    pub fn resolve() -> Self {
        let raw = sys_locale::get_locale().unwrap_or_default();
        let locale = normalize(&raw);
        let messages = SHELL_LOCALES
            .iter()
            .filter_map(|(code, json)| {
                serde_json::from_str::<Value>(json)
                    .ok()
                    .map(|value| ((*code).to_string(), value))
            })
            .collect();
        Self { locale, messages }
    }

    pub fn locale(&self) -> &str {
        &self.locale
    }

    pub fn t(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut text = self
            .lookup(&self.locale, key)
            .or_else(|| self.lookup(FALLBACK_LOCALE, key))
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

fn normalize(tag: &str) -> String {
    let tag = tag.trim();
    if tag.is_empty() {
        return FALLBACK_LOCALE.to_string();
    }
    let cleaned = tag.replace('_', "-");
    let cleaned = cleaned
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    let base = cleaned.split('-').next().unwrap_or("");
    if base == "zh" {
        "zh-CN".to_string()
    } else {
        FALLBACK_LOCALE.to_string()
    }
}
