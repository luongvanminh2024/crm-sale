//! Ngày tháng (giờ Việt Nam), tiền VNĐ, số điện thoại.

use crate::i18n::Lang;

/// Một ngày = số ngày kể từ 01/01/1970.
pub type Day = i32;

/// Hôm nay theo giờ Việt Nam (UTC+7).
pub fn today() -> Day {
    let ms = js_sys::Date::now();
    ((ms / 1000.0 + 7.0 * 3600.0) / 86400.0).floor() as Day
}

pub fn days_from_civil(y: i32, m: u32, d: u32) -> Day {
    let y = (if m <= 2 { y - 1 } else { y }) as i64;
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let d = d as i64;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146097 + doe - 719468) as Day
}

pub fn civil_from_days(z: Day) -> (i32, u32, u32) {
    let z = z as i64 + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m, d)
}

/// dd/mm/yyyy
pub fn fmt_date(day: Day) -> String {
    let (y, m, d) = civil_from_days(day);
    format!("{d:02}/{m:02}/{y}")
}

/// yyyy-mm-dd, dùng cho ô chọn ngày.
pub fn iso(day: Day) -> String {
    let (y, m, d) = civil_from_days(day);
    format!("{y}-{m:02}-{d:02}")
}

pub fn parse_iso(s: &str) -> Option<Day> {
    let mut it = s.trim().split('-');
    let y = it.next()?.parse().ok()?;
    let m = it.next()?.parse().ok()?;
    let d = it.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(days_from_civil(y, m, d))
}

pub fn year_month(day: Day) -> (i32, u32) {
    let (y, m, _) = civil_from_days(day);
    (y, m)
}

pub fn group_digits(v: u64, sep: char) -> String {
    let s = v.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(ch);
    }
    out
}

/// 85.000.000 ₫ (tiếng Việt) hoặc 85,000,000 ₫ (tiếng Anh).
pub fn money(v: u64, lang: Lang) -> String {
    let sep = if lang == Lang::Vi { '.' } else { ',' };
    format!("{} ₫", group_digits(v, sep))
}

/// Bỏ khoảng trắng, dấu chấm..., đổi +84 thành 0.
pub fn normalize_phone(p: &str) -> String {
    let s: String = p
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    if let Some(rest) = s.strip_prefix("+84") {
        format!("0{rest}")
    } else {
        s.replace('+', "")
    }
}

/// Chữ viết tắt cho ảnh đại diện: "Nguyễn Văn An" -> "NA".
pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let first = words.first().and_then(|w| w.chars().next());
    let last = if words.len() > 1 {
        words.last().and_then(|w| w.chars().next())
    } else {
        None
    };
    first
        .into_iter()
        .chain(last)
        .flat_map(|c| c.to_uppercase())
        .collect()
}

/// Đổi thời điểm Supabase trả về (ví dụ "2026-12-15T05:00:00.123+00:00") thành ngày theo giờ Việt Nam.
pub fn parse_ts_vn(s: &str) -> Option<Day> {
    let date = parse_iso(s.get(0..10)?)?;
    let h: i64 = s.get(11..13).and_then(|x| x.parse().ok()).unwrap_or(0);
    let m: i64 = s.get(14..16).and_then(|x| x.parse().ok()).unwrap_or(0);
    // Độ lệch múi giờ ở cuối chuỗi: +hh:mm, -hh:mm hoặc Z.
    let tail = s.get(19..).unwrap_or("");
    let off = match tail.rfind(['+', '-']) {
        Some(i) => {
            let sign = if tail.as_bytes()[i] == b'-' { -1 } else { 1 };
            let oh: i64 = tail
                .get(i + 1..i + 3)
                .and_then(|x| x.parse().ok())
                .unwrap_or(0);
            let om: i64 = tail
                .get(i + 4..i + 6)
                .and_then(|x| x.parse().ok())
                .unwrap_or(0);
            sign * (oh * 60 + om)
        }
        None => 0,
    };
    let utc_min = date as i64 * 1440 + h * 60 + m - off;
    Some((utc_min + 7 * 60).div_euclid(1440) as Day)
}

// ======================= UNIT TEST =======================
// Kiểm tra các hàm nhỏ về ngày tháng, tiền, số điện thoại.
// Chạy bằng lệnh: cargo test
// Mỗi test ghi rõ: đưa vào gì -> mong đợi ra gì.
#[cfg(test)]
mod tests {
    use super::*;

    // ---------- Ngày tháng ----------

