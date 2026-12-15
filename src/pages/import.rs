use crate::api::{self, CustomerRow};
use crate::prelude::*;

/// Một dòng trong file Excel (theo mẫu ở mục 6 của plan.md).
#[derive(Clone, PartialEq, Debug)]
struct ImpRow {
    name: String,
    phone: String,
    email: String,
    zalo: String,
    addr: String,
    source: String,
    owner_email: String,
    note: String,
}

fn row(v: [&str; 8]) -> ImpRow {
    ImpRow {
        name: v[0].into(),
        phone: v[1].into(),
        email: v[2].into(),
        zalo: v[3].into(),
        addr: v[4].into(),
        source: v[5].into(),
        owner_email: v[6].into(),
        note: v[7].into(),
    }
}

/// File ví dụ: có dòng đúng và dòng lỗi để thấy cách app báo lỗi.
fn demo_rows() -> Vec<ImpRow> {
    vec![
        row([
            "Vũ Thị Mai",
            "0905 555 401",
            "mai.vu@gmail.com",
            "0905555401",
            "Hội An, Quảng Nam",
            "Facebook",
            "lan@congty.vn",
            "Hỏi giá gói nâng cao",
        ]),
        row([
            "Công ty TNHH Đại Lộc",
            "+84 28 555 1402",
            "info@dailoc.vn",
            "",
            "Q3, TP.HCM",
            "Giới thiệu",
            "hung@congty.vn",
            "",
        ]),
        row([
            "",
            "0915555403",
            "",
            "",
            "Huế",
            "Website",
            "lan@congty.vn",
            "Không có tên",
        ]),
        row([
            "Nguyễn Văn An (bản trùng)",
            "090.555.1234",
            "",
            "",
            "TP.HCM",
            "Facebook",
            "tuan@congty.vn",
            "",
        ]),
        row([
            "Hoàng Gia Huy",
            "0965555405",
            "huy.hg@gmail.com",
            "",
            "Vinh, Nghệ An",
            "Gặp trực tiếp",
            "khoa@congty.vn",
            "",
        ]),
        row([
            "Trường Mầm Non Ánh Dương",
            "0255555406",
            "",
            "",
            "Quảng Ngãi",
            "Khác",
            "tuan@congty.vn",
            "Cần báo giá trước Tết",
        ]),
    ]
}

/// Kiểm tra từng dòng; trả về khóa lỗi (nếu có) cho mỗi dòng.
fn check_rows(db: &Db, rows: &[ImpRow]) -> Vec<Option<&'static str>> {
    let mut seen: Vec<String> = Vec::new();
    rows.iter()
        .map(|r| {
            let p = normalize_phone(&r.phone);
            let err = if r.name.trim().is_empty() {
                Some("e_name")
            } else if p.is_empty() {
                Some("e_phone")
            } else if db.find_by_phone(&p, None).is_some() {
                Some("e_dup")
            } else if seen.contains(&p) {
                Some("e_dup_file")
            } else if !db.users.iter().any(|u| {
                u.role == Role::Staff && u.active && u.email == r.owner_email.trim().to_lowercase()
            }) {
                Some("e_owner")
            } else {
                None
            };
            if err.is_none() {
                seen.push(p);
            }
            err
        })
        .collect()
}

