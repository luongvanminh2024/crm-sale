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
