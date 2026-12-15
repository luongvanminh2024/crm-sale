use crate::api::{self, CustomerRow, ProfileRow};
use crate::prelude::*;

/// Một khách hàng, các deal của khách (giai đoạn, số ngày bị bỏ quên) và hoạt động gần nhất.
type CustomerDeals = (Customer, Vec<(Stage, i32)>, String);

/// Trang tổng quan admin.
#[component]
pub fn Dashboard() -> Element {
    let app = use_app();
    if !app.is_admin() {
        return rsx! { NoAccess {} };
    }
    let today = app.today;
    let month = year_month(today);

    let (pipe, max_v, open_v, won_month, stale, results, total_cust) = {
        let db = app.db.read();
        let pipe: Vec<(Stage, usize, u64)> = Stage::ALL
            .into_iter()
            .map(|s| {
                let ds: Vec<&Deal> = db.deals.iter().filter(|d| d.stage == s).collect();
                (s, ds.len(), ds.iter().map(|d| d.value).sum())
            })
            .collect();
        let max_v = pipe.iter().map(|p| p.2).max().unwrap_or(1).max(1);
        let open_v: u64 = db
            .deals
            .iter()
            .filter(|d| !d.stage.is_closed())
            .map(|d| d.value)
            .sum();
        let won_this_month = |d: &Deal| d.stage == Stage::Won && year_month(d.updated) == month;
        let won_month: u64 = db
            .deals
            .iter()
            .filter(|d| won_this_month(d))
            .map(|d| d.value)
            .sum();
        let mut stale: Vec<(Deal, String, String, i32)> = db
            .deals
            .iter()
            .filter(|d| db.is_stale(d, today))
            .map(|d| {
                let c = db.customer(d.cid);
                (
                    d.clone(),
                    c.map(|c| c.name.clone()).unwrap_or_default(),
                    c.map(|c| db.user_name(c.owner)).unwrap_or_default(),
                    db.stale_days(d, today),
                )
            })
            .collect();
        stale.sort_by_key(|d| std::cmp::Reverse(d.3));
        let results: Vec<(User, usize, u64)> = db
            .staff()
            .into_iter()
            .map(|u| {
                let won: Vec<&Deal> = db
                    .deals
                    .iter()
                    .filter(|d| {
                        won_this_month(d)
                            && db.customer(d.cid).map(|c| c.owner == u.id).unwrap_or(false)
                    })
                    .collect();
                let n = won.len();
                let v = won.iter().map(|d| d.value).sum();
                (u, n, v)
            })
            .collect();
        (
            pipe,
            max_v,
            open_v,
            won_month,
            stale,
            results,
            db.customers.len(),
        )
    };

    rsx! {
        div { class: "page-head",
            div {
                h1 { class: "page-title", {app.t("dash_t")} }
                div { class: "page-sub", {app.tf("dash_sub", &[("d", fmt_date(today))])} }
            }
        }
        div { class: "metrics",
            Metric { label: app.t("open_v"), value: app.money(open_v), tone: "" }
            Metric { label: app.t("won_month"), value: app.money(won_month), tone: "success" }
            Metric { label: app.t("team_stale_n"), value: stale.len().to_string(), tone: if stale.is_empty() { "" } else { "stale" } }
            Metric { label: app.t("total_cust"), value: total_cust.to_string(), tone: "" }
        }
        div { class: "grid-3-2",
            div { class: "stack",
                section { class: "card",
                    h2 { class: "card-title", {app.t("pipe")} }
                    for (s , n , v) in pipe {
                        div { class: "bar-row", key: "{s.key()}",
                            div { class: "bar-label",
                                StageChip { stage: s }
                                span { class: "row-sub", {app.tf("deals_n", &[("n", n.to_string())])} }
                            }
                            div { class: "bar-track",
                                span { class: "bar-fill", style: format!("width:{}%", v * 100 / max_v) }
                            }
                            div { class: "num strong", {app.money(v)} }
                        }
                    }
                }
                section { class: "card flush",
                    h2 { class: "card-title pad", {app.t("month_res")} }
                    div { class: "table-wrap",
                        table {
                            thead {
                                tr {
                                    th { {app.t("staff")} }
                                    th { class: "num", {app.t("won_n")} }
                                    th { class: "num", {app.t("won_v")} }
                                }
                            }
                            tbody {
                                for (u , n , v) in results {
                                    tr {
                                        key: "{u.id}",
                                        class: "click",
                                        onclick: move |_| {
                                            navigator().push(Route::StaffDetail { id: u.id });
                                        },
                                        td {
                                            div { class: "person",
                                                span { class: "avatar sm", {initials(&u.name)} }
                                                span { class: "row-title", "{u.name}" }
                                            }
                                        }
                                        td { class: "num", "{n}" }
                                        td { class: "num", {app.money(v)} }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            section { class: "card",
                h2 { class: "card-title",
                    {app.t("team_stale")}
                    span { class: "chip chip-neutral", "{stale.len()}" }
                }
                if stale.is_empty() {
                    p { class: "empty", {app.t("no_stale")} }
                }
                for (d , cname , owner , days) in stale {
                    Link {
                        key: "{d.id}",
                        to: Route::CustomerDetail { id: d.cid },
                        class: "warn-card".to_string(),
                        div { class: "warn-main",
                            div { class: "row-title", "{d.name}" }
                            div { class: "row-sub", "{cname} · {owner}" }
                        }
                        StaleChip { days }
                    }
                }
            }
        }
    }
}

/// Danh sách nhân viên + tạo tài khoản + khóa / mở khóa.
#[component]
pub fn Staff() -> Element {
    let app = use_app();
    let mut new_name = use_signal(String::new);
    let mut new_email = use_signal(String::new);
    let mut tried = use_signal(|| false);
    if !app.is_admin() {
        return rsx! { NoAccess {} };
    }
    let rows: Vec<(User, usize)> = {
        let db = app.db.read();
        db.users
            .iter()
            .map(|u| {
                (
                    u.clone(),
                    db.customers.iter().filter(|c| c.owner == u.id).count(),
                )
            })
            .collect()
    };
    let show = *tried.read();
    let name_err = show && new_name.read().trim().is_empty();
    let email_val = new_email.read().trim().to_lowercase();
    let email_dup = app.db.read().users.iter().any(|u| u.email == email_val);
    let email_err = if show && !(email_val.contains('@') && email_val.contains('.')) {
        Some(app.t("err_email"))
    } else if show && email_dup {
        Some(app.t("err_email_dup"))
    } else {
        None
    };

    let create = move |e: FormEvent| {
        e.prevent_default();
        tried.set(true);
        let n = new_name.read().trim().to_string();
        let m = new_email.read().trim().to_lowercase();
        let dup = app.db.read().users.iter().any(|u| u.email == m);
        if n.is_empty() || !(m.contains('@') && m.contains('.')) || dup {
            return;
        }
        // Tạo tài khoản cần chìa khóa quản trị, chỉ được nằm trên máy chủ (Edge Function, bước 5 của plan.md).
        app.notify(app.t("acc_need_server"));
    };

    rsx! {
        div { class: "page-head",
            h1 { class: "page-title", {app.t("staff_t")} }
        }
        div { class: "card flush", style: "margin-bottom:24px",
            div { class: "table-wrap",
                table {
                    thead {
                        tr {
                            th { {app.t("full_name")} }
                            th { {app.t("email")} }
                            th { {app.t("role")} }
                            th { class: "num", {app.t("cust_n")} }
                            th { {app.t("status")} }
                            th {}
                        }
                    }
                    tbody {
                        for (u , n) in rows {
                            tr { key: "{u.id}",
                                td {
                                    div { class: "person",
                                        span { class: "avatar sm", {initials(&u.name)} }
                                        if u.role == Role::Staff {
                                            Link { to: Route::StaffDetail { id: u.id }, class: "row-title link".to_string(), "{u.name}" }
                                        } else {
                                            span { class: "row-title", "{u.name}" }
                                        }
                                    }
                                }
                                td { class: "muted", "{u.email}" }
                                td { {app.t(if u.role == Role::Admin { "role_admin" } else { "role_staff" })} }
                                td { class: "num",
                                    if u.role == Role::Staff {
                                        "{n}"
                                    }
                                }
                                td {
                                    if u.active {
                                        span { class: "chip chip-s4", {app.t("active")} }
                                    } else {
                                        span { class: "chip chip-overdue", {app.t("locked")} }
                                    }
                                }
                                td { class: "num",
                                    if u.role == Role::Staff {
                                        button {
                                            class: "btn btn-sm",
                                            onclick: move |_| {
                                                let uid = u.id;
                                                let active = !u.active;
                                                spawn(async move {
                                                    let body = serde_json::json!({ "active": active });
                                                    match api::update::<_, ProfileRow>("profiles", &format!("id=eq.{uid}"), &body).await {
                                                        Ok(rows) if !rows.is_empty() => {
                                                            let mut db = app.db;
                                                            let mut w = db.write();
                                                            if let Some(x) = w.users.iter_mut().find(|x| x.id == uid) {
                                                                x.active = active;
                                                            }
                                                        }
                                                        Ok(_) => app.notify(app.t("err_save")),
                                                        Err(e) => app.api_error(&e),
                                                    }
                                                });
                                            },
                                            {app.t(if u.active { "lock" } else { "unlock" })}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        form { class: "card form-card", onsubmit: create, novalidate: true,
            h2 { class: "card-title", {app.t("create_acc_t")} }
            div { class: "form-grid",
                div { class: "field",
                    label { r#for: "un", {app.t("full_name")} }
                    input {
                        id: "un",
                        class: if name_err { "input error" } else { "input" },
                        value: "{new_name}",
                        oninput: move |e| new_name.set(e.value()),
                    }
                    if name_err {
                        div { class: "field-error", {app.t("err_full_name")} }
                    }
                }
                div { class: "field",
                    label { r#for: "ue", {app.t("email")} }
                    input {
                        id: "ue",
                        class: if email_err.is_some() { "input error" } else { "input" },
                        r#type: "email",
                        value: "{new_email}",
                        oninput: move |e| new_email.set(e.value()),
                    }
                    if let Some(m) = email_err.clone() {
                        div { class: "field-error", "{m}" }
                    }
                }
            }
            p { class: "hint", {app.t("create_acc_hint")} }
            div { class: "form-actions",
                button { class: "btn btn-primary", r#type: "submit", {app.t("create_acc")} }
            }
        }
    }
}

/// Khách do một nhân viên phụ trách.
#[component]
pub fn StaffDetail(id: Id) -> Element {
    let app = use_app();
    if !app.is_admin() {
        return rsx! { NoAccess {} };
    }
    let today = app.today;
    let data = {
        let db = app.db.read();
        db.user(id).cloned().map(|u| {
            let list: Vec<CustomerDeals> = db
                .customers
                .iter()
                .filter(|c| c.owner == id)
                .map(|c| {
                    let deals = db
                        .deals_of(c.id)
                        .iter()
                        .map(|d| {
                            (
                                d.stage,
                                if db.is_stale(d, today) {
                                    db.stale_days(d, today)
                                } else {
                                    0
                                },
                            )
                        })
                        .collect();
                    let last = match db.last_activity(c.id) {
                        Some(a) => format!("{} · {}", fmt_date(a.date), app.t(a.kind.key())),
                        None => app.t("none"),
                    };
                    (c.clone(), deals, last)
                })
                .collect();
            (u, list)
        })
    };
    let Some((u, list)) = data else {
        return rsx! { NoAccess {} };
    };
    let n = list.len();

    rsx! {
        BackLink { to: Route::Staff {}, label: app.t("staff_t") }
        div { class: "page-head",
            div {
                h1 { class: "page-title", {app.tf("cust_of", &[("n", u.name.clone())])} }
                div { class: "page-sub", "{u.email} · " {app.tf("cust_count", &[("n", n.to_string())])} }
            }
            div { class: "spacer" }
            button {
                class: "btn",
                onclick: move |_| {
                    let mut f = app.tr_from;
                    f.set(id);
                    navigator().push(Route::Transfer {});
                },
                {app.t("nav_transfer")}
            }
        }
        div { class: "card flush",
            div { class: "table-wrap",
                table {
                    thead {
                        tr {
                            th { {app.t("name")} }
                            th { {app.t("phone")} }
                            th { {app.t("deals_col")} }
                            th { {app.t("last_act")} }
                        }
                    }
                    tbody {
                        if list.is_empty() {
                            tr {
                                td { colspan: "4", class: "empty", {app.t("no_cust")} }
                            }
                        }
                        for (c , deals , last) in list {
                            tr {
                                key: "{c.id}",
                                class: "click",
                                onclick: move |_| {
                                    navigator().push(Route::CustomerDetail { id: c.id });
                                },
                                td { div { class: "row-title", "{c.name}" } }
                                td { class: "tabular nowrap", "{c.phone}" }
                                td {
                                    div { class: "chips-row",
                                        if deals.is_empty() {
                                            span { class: "muted", {app.t("none")} }
                                        }
                                        for (i , (s , stale)) in deals.into_iter().enumerate() {
                                            StageChip { key: "s{i}", stage: s }
                                            if stale > 0 {
                                                StaleChip { key: "x{i}", days: stale }
                                            }
                                        }
                                    }
                                }
                                td { class: "muted", "{last}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Chuyển một hoặc nhiều khách sang nhân viên khác.
#[component]
pub fn Transfer() -> Element {
    let app = use_app();
    let mut picked = use_signal(Vec::<Id>::new);
    let mut to = use_signal(|| None::<Id>);
    if !app.is_admin() {
        return rsx! { NoAccess {} };
    }
    let from = *app.tr_from.read();
    let (staff, list) = {
        let db = app.db.read();
        let list: Vec<Customer> = db
            .customers
            .iter()
            .filter(|c| c.owner == from)
            .cloned()
            .collect();
        (db.staff(), list)
    };
    let targets: Vec<User> = staff
        .iter()
        .filter(|u| u.id != from && u.active)
        .cloned()
        .collect();
    let to_id = to
        .read()
        .filter(|t| targets.iter().any(|u| u.id == *t))
        .or(targets.first().map(|u| u.id));
    let sel: Vec<Id> = picked
        .read()
        .iter()
        .copied()
        .filter(|i| list.iter().any(|c| c.id == *i))
        .collect();
    let n = sel.len();
    let all_ids: Vec<Id> = list.iter().map(|c| c.id).collect();
    let all_on = !list.is_empty() && n == list.len();

    rsx! {
        div { class: "page-head",
            div {
                h1 { class: "page-title", {app.t("tr_t")} }
                div { class: "page-sub", {app.t("tr_sub")} }
            }
        }
        div { class: "card form-card",
            div { class: "form-grid",
                div { class: "field",
                    label { r#for: "trf", {app.t("tr_from")} }
                    select {
                        id: "trf",
                        class: "input select",
                        onchange: move |e| {
                            if let Ok(v) = e.value().parse::<Id>() {
                                let mut f = app.tr_from;
                                f.set(v);
                                picked.set(Vec::new());
                            }
                        },
                        for u in staff.clone() {
                            option { key: "{u.id}", value: "{u.id}", selected: u.id == from, "{u.name}" }
                        }
                    }
                }
                div { class: "field",
                    label { r#for: "trt", {app.t("tr_to")} }
                    select {
                        id: "trt",
                        class: "input select",
                        onchange: move |e| to.set(e.value().parse::<Id>().ok()),
                        for u in targets.clone() {
                            option { key: "{u.id}", value: "{u.id}", selected: Some(u.id) == to_id, "{u.name}" }
                        }
                    }
                    if targets.is_empty() {
                        div { class: "field-error", {app.t("tr_no_to")} }
                    }
                }
            }
            div { class: "field",
                span { class: "label", {app.t("tr_pick")} }
                if list.is_empty() {
                    p { class: "empty", {app.t("no_cust")} }
                } else {
                    label { class: "check-row all",
                        input {
                            r#type: "checkbox",
                            checked: all_on,
                            onchange: move |_| {
                                if all_on {
                                    picked.set(Vec::new());
                                } else {
                                    picked.set(all_ids.clone());
                                }
                            },
                        }
                        span { class: "strong", {app.t("tr_all")} }
                    }
                    for c in list {
                        label { class: "check-row", key: "{c.id}",
                            input {
                                r#type: "checkbox",
                                checked: sel.contains(&c.id),
                                onchange: move |_| {
                                    let mut p = picked.write();
                                    if let Some(pos) = p.iter().position(|x| *x == c.id) {
                                        p.remove(pos);
                                    } else {
                                        p.push(c.id);
                                    }
                                },
                            }
                            span { class: "check-main",
                                span { class: "row-title", "{c.name}" }
                                span { class: "row-sub tabular", "{c.phone}" }
                            }
                        }
                    }
                }
            }
            div { class: "form-actions sticky-mobile",
                button {
                    class: "btn btn-primary",
                    disabled: n == 0 || to_id.is_none(),
                    onclick: move |_| {
                        let Some(target) = to_id else { return };
                        let ids = sel.clone();
                        spawn(async move {
                            let list = ids.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
                            let body = serde_json::json!({ "owner_id": target });
                            match api::update::<_, CustomerRow>("customers", &format!("id=in.({list})"), &body).await {
                                Ok(rows) => {
                                    let done: Vec<Id> = rows.iter().map(|r| r.id).collect();
                                    let mut db = app.db;
                                    {
                                        let mut w = db.write();
                                        for c in w.customers.iter_mut() {
                                            if done.contains(&c.id) {
                                                c.owner = target;
                                            }
                                        }
                                    }
                                    let tname = app.db.read().user_name(target);
                                    picked.set(Vec::new());
                                    app.notify(app.tf("tr_done", &[("n", done.len().to_string()), ("o", tname)]));
                                }
                                Err(e) => app.api_error(&e),
                            }
                        });
                    },
                    {app.tf("tr_btn", &[("n", n.to_string())])}
                }
            }
        }
    }
}