#[derive(Clone, PartialEq)]
struct ImpResult {
    imported: usize,
    skipped: Vec<(usize, &'static str)>,
}

/// Import khách hàng từ Excel: nhập dòng hợp lệ, bỏ qua dòng lỗi.
#[component]
pub fn Import() -> Element {
    let app = use_app();
    let mut rows = use_signal(|| None::<Vec<ImpRow>>);
    let mut file_name = use_signal(|| None::<String>);
    let mut result = use_signal(|| None::<ImpResult>);
    let mut busy = use_signal(|| false);
    if !app.is_admin() {
        return rsx! { NoAccess {} };
    }

    let cur_rows = rows.read().clone();
    let checks = cur_rows.as_ref().map(|r| check_rows(&app.db.read(), r));
    let ok_n = checks
        .as_ref()
        .map(|c| c.iter().filter(|e| e.is_none()).count())
        .unwrap_or(0);
    let bad_n = checks.as_ref().map(|c| c.len() - ok_n).unwrap_or(0);
    let res = result.read().clone();
    let step = if res.is_some() {
        4
    } else if cur_rows.is_some() {
        3
    } else {
        1
    };
    let steps = ["im_step1", "im_step2", "im_step3", "im_step4"];
    let cols = [
        "col_name",
        "col_phone",
        "col_email",
        "col_zalo",
        "col_addr",
        "col_src",
        "col_owner",
        "col_note",
    ];
    let sample = demo_rows()[0].clone();
    let sample_cells = [
        sample.name,
        sample.phone,
        sample.email,
        sample.zalo,
        sample.addr,
        sample.source,
        sample.owner_email,
        sample.note,
    ];

    let do_import = move |_| {
        if *busy.read() {
            return;
        }
        let Some(list) = rows.read().clone() else {
            return;
        };
        let checks = check_rows(&app.db.read(), &list);
        let mut skipped = Vec::new();
        let mut new_rows = Vec::new();
        {
            let db = app.db.read();
            for (i, (r, e)) in list.iter().zip(checks).enumerate() {
                let line = i + 2;
                if let Some(e) = e {
                    skipped.push((line, e));
                    continue;
                }
                let Some(owner) = db
                    .users
                    .iter()
                    .find(|u| !u.email.is_empty() && u.email == r.owner_email.trim().to_lowercase())
                    .map(|u| u.id)
                else {
                    skipped.push((line, "e_owner"));
                    continue;
                };
                let c = Customer {
                    id: 0,
                    name: r.name.trim().to_string(),
                    phone: normalize_phone(&r.phone),
                    email: r.email.trim().to_string(),
                    zalo: normalize_phone(&r.zalo),
                    addr: r.addr.trim().to_string(),
                    source: Source::from_excel(&r.source),
                    owner,
                    note: r.note.trim().to_string(),
                    created: app.today,
                };
                new_rows.push(c.to_row());
            }
        }
        if new_rows.is_empty() {
            rows.set(None);
            file_name.set(None);
            result.set(Some(ImpResult {
                imported: 0,
                skipped,
            }));
            return;
        }
        busy.set(true);
        spawn(async move {
            let res = api::insert::<_, CustomerRow>("customers", &new_rows).await;
            busy.set(false);
            match res {
                Ok(saved) => {
                    let imported = saved.len();
                    let today = app.today;
                    let mut db = app.db;
                    db.write()
                        .customers
                        .extend(saved.into_iter().map(|r| Customer::from_row(r, today)));
                    rows.set(None);
                    file_name.set(None);
                    app.notify(app.tf("im_done", &[("n", imported.to_string())]));
                    result.set(Some(ImpResult { imported, skipped }));
                }
                Err(e) => app.api_error(&e),
            }
        });
    };

    rsx! {
        div { class: "page-head",
            h1 { class: "page-title", {app.t("im_t")} }
        }
        ol { class: "steps",
            for (i , k) in steps.iter().enumerate() {
                li {
                    key: "{k}",
                    class: if i + 1 < step { "step done" } else if i + 1 == step { "step current" } else { "step" },
                    span { class: "step-num", {(i + 1).to_string()} }
                    {app.t(k)}
                }
            }
        }
        if let Some(r) = res {
            section { class: "card",
                h2 { class: "card-title", {app.t("im_done_t")} }
                p { class: "result-ok", {app.tf("im_done", &[("n", r.imported.to_string())])} }
                if !r.skipped.is_empty() {
                    p { class: "strong", {app.tf("im_skipped", &[("n", r.skipped.len().to_string())])} }
                    ul { class: "skip-list",
                        for (line , e) in r.skipped.clone() {
                            li { key: "{line}",
                                {app.tf("im_rowline", &[("r", line.to_string()), ("e", app.t(e))])}
                            }
                        }
                    }
                }
                div { class: "form-actions",
                    button { class: "btn", onclick: move |_| result.set(None), {app.t("im_again")} }
                    Link { to: Route::Customers {}, class: "btn btn-primary".to_string(), {app.t("im_view")} }
                }
            }
        } else {
            section { class: "card",
                h2 { class: "card-title", {app.t("im_s1")} }
                p { class: "hint", {app.t("im_s1_hint")} }
                div { class: "table-wrap bordered",
                    table { class: "table-compact",
                        thead {
                            tr {
                                for c in cols {
                                    th { key: "{c}", {app.t(c)} }
                                }
                            }
                        }
                        tbody {
                            tr {
                                for (i , v) in sample_cells.iter().enumerate() {
                                    td { key: "{i}", "{v}" }
                                }
                            }
                        }
                    }
                }
                div { class: "form-actions start",
                    button { class: "btn", onclick: move |_| app.notify(app.t("im_tpl_msg")), {app.t("im_tpl")} }
                }
            }
            section { class: "card",
                h2 { class: "card-title", {app.t("im_s2")} }
                div { class: "file-row",
                    input {
                        class: "input file",
                        r#type: "file",
                        accept: ".xlsx,.xls,.csv",
                        aria_label: app.t("im_s2"),
                        onchange: move |e| {
                            let v = e.value();
                            let name = v.rsplit(['\\', '/']).next().unwrap_or("").to_string();
                            if !name.is_empty() {
                                file_name.set(Some(name));
                                rows.set(Some(demo_rows()));
                            }
                        },
                    }
                    button {
                        class: "btn",
                        onclick: move |_| {
                            file_name.set(Some(app.t("im_demo_file")));
                            rows.set(Some(demo_rows()));
                        },
                        {app.t("im_demo")}
                    }
                }
                p { class: "hint", {app.t("im_file_hint")} }
                if let Some(f) = file_name.read().clone() {
                    p { class: "strong", {app.tf("im_file", &[("f", f)])} }
                }
            }
            if let (Some(list), Some(checks)) = (cur_rows, checks) {
                section { class: "card",
                    h2 { class: "card-title", {app.t("im_s3")} }
                    div { class: "chips-row summary",
                        span { class: "chip chip-s4", {app.tf("im_sum_ok", &[("n", ok_n.to_string())])} }
                        if bad_n > 0 {
                            span { class: "chip chip-overdue", {app.tf("im_sum_bad", &[("n", bad_n.to_string())])} }
                        }
                    }
                    div { class: "table-wrap bordered",
                        table {
                            thead {
                                tr {
                                    th { {app.t("row")} }
                                    th { {app.t("name")} }
                                    th { {app.t("phone")} }
                                    th { {app.t("staff_email")} }
                                    th { {app.t("result")} }
                                }
                            }
                            tbody {
                                for (i , (r , e)) in list.into_iter().zip(checks).enumerate() {
                                    tr { key: "{i}", class: if e.is_some() { "err-row" } else { "" },
                                        td { class: "tabular", {(i + 2).to_string()} }
                                        td {
                                            if r.name.is_empty() {
                                                span { class: "muted", {app.t("empty_value")} }
                                            } else {
                                                "{r.name}"
                                            }
                                        }
                                        td { class: "tabular nowrap", "{r.phone}" }
                                        td { "{r.owner_email}" }
                                        td {
                                            match e {
                                                Some(k) => rsx! {
                                                    span { class: "chip chip-overdue", {app.t(k)} }
                                                },
                                                None => rsx! {
                                                    span { class: "chip chip-s4", {app.t("im_ok")} }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "form-actions sticky-mobile",
                        button { class: "btn btn-primary", disabled: ok_n == 0 || *busy.read(), onclick: do_import,
                            {app.tf("im_btn", &[("n", ok_n.to_string())])}
                        }
                    }
                }
            }
        }
    }
}

// ======================= UNIT TEST =======================
// Kiểm tra cách app soát từng dòng của file Excel trước khi nhập.
// Chạy bằng lệnh: cargo test
#[cfg(test)]
mod tests {
    use super::*;

    /// Dữ liệu sẵn có: nhân viên Lan (đang làm), Tuấn (đã khóa), admin Hùng,
    /// và một khách đã có số 0905555401.
    fn du_lieu() -> Db {
        let nguoi = |id: Id, email: &str, role: Role, active: bool| User {
            id,
            name: email.into(),
            email: email.into(),
            role,
            active,
        };
        Db {
            users: vec![
                nguoi(1, "hung@congty.vn", Role::Admin, true),
                nguoi(2, "lan@congty.vn", Role::Staff, true),
                nguoi(3, "tuan@congty.vn", Role::Staff, false),
            ],
            customers: vec![Customer {
                id: 10,
                name: "Khách cũ".into(),
                phone: "0905555401".into(),
                email: String::new(),
                zalo: String::new(),
                addr: String::new(),
                source: Source::Facebook,
                owner: 2,
                note: String::new(),
                created: 0,
            }],
            deals: vec![],
            acts: vec![],
        }
    }

    /// Một dòng Excel: tên, SĐT, email nhân viên phụ trách (các cột khác để trống).
    fn dong(ten: &str, sdt: &str, email_nv: &str) -> ImpRow {
        row([ten, sdt, "", "", "", "Facebook", email_nv, ""])
    }

    /// Dòng đủ thông tin, số mới, giao cho nhân viên đang làm: hợp lệ.
    /// Email nhân viên viết hoa hay có khoảng trắng vẫn nhận ra.
    #[test]
    fn dong_dung_thi_hop_le() {
        let ket_qua = check_rows(
            &du_lieu(),
            &[
                dong("Khách A", "0912 345 678", "lan@congty.vn"),
                dong("Khách B", "0912345679", " LAN@congty.vn "),
            ],
        );
        assert_eq!(ket_qua, vec![None, None]);
    }

    /// Mỗi loại lỗi được báo đúng tên lỗi:
    /// thiếu tên, thiếu SĐT, trùng khách đã có, nhân viên không tồn tại,
    /// nhân viên đã bị khóa, giao cho admin.
    #[test]
    fn moi_loai_loi_bao_dung() {
        let ket_qua = check_rows(
            &du_lieu(),
            &[
                dong("  ", "0912345678", "lan@congty.vn"),
                dong("Khách A", "", "lan@congty.vn"),
                dong("Khách B", "+84 905 555 401", "lan@congty.vn"),
                dong("Khách C", "0912345670", "ai@congty.vn"),
                dong("Khách D", "0912345671", "tuan@congty.vn"),
                dong("Khách E", "0912345672", "hung@congty.vn"),
            ],
        );
        assert_eq!(
            ket_qua,
            vec![
                Some("e_name"),
                Some("e_phone"),
                Some("e_dup"),
                Some("e_owner"),
                Some("e_owner"),
                Some("e_owner"),
            ]
        );
    }

    /// Hai dòng trong CÙNG file trùng số: dòng đầu nhập, dòng sau báo trùng trong file.
    #[test]
    fn trung_so_trong_cung_file() {
        let ket_qua = check_rows(
            &du_lieu(),
            &[
                dong("Khách A", "0912345678", "lan@congty.vn"),
                dong("Khách A lặp", "0912.345.678", "lan@congty.vn"),
            ],
        );
        assert_eq!(ket_qua, vec![None, Some("e_dup_file")]);
    }

    /// Dòng lỗi phía trước KHÔNG giữ chỗ số điện thoại: dòng sau cùng số vẫn nhập được.
    #[test]
    fn dong_loi_khong_giu_cho_so() {
        let ket_qua = check_rows(
            &du_lieu(),
            &[
                dong("Khách A", "0912345678", "ai@congty.vn"),
                dong("Khách A", "0912345678", "lan@congty.vn"),
            ],
        );
        assert_eq!(ket_qua, vec![Some("e_owner"), None]);
    }

    /// File ví dụ có cả dòng đúng và dòng lỗi, và mọi tên lỗi đều có chữ trong file ngôn ngữ.
    #[test]
    fn file_vi_du_co_ca_dong_dung_va_dong_loi() {
        // Kho chưa có khách nào, Lan và Tuấn đều đang làm việc.
        let mut db = du_lieu();
        db.customers.clear();
        db.users[2].active = true;
        let ket_qua = check_rows(&db, &demo_rows());
        assert!(ket_qua.iter().any(|e| e.is_none()));
        assert!(ket_qua.iter().any(|e| e.is_some()));
        for loi in ["e_name", "e_phone", "e_dup", "e_dup_file", "e_owner"] {
            assert_ne!(crate::i18n::tr(crate::i18n::Lang::Vi, loi), loi);
            assert_ne!(crate::i18n::tr(crate::i18n::Lang::En, loi), loi);
        }
    }
}
