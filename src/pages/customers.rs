use crate::api::{self, CustomerRow};
use crate::prelude::*;

/// Số điện thoại hợp lệ: 8 đến 12 chữ số.
fn phone_ok(p: &str) -> bool {
    (8..=12).contains(&p.len()) && p.chars().all(|c| c.is_ascii_digit())
}

/// Danh sách khách hàng: tìm theo tên/SĐT, lọc theo nguồn.
#[component]
pub fn Customers() -> Element {
    let app = use_app();
    let mut q = use_signal(String::new);
    let mut src = use_signal(String::new);
    let Some(me) = app.me() else { return rsx! {} };
    let admin = me.role == Role::Admin;

    let rows: Vec<(Customer, String, String)> = {
        let db = app.db.read();
        let query = q.read().trim().to_lowercase();
        let qphone = normalize_phone(&query);
        let src_f = Source::from_key(&src.read());
        db.visible_customers(&me)
            .into_iter()
            .filter(|c| {
                query.is_empty()
                    || c.name.to_lowercase().contains(&query)
                    || (!qphone.is_empty() && c.phone.contains(&qphone))
            })
            .filter(|c| src_f.map(|s| c.source == s).unwrap_or(true))
            .map(|c| {
                let last = match db.last_activity(c.id) {
                    Some(a) => format!("{} · {}", fmt_date(a.date), app.t(a.kind.key())),
                    None => app.t("none"),
                };
                let owner = db.user_name(c.owner);
                (c, owner, last)
            })
            .collect()
    };
    let count = rows.len();

    rsx! {
        div { class: "page-head",
            div {
                h1 { class: "page-title", {app.t("nav_cust")} }
                div { class: "page-sub", {app.tf("cust_count", &[("n", count.to_string())])} }
            }
            div { class: "spacer" }
            Link { to: Route::CustomerNew {}, class: "btn btn-primary".to_string(),
                span { class: "icon", dangerous_inner_html: ICON_PLUS }
                {app.t("add_cust")}
            }
        }
        div { class: "toolbar",
            input {
                class: "input search",
                r#type: "search",
                placeholder: app.t("search"),
                aria_label: app.t("search"),
                value: "{q}",
                oninput: move |e| q.set(e.value()),
            }
            select {
                class: "input select",
                aria_label: app.t("source"),
                onchange: move |e| src.set(e.value()),
                option { value: "", selected: src.read().is_empty(), {app.t("all_src")} }
                for s in Source::ALL {
                    option { key: "{s.key()}", value: s.key(), selected: *src.read() == s.key(), {app.t(s.key())} }
                }
            }
        }
        if rows.is_empty() {
            div { class: "card", p { class: "empty", {app.t("no_cust")} } }
        } else {
            div { class: "card flush desktop-only",
                div { class: "table-wrap",
                    table {
                        thead {
                            tr {
                                th { {app.t("name")} }
                                th { {app.t("phone")} }
                                th { {app.t("source")} }
                                if admin {
                                    th { {app.t("owner")} }
                                }
                                th { {app.t("last_act")} }
                            }
                        }
                        tbody {
                            for (c , owner , last) in rows.clone() {
                                tr {
                                    key: "{c.id}",
                                    class: "click",
                                    onclick: move |_| {
                                        navigator().push(Route::CustomerDetail { id: c.id });
                                    },
                                    td {
                                        div { class: "row-title", "{c.name}" }
                                        if !c.email.is_empty() {
                                            div { class: "row-sub", "{c.email}" }
                                        }
                                    }
                                    td { class: "nowrap tabular", "{c.phone}" }
                                    td { {app.t(c.source.key())} }
                                    if admin {
                                        td { "{owner}" }
                                    }
                                    td { class: "muted", "{last}" }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "mobile-only",
                for (c , owner , last) in rows {
                    Link { key: "{c.id}", to: Route::CustomerDetail { id: c.id }, class: "m-card".to_string(),
                        div { class: "row-title", "{c.name}" }
                        div { class: "row-sub tabular", "{c.phone} · " {app.t(c.source.key())} }
                        div { class: "row-sub",
                            if admin {
                                "{owner} · "
                            }
                            "{last}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn CustomerNew() -> Element {
    rsx! {
        CustomerForm { id: None }
    }
}

#[component]
pub fn CustomerEdit(id: Id) -> Element {
    rsx! {
        CustomerForm { id: Some(id) }
    }
}

/// Form thêm / sửa khách hàng, báo trùng số điện thoại ngay khi nhập.
#[component]
fn CustomerForm(id: Option<Id>) -> Element {
    let app = use_app();
    let existing = id.and_then(|i| app.db.read().customer(i).cloned());
    let init = existing.clone();
    let mut f = use_signal(move || {
        init.unwrap_or(Customer {
            id: 0,
            name: String::new(),
            phone: String::new(),
            email: String::new(),
            zalo: String::new(),
            addr: String::new(),
            source: Source::Facebook,
            owner: 0,
            note: String::new(),
            created: 0,
        })
    });
    let mut tried = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut server_dup = use_signal(|| None::<(String, String)>);
    let Some(me) = app.me() else { return rsx! {} };
    let admin = me.role == Role::Admin;
    let existing_phone = existing.as_ref().map(|c| c.phone.clone());

    if id.is_some() {
        match &existing {
            None => return rsx! { NoAccess {} },
            Some(c) if !app.db.read().can_see(&me, c) => return rsx! { NoAccess {} },
            _ => {}
        }
    }

    let staff = app.db.read().staff();
    let form = f.read().clone();
    let owner_sel = if form.owner == 0 {
        if admin {
            staff.first().map(|u| u.id).unwrap_or(0)
        } else {
            me.id
        }
    } else {
        form.owner
    };
    let cur_phone = normalize_phone(&form.phone);
    let server_msg = server_dup
        .read()
        .clone()
        .filter(|(p, _)| *p == cur_phone)
        .map(|(_, o)| app.tf("dup_staff", &[("o", o)]));
    let local_msg = {
        let db = app.db.read();
        db.find_by_phone(&form.phone, id).map(|d| {
            let o = db.user_name(d.owner);
            if admin || d.owner == me.id {
                app.tf("dup_admin", &[("c", d.name.clone()), ("o", o)])
            } else {
                app.tf("dup_staff", &[("o", o)])
            }
        })
    };
    let show = *tried.read();
    let name_err = show && form.name.trim().is_empty();
    let dup_msg = local_msg.or(server_msg);
    let phone_err = show && !phone_ok(&cur_phone);
    let phone_err_key = if cur_phone.is_empty() {
        "err_phone"
    } else {
        "err_phone_format"
    };
    let is_busy = *busy.read();
    let back = match id {
        Some(i) => Route::CustomerDetail { id: i },
        None => Route::Customers {},
    };
    let back_label = match &existing {
        Some(c) => c.name.clone(),
        None => app.t("nav_cust"),
    };
    let title = app.t(if id.is_some() {
        "edit_cust"
    } else {
        "new_cust"
    });
    let req = app.t("req");
    let cancel_to = back.clone();

    let save = move |e: FormEvent| {
        e.prevent_default();
        tried.set(true);
        if *busy.read() {
            return;
        }
        let data = f.read().clone();
        let phone = normalize_phone(&data.phone);
        if data.name.trim().is_empty() || !phone_ok(&phone) {
            return;
        }
        if app.db.read().find_by_phone(&phone, id).is_some() {
            return;
        }
        let mut c = data.clone();
        c.name = c.name.trim().to_string();
        c.phone = phone.clone();
        c.zalo = normalize_phone(&c.zalo);
        c.email = c.email.trim().to_string();
        c.owner = owner_sel;
        busy.set(true);
        let existing_phone = existing_phone.clone();
        spawn(async move {
            // Nhân viên không thấy khách của người khác, nên hỏi database xem số đã có chưa.
            let same_phone = existing_phone.as_deref() == Some(phone.as_str());
            if !same_phone {
                match api::rpc::<_, Option<String>>(
                    "phone_owner",
                    &serde_json::json!({ "p_phone": phone }),
                )
                .await
                {
                    Ok(Some(owner)) => {
                        server_dup.set(Some((phone.clone(), owner)));
                        busy.set(false);
                        return;
                    }
                    Ok(None) => {}
                    Err(e) => {
                        app.api_error(&e);
                        busy.set(false);
                        return;
                    }
                }
            }
            let res = match id {
                Some(i) => {
                    api::update::<_, CustomerRow>("customers", &format!("id=eq.{i}"), &c.to_row())
                        .await
                }
                None => api::insert::<_, CustomerRow>("customers", &c.to_row()).await,
            };
            busy.set(false);
            match res {
                Ok(rows) if !rows.is_empty() => {
                    let saved = Customer::from_row(rows[0].clone(), app.today);
                    let sid = saved.id;
                    let mut db = app.db;
                    {
                        let mut w = db.write();
                        match w.customers.iter_mut().find(|x| x.id == sid) {
                            Some(x) => *x = saved,
                            None => w.customers.push(saved),
                        }
                    }
                    app.notify(app.t("saved"));
                    navigator().push(Route::CustomerDetail { id: sid });
                }
                Ok(_) => app.notify(app.t("err_save")),
                Err(e) => app.api_error(&e),
            }
        });
    };

    rsx! {
        BackLink { to: back, label: back_label }
        div { class: "page-head",
            h1 { class: "page-title", "{title}" }
        }
        form { class: "card form-card", onsubmit: save, novalidate: true,
            div { class: "form-grid",
                div { class: "field",
                    label { r#for: "cn", {app.t("name")} span { class: "req", " · {req}" } }
                    input {
                        id: "cn",
                        class: if name_err { "input error" } else { "input" },
                        value: "{form.name}",
                        oninput: move |e| f.write().name = e.value(),
                    }
                    if name_err {
                        div { class: "field-error", {app.t("err_name")} }
                    }
                }
                div { class: "field",
                    label { r#for: "cp", {app.t("phone")} span { class: "req", " · {req}" } }
                    input {
                        id: "cp",
                        class: if dup_msg.is_some() || phone_err { "input error" } else { "input" },
                        inputmode: "tel",
                        value: "{form.phone}",
                        oninput: move |e| f.write().phone = e.value(),
                    }
                    if let Some(m) = dup_msg.clone() {
                        div { class: "field-error", role: "alert", "{m}" }
                    } else if phone_err {
                        div { class: "field-error", {app.t(phone_err_key)} }
                    }
                }
                div { class: "field",
                    label { r#for: "ce", {app.t("email")} }
                    input {
                        id: "ce",
                        class: "input",
                        r#type: "email",
                        value: "{form.email}",
                        oninput: move |e| f.write().email = e.value(),
                    }
                }
                div { class: "field",
                    label { r#for: "cz", {app.t("zalo")} }
                    input {
                        id: "cz",
                        class: "input",
                        inputmode: "tel",
                        value: "{form.zalo}",
                        oninput: move |e| f.write().zalo = e.value(),
                    }
                }
                div { class: "field span-2",
                    label { r#for: "ca", {app.t("addr")} }
                    input {
                        id: "ca",
                        class: "input",
                        value: "{form.addr}",
                        oninput: move |e| f.write().addr = e.value(),
                    }
                }
                if admin {
                    div { class: "field",
                        label { r#for: "co", {app.t("owner")} }
                        select {
                            id: "co",
                            class: "input select",
                            onchange: move |e| {
                                if let Ok(v) = e.value().parse::<Id>() {
                                    f.write().owner = v;
                                }
                            },
                            for u in staff.clone() {
                                option { key: "{u.id}", value: "{u.id}", selected: u.id == owner_sel, "{u.name}" }
                            }
                        }
                    }
                }
            }
            div { class: "field",
                span { class: "label", {app.t("source")} }
                div { class: "choice-group", role: "radiogroup", aria_label: app.t("source"),
                    for s in Source::ALL {
                        button {
                            key: "{s.key()}",
                            r#type: "button",
                            class: if form.source == s { "choice on" } else { "choice" },
                            role: "radio",
                            aria_checked: if form.source == s { "true" } else { "false" },
                            onclick: move |_| f.write().source = s,
                            {app.t(s.key())}
                        }
                    }
                }
            }
            div { class: "field",
                label { r#for: "cnote", {app.t("note")} }
                textarea {
                    id: "cnote",
                    class: "input",
                    value: "{form.note}",
                    oninput: move |e| f.write().note = e.value(),
                }
            }
            div { class: "form-actions",
                Link { to: cancel_to, class: "btn".to_string(), {app.t("cancel")} }
                button { class: "btn btn-primary", r#type: "submit", disabled: dup_msg.is_some() || is_busy, {app.t("save")} }
            }
        }
    }
}

/// Chi tiết khách hàng: thông tin, các deal, lịch sử hoạt động.
#[component]
pub fn CustomerDetail(id: Id) -> Element {
    let app = use_app();
    let mut confirm = use_signal(|| false);
    let Some(me) = app.me() else { return rsx! {} };
    let admin = me.role == Role::Admin;
    let today = app.today;

    let data = {
        let db = app.db.read();
        db.customer(id)
            .filter(|c| db.can_see(&me, c))
            .cloned()
            .map(|c| {
                let owner = db.user_name(c.owner);
                let deals: Vec<(Deal, i32)> = db
                    .deals_of(id)
                    .into_iter()
                    .map(|d| {
                        let s = if db.is_stale(&d, today) {
                            db.stale_days(&d, today)
                        } else {
                            0
                        };
                        (d, s)
                    })
                    .collect();
                let acts: Vec<(Activity, String, String)> = db
                    .acts_of(id)
                    .into_iter()
                    .map(|a| {
                        let by = db.user_name(a.by);
                        let dn = a
                            .did
                            .and_then(|d| db.deal(d))
                            .map(|d| d.name.clone())
                            .unwrap_or_default();
                        (a, by, dn)
                    })
                    .collect();
                (c, owner, deals, acts)
            })
    };
    let Some((c, owner, deals, acts)) = data else {
        return rsx! { NoAccess {} };
    };
    let empty = app.t("empty_value");
    let or_empty = |s: &str| {
        if s.is_empty() {
            empty.clone()
        } else {
            s.to_string()
        }
    };
    let info: Vec<(String, String)> = vec![
        (app.t("zalo"), or_empty(&c.zalo)),
        (app.t("email"), or_empty(&c.email)),
        (app.t("addr"), or_empty(&c.addr)),
        (app.t("source"), app.t(c.source.key())),
        (app.t("note"), or_empty(&c.note)),
    ];
    let tel = format!("tel:{}", c.phone);
    let cname = c.name.clone();

    rsx! {
        BackLink { to: Route::Customers {}, label: app.t("nav_cust") }
        div { class: "page-head",
            div {
                h1 { class: "page-title", "{c.name}" }
                div { class: "page-sub", {app.tf("owner_line", &[("o", owner.clone())])} }
            }
            div { class: "spacer" }
            div { class: "head-actions",
                Link { to: Route::ActivityNew { id }, class: "btn btn-primary desktop-only".to_string(), {app.t("log_act")} }
                Link { to: Route::DealNew { id }, class: "btn".to_string(), {app.t("add_deal")} }
                Link { to: Route::CustomerEdit { id }, class: "btn".to_string(), {app.t("edit")} }
                if admin {
                    button { class: "btn btn-danger", onclick: move |_| confirm.set(true), {app.t("del")} }
                }
            }
        }
        div { class: "grid-1-2",
            div { class: "stack",
                section { class: "card",
                    h2 { class: "card-title", {app.t("info")} }
                    div { class: "info-item",
                        div { class: "info-label", {app.t("phone")} }
                        a { class: "info-value link tabular", href: tel,
                            span { class: "icon", dangerous_inner_html: ICON_PHONE }
                            "{c.phone}"
                        }
                    }
                    for (k , v) in info {
                        div { class: "info-item", key: "{k}",
                            div { class: "info-label", "{k}" }
                            div { class: "info-value", "{v}" }
                        }
                    }
                }
                section { class: "card",
                    h2 { class: "card-title", {app.t("deals_of")} }
                    if deals.is_empty() {
                        p { class: "empty", {app.t("no_deals")} }
                    }
                    for (d , stale) in deals {
                        Link {
                            key: "{d.id}",
                            to: Route::DealEdit { id: d.id },
                            class: if stale > 0 { "deal-item warn".to_string() } else { "deal-item".to_string() },
                            div { class: "deal-top",
                                span { class: "row-title", "{d.name}" }
                                span { class: "tabular strong", {app.money(d.value)} }
                            }
                            StageBar { stage: d.stage }
                            div { class: "chips-row",
                                StageChip { stage: d.stage }
                                if stale > 0 {
                                    StaleChip { days: stale }
                                }
                                span { class: "row-sub", {app.t("close_short")} ": " {fmt_date(d.close)} }
                            }
                        }
                    }
                }
            }
            section { class: "card",
                h2 { class: "card-title", {app.t("history")} }
                if acts.is_empty() {
                    p { class: "empty", {app.t("no_acts")} }
                }
                ol { class: "timeline",
                    for (a , by , dn) in acts {
                        li { class: "tl-item", key: "{a.id}",
                            div { class: "tl-head",
                                span { class: "strong", {app.t(a.kind.key())} }
                                span { class: "row-sub", " · " {fmt_date(a.date)} " · {by}" }
                                if !dn.is_empty() {
                                    span { class: "row-sub", " · {dn}" }
                                }
                            }
                            div { class: "tl-note", "{a.note}" }
                            if let Some(n) = a.next {
                                span { class: if n < today { "chip chip-overdue" } else if n == today { "chip chip-today" } else { "chip chip-neutral" },
                                    {app.tf("next_contact", &[("d", fmt_date(n))])}
                                }
                            }
                        }
                    }
                }
            }
        }
        div { class: "sticky-cta mobile-only",
            Link { to: Route::ActivityNew { id }, class: "btn btn-primary btn-cta".to_string(), {app.t("log_act")} }
        }
        if *confirm.read() {
            div { class: "overlay", onclick: move |_| confirm.set(false),
                div {
                    class: "dialog",
                    role: "alertdialog",
                    aria_modal: "true",
                    onclick: move |e| e.stop_propagation(),
                    p { {app.tf("del_q", &[("c", cname.clone())])} }
                    div { class: "form-actions",
                        button { class: "btn", onclick: move |_| confirm.set(false), {app.t("cancel")} }
                        button {
                            class: "btn btn-danger-solid",
                            onclick: move |_| {
                                confirm.set(false);
                                spawn(async move {
                                    match api::delete("customers", &format!("id=eq.{id}")).await {
                                        Ok(()) => {
                                            let mut db = app.db;
                                            db.write().delete_customer(id);
                                            app.notify(app.t("deleted"));
                                            navigator().push(Route::Customers {});
                                        }
                                        Err(e) => app.api_error(&e),
                                    }
                                });
                            },
                            {app.t("del")}
                        }
                    }
                }
            }
        }
    }
}

// ======================= UNIT TEST =======================
// Kiểm tra quy tắc số điện thoại hợp lệ khi thêm/sửa khách.
// Chạy bằng lệnh: cargo test
#[cfg(test)]
mod tests {
    use super::*;

    /// Số di động 10 số và số bàn 10 số là hợp lệ.
    #[test]
    fn sdt_hop_le() {
        assert!(phone_ok("0905555401"));
        assert!(phone_ok("0285551402"));
    }

    /// Hợp lệ khi có từ 8 đến 12 chữ số: 7 số là quá ngắn, 13 số là quá dài.
    #[test]
    fn sdt_tu_8_den_12_so() {
        assert!(!phone_ok("0905555"));
        assert!(phone_ok("09055554"));
        assert!(phone_ok("090555540123"));
        assert!(!phone_ok("0905555401234"));
    }

    /// Có chữ cái hoặc ký tự lạ thì không hợp lệ.
    /// (Khoảng trắng và +84 được làm sạch trước khi kiểm tra, xem util.rs.)
    #[test]
    fn sdt_co_chu_thi_khong_hop_le() {
        assert!(!phone_ok("09055554ab"));
        assert!(!phone_ok(""));
        assert!(phone_ok(&normalize_phone("+84 905 555 401")));
    }
}