    /// Ngày 01/01/1970 là ngày số 0 (mốc tính ngày của máy tính).
    #[test]
    fn ngay_moc_1970_la_so_0() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
    }

    /// Đổi ngày thành số rồi đổi ngược lại phải ra đúng ngày cũ,
    /// kể cả ngày 29/02 năm nhuận và ngày cuối năm.
    #[test]
    fn doi_ngay_qua_lai_khong_sai() {
        for (y, m, d) in [(2024, 2, 29), (2026, 12, 31), (2027, 1, 1), (2000, 3, 1)] {
            let so = days_from_civil(y, m, d);
            assert_eq!(civil_from_days(so), (y, m, d));
        }
    }

    /// Ngày 28/02/2026 cộng 1 ngày là 01/03/2026 (năm 2026 không nhuận).
    #[test]
    fn cong_mot_ngay_qua_cuoi_thang_2() {
        let ngay = days_from_civil(2026, 2, 28) + 1;
        assert_eq!(fmt_date(ngay), "01/03/2026");
    }

    /// Ngày hiện trên màn hình dạng dd/mm/yyyy, ô chọn ngày dùng yyyy-mm-dd.
    #[test]
    fn hien_ngay_dung_dinh_dang() {
        let ngay = days_from_civil(2026, 12, 5);
        assert_eq!(fmt_date(ngay), "05/12/2026");
        assert_eq!(iso(ngay), "2026-12-05");
    }

    /// Đọc ngày "2026-12-15" (từ ô chọn ngày hoặc Supabase) ra đúng ngày.
    #[test]
    fn doc_ngay_dang_yyyy_mm_dd() {
        assert_eq!(parse_iso("2026-12-15"), Some(days_from_civil(2026, 12, 15)));
        assert_eq!(
            parse_iso(" 2026-12-15 "),
            Some(days_from_civil(2026, 12, 15))
        );
    }

    /// Chuỗi ngày sai (tháng 13, ngày 0, chữ lung tung, rỗng) thì báo không đọc được.
    #[test]
    fn ngay_sai_thi_khong_doc() {
        assert_eq!(parse_iso("2026-13-01"), None);
        assert_eq!(parse_iso("2026-12-00"), None);
        assert_eq!(parse_iso("abc"), None);
        assert_eq!(parse_iso(""), None);
    }

    /// Lấy năm và tháng của một ngày (dùng cho số liệu "tháng này").
    #[test]
    fn lay_nam_thang() {
        assert_eq!(year_month(days_from_civil(2026, 12, 15)), (2026, 12));
    }

    /// Supabase trả giờ quốc tế (UTC). Việt Nam nhanh hơn 7 tiếng,
    /// nên 17:00 UTC ngày 14 đã là 00:00 ngày 15 ở Việt Nam.
    #[test]
    fn gio_supabase_doi_sang_ngay_viet_nam() {
        let ngay15 = days_from_civil(2026, 12, 15);
        assert_eq!(parse_ts_vn("2026-12-14T16:59:59+00:00"), Some(ngay15 - 1));
        assert_eq!(parse_ts_vn("2026-12-14T17:00:00+00:00"), Some(ngay15));
        assert_eq!(
            parse_ts_vn("2026-12-14T17:00:00.123456+00:00"),
            Some(ngay15)
        );
        assert_eq!(parse_ts_vn("2026-12-14T17:00:00Z"), Some(ngay15));
        // Giờ đã ghi sẵn theo Việt Nam (+07:00) thì giữ nguyên ngày.
        assert_eq!(parse_ts_vn("2026-12-15T00:30:00+07:00"), Some(ngay15));
    }

    /// Chuỗi thời điểm hỏng thì không đọc được (app sẽ dùng ngày hôm nay thay thế).
    #[test]
    fn thoi_diem_hong_thi_khong_doc() {
        assert_eq!(parse_ts_vn(""), None);
        assert_eq!(parse_ts_vn("hôm qua"), None);
    }

    // ---------- Tiền ----------

    /// Tiếng Việt dùng dấu chấm ngăn hàng nghìn: 85.000.000 ₫
    #[test]
    fn tien_tieng_viet_dung_dau_cham() {
        assert_eq!(money(85_000_000, Lang::Vi), "85.000.000 ₫");
    }

    /// Tiếng Anh dùng dấu phẩy: 85,000,000 ₫
    #[test]
    fn tien_tieng_anh_dung_dau_phay() {
        assert_eq!(money(85_000_000, Lang::En), "85,000,000 ₫");
    }

    /// Số nhỏ không có dấu ngăn; số 0 hiện là "0 ₫".
    #[test]
    fn tien_so_nho_va_so_0() {
        assert_eq!(money(0, Lang::Vi), "0 ₫");
        assert_eq!(money(999, Lang::Vi), "999 ₫");
        assert_eq!(money(1_000, Lang::Vi), "1.000 ₫");
        assert_eq!(money(1_234_567, Lang::Vi), "1.234.567 ₫");
    }

    // ---------- Số điện thoại ----------

    /// Bỏ khoảng trắng, dấu chấm, gạch ngang: "0905 555.401" -> "0905555401".
    #[test]
    fn sdt_bo_khoang_trang_va_dau() {
        assert_eq!(normalize_phone("0905 555 401"), "0905555401");
        assert_eq!(normalize_phone("0905.555.401"), "0905555401");
        assert_eq!(normalize_phone("0905-555-401"), "0905555401");
    }

    /// Đầu số quốc tế +84 đổi thành 0: "+84 905 555 401" -> "0905555401".
    #[test]
    fn sdt_doi_84_thanh_0() {
        assert_eq!(normalize_phone("+84 905 555 401"), "0905555401");
        assert_eq!(normalize_phone("+84905555401"), "0905555401");
    }

    /// Không có chữ số nào thì kết quả rỗng (app báo "thiếu số điện thoại").
    #[test]
    fn sdt_khong_co_so_thi_rong() {
        assert_eq!(normalize_phone(""), "");
        assert_eq!(normalize_phone("không có"), "");
    }

    // ---------- Chữ viết tắt cho ảnh đại diện ----------

    /// Lấy chữ đầu của từ đầu và từ cuối: "Nguyễn Văn An" -> "NA".
    #[test]
    fn chu_viet_tat_tu_dau_va_tu_cuoi() {
        assert_eq!(initials("Nguyễn Văn An"), "NA");
        assert_eq!(initials("trần thị lan"), "TL");
    }

    /// Tên một chữ thì chỉ một ký tự; tên rỗng thì rỗng. Dấu tiếng Việt giữ nguyên.
    #[test]
    fn chu_viet_tat_ten_ngan() {
        assert_eq!(initials("Hùng"), "H");
        assert_eq!(initials(""), "");
        assert_eq!(initials("Đặng Ánh"), "ĐÁ");
    }
}
