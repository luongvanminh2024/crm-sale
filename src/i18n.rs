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

// ======================= UNIT TEST =======================
// Kiểm tra file ngôn ngữ (quy tắc số 1 của dự án: mọi chữ nằm trong file ngôn ngữ,
// thêm chữ mới phải thêm vào CẢ HAI file tiếng Việt và tiếng Anh).
// Chạy bằng lệnh: cargo test
#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{ActType, Source, Stage};

    /// Hai file vi.json và en.json phải có đúng cùng một bộ khóa.
    /// Nếu hỏng: test in ra khóa nào thiếu ở file nào.
    #[test]
    fn hai_file_ngon_ngu_co_cung_khoa() {
        let vi = table(Lang::Vi);
        let en = table(Lang::En);
        let mut thieu_en: Vec<&String> = vi.keys().filter(|k| !en.contains_key(*k)).collect();
        let mut thieu_vi: Vec<&String> = en.keys().filter(|k| !vi.contains_key(*k)).collect();
        thieu_en.sort();
        thieu_vi.sort();
        assert!(
            thieu_en.is_empty(),
            "Có trong vi.json nhưng thiếu trong en.json: {thieu_en:?}"
        );
        assert!(
            thieu_vi.is_empty(),
            "Có trong en.json nhưng thiếu trong vi.json: {thieu_vi:?}"
        );
    }

    /// Không có chữ nào bị để trống trong cả hai file.
    #[test]
    fn khong_co_chu_bi_de_trong() {
        for lang in [Lang::Vi, Lang::En] {
            let mut trong: Vec<&String> = table(lang)
                .iter()
                .filter(|(_, v)| v.trim().is_empty())
                .map(|(k, _)| k)
                .collect();
            trong.sort();
            assert!(
                trong.is_empty(),
                "{lang:?}: các khóa bị để trống: {trong:?}"
            );
        }
    }

    /// Mọi giai đoạn deal, loại hoạt động, nguồn khách đều có chữ trong cả hai ngôn ngữ.
    #[test]
    fn moi_lua_chon_deu_co_chu() {
        let mut khoa: Vec<&str> = Vec::new();
        khoa.extend(Stage::ALL.map(|s| s.key()));
        khoa.extend(ActType::ALL.map(|a| a.key()));
        khoa.extend(Source::ALL.map(|s| s.key()));
        for lang in [Lang::Vi, Lang::En] {
            for k in &khoa {
                assert!(table(lang).contains_key(*k), "{lang:?}: thiếu khóa {k}");
            }
        }
    }

    /// Khóa không có trong file thì hiện chính khóa đó (để dễ phát hiện chữ bị thiếu).
    #[test]
    fn khoa_khong_ton_tai_thi_hien_khoa() {
        assert_eq!(tr(Lang::Vi, "khoa_khong_ton_tai"), "khoa_khong_ton_tai");
    }

    /// Chỗ trống dạng {ten} trong câu được thay bằng giá trị thật.
    #[test]
    fn thay_cho_trong_trong_cau() {
        // Dùng một khóa giả để không phụ thuộc vào nội dung file ngôn ngữ.
        assert_eq!(
            trf(Lang::Vi, "{n} khách", &[("n", "5".to_string())]),
            "5 khách"
        );
    }
}
