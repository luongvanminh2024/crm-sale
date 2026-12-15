//! Ngôn ngữ giao diện. Mọi chữ hiện trên màn hình nằm trong
//! `locales/vi.json` (tiếng Việt) và `locales/en.json` (tiếng Anh).

use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Vi,
    En,
}

static VI: OnceLock<HashMap<String, String>> = OnceLock::new();
static EN: OnceLock<HashMap<String, String>> = OnceLock::new();

fn table(lang: Lang) -> &'static HashMap<String, String> {
    match lang {
        Lang::Vi => VI.get_or_init(|| {
            serde_json::from_str(include_str!("../locales/vi.json")).expect("locales/vi.json hỏng")
        }),
        Lang::En => EN.get_or_init(|| {
            serde_json::from_str(include_str!("../locales/en.json")).expect("locales/en.json hỏng")
        }),
    }
}

/// Lấy chữ theo khóa. Thiếu khóa thì hiện chính khóa đó để dễ phát hiện.
pub fn tr(lang: Lang, key: &str) -> String {
    table(lang)
        .get(key)
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

/// Lấy chữ và thay các chỗ `{ten}` bằng giá trị.
pub fn trf(lang: Lang, key: &str, args: &[(&str, String)]) -> String {
    let mut s = tr(lang, key);
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

const STORAGE_KEY: &str = "crm-lang";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// Ngôn ngữ đã chọn lần trước trên máy này (mặc định tiếng Việt).
pub fn load_lang() -> Lang {
    match storage()
        .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
        .as_deref()
    {
        Some("en") => Lang::En,
        _ => Lang::Vi,
    }
}

pub fn save_lang(lang: Lang) {
    if let Some(s) = storage() {
        let _ = s.set_item(STORAGE_KEY, if lang == Lang::En { "en" } else { "vi" });
    }
}

/// Đặt thuộc tính `lang` của trang để trình đọc màn hình đọc đúng giọng.
pub fn set_doc_lang(lang: Lang) {
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = el.set_attribute("lang", if lang == Lang::En { "en" } else { "vi" });
    }
}
