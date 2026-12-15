use crate::api::{self, DealRow};
use crate::prelude::*;

/// Danh sách deal dạng bảng, lọc theo giai đoạn, deal nằm im có nhãn cảnh báo.
#[component]
pub fn Deals() -> Element {
    let app = use_app();
    let mut filter = use_signal(|| None::<Stage>);
    let Some(me) = app.me() else { return rsx! {} };
    let admin = me.role == Role::Admin;
    let today = app.today;

    let (all, rows) = {
        let db = app.db.read();
        let all = db.visible_deals(&me);
        let f = *filter.read();
        let mut rows: Vec<(Deal, String, String, i32)> = all
            .iter()
            .filter(|d| f.map(|s| d.stage == s).unwrap_or(true))
            .map(|d| {
                let c = db.customer(d.cid);
                let cname = c.map(|c| c.name.clone()).unwrap_or_default();
                let owner = c.map(|c| db.user_name(c.owner)).unwrap_or_default();
                let s = if db.is_stale(d, today) {
                    db.stale_days(d, today)
                } else {
                    0
                };
                (d.clone(), cname, owner, s)
            })
            .collect();
        rows.sort_by(|a, b| b.3.cmp(&a.3).then(a.0.close.cmp(&b.0.close)));
        (all, rows)
    };
    let cur = *filter.read();
    let mut pills: Vec<(Option<Stage>, String, usize)> = vec![(None, app.t("all"), all.len())];
    for s in Stage::ALL {
        pills.push((
            Some(s),
            app.t(s.key()),
            all.iter().filter(|d| d.stage == s).count(),
        ));
    }

    rsx! {
        div { class: "page-head",
            h1 { class: "page-title", {app.t("nav_deals")} }
        }
        div { class: "filter-pills", role: "group", aria_label: app.t("stage"),
            for (s , label , n) in pills {
                button {
                    key: "{label}",
                    class: if cur == s { "filter-pill on" } else { "filter-pill" },
                    aria_pressed: if cur == s { "true" } else { "false" },
                    onclick: move |_| filter.set(s),
                    "{label} ({n})"
                }
            }
        }
        if rows.is_empty() {
            div { class: "card", p { class: "empty", {app.t("no_deals")} } }
        } else {
            div { class: "card flush desktop-only",
                div { class: "table-wrap",
                    table { class: "table-deals",
                        thead {
                            tr {
                                th { {app.t("deal_name")} }
                                th { {app.t("customer")} }
                                th { {app.t("stage")} }
                                if admin {
                                    th { {app.t("owner")} }
                                }
                                th { class: "num", {app.t("value_short")} }
                                th { {app.t("close_short")} }
                            }
                        }
                        tbody {
                            for (d , cname , owner , stale) in rows.clone() {
                                tr {
                                    key: "{d.id}",
                                    class: if stale > 0 { "click stale-row" } else { "click" },
                                    onclick: move |_| {
                                        navigator().push(Route::DealEdit { id: d.id });
                                    },
                                    td {
                                        div { class: "row-title", "{d.name}" }
                                        if stale > 0 {
                                            StaleChip { days: stale }
                                        }
                                    }
                                    td { "{cname}" }
                                    td { StageChip { stage: d.stage } }
                                    if admin {
                                        td { "{owner}" }
                                    }
                                    td { class: "num", {app.money(d.value)} }
                                    td { class: "tabular nowrap", {fmt_date(d.close)} }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "mobile-only",
                for (d , cname , owner , stale) in rows {
                    Link {
                        key: "{d.id}",
                        to: Route::DealEdit { id: d.id },
                        class: if stale > 0 { "m-card warn".to_string() } else { "m-card".to_string() },
                        div { class: "deal-top",
                            span { class: "row-title", "{d.name}" }
                            span { class: "tabular strong", {app.money(d.value)} }
                        }
                        div { class: "row-sub",
                            "{cname}"
                            if admin {
                                " · {owner}"
                            }
                        }
                        div { class: "chips-row",
                            StageChip { stage: d.stage }
                            if stale > 0 {
                                StaleChip { days: stale }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn DealNew(id: Id) -> Element {
    rsx! {
        DealForm { cid: id, deal: None }
    }
}

#[component]
pub fn DealEdit(id: Id) -> Element {
    let app = use_app();
    let cid = app.db.read().deal(id).map(|d| d.cid);
    match cid {
        Some(cid) => rsx! {
            DealForm { cid, deal: Some(id) }
        },
        None => rsx! {
            NoAccess {}
        },
    }
}

/// Form thêm / sửa deal.
#[component]
fn DealForm(cid: Id, deal: Option<Id>) -> Element {
    let app = use_app();
    let today = app.today;
    let existing = deal.and_then(|i| app.db.read().deal(i).cloned());
    let init = existing.clone();
    let mut name = use_signal({
        let v = init.as_ref().map(|d| d.name.clone()).unwrap_or_default();
        move || v
    });
    let mut stage = use_signal({
        let v = init.as_ref().map(|d| d.stage).unwrap_or(Stage::New);
        move || v
    });
    let mut value = use_signal({
        let v = init
            .as_ref()
            .map(|d| group_digits(d.value, '.'))
            .unwrap_or_default();
        move || v
    });
    let mut close = use_signal({
        let v = init.as_ref().map(|d| d.close).unwrap_or(today + 30);
        move || v
    });
    let mut tried = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let Some(me) = app.me() else { return rsx! {} };

    let customer = {
        let db = app.db.read();
        db.customer(cid).filter(|c| db.can_see(&me, c)).cloned()
    };
    let Some(customer) = customer else {
        return rsx! { NoAccess {} };
    };
    let name_err = *tried.read() && name.read().trim().is_empty();
    let title = app.t(if deal.is_some() {
        "edit_deal"
    } else {
        "new_deal"
    });
    let req = app.t("req");
    let cur_stage = *stage.read();
    let close_iso = iso(*close.read());

    let save = move |e: FormEvent| {
        e.prevent_default();
        tried.set(true);
        if *busy.read() {
            return;
        }
        let n = name.read().trim().to_string();
        if n.is_empty() {
            return;
        }
        let v: u64 = value
            .read()
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or(0);
        let d = Deal {
            id: 0,
            cid,
            name: n,
            stage: *stage.read(),
            value: v,
            close: *close.read(),
            created: today,
            updated: today,
        };
        busy.set(true);
        spawn(async move {
            let res = match deal {
                Some(i) => {
                    api::update::<_, DealRow>("deals", &format!("id=eq.{i}"), &d.to_row()).await
                }
                None => api::insert::<_, DealRow>("deals", &d.to_row()).await,
            };
            busy.set(false);
            match res {
                Ok(rows) if !rows.is_empty() => {
                    let saved = Deal::from_row(rows[0].clone(), today);
                    let mut db = app.db;
                    {
                        let mut w = db.write();
                        match w.deals.iter_mut().find(|x| x.id == saved.id) {
                            Some(x) => *x = saved,
                            None => w.deals.push(saved),
                        }
                    }
                    app.notify(app.t("saved"));
                    navigator().push(Route::CustomerDetail { id: cid });
                }
                Ok(_) => app.notify(app.t("err_save")),
                Err(e) => app.api_error(&e),
            }
        });
    };

    rsx! {
        BackLink { to: Route::CustomerDetail { id: cid }, label: customer.name.clone() }
        div { class: "page-head",
            h1 { class: "page-title", "{title}" }
        }
        form { class: "card form-card", onsubmit: save, novalidate: true,
            div { class: "field",
                span { class: "label", {app.t("customer")} }
                div { class: "strong", "{customer.name}" }
            }
            div { class: "field",
                label { r#for: "dn", {app.t("deal_name")} span { class: "req", " · {req}" } }
                input {
                    id: "dn",
                    class: if name_err { "input error" } else { "input" },
                    value: "{name}",
                    oninput: move |e| name.set(e.value()),
                }
                if name_err {
                    div { class: "field-error", {app.t("err_deal_name")} }
                }
            }
            div { class: "field",
                span { class: "label", {app.t("stage")} }
                div { class: "choice-group", role: "radiogroup", aria_label: app.t("stage"),
                    for s in Stage::ALL {
                        button {
                            key: "{s.key()}",
                            r#type: "button",
                            class: if cur_stage == s { "choice on" } else { "choice" },
                            role: "radio",
                            aria_checked: if cur_stage == s { "true" } else { "false" },
                            onclick: move |_| stage.set(s),
                            {app.t(s.key())}
                        }
                    }
                }
                StageBar { stage: cur_stage }
            }
            div { class: "form-grid",
                div { class: "field",
                    label { r#for: "dv", {app.t("value")} }
                    input {
                        id: "dv",
                        class: "input tabular",
                        inputmode: "numeric",
                        value: "{value}",
                        oninput: move |e| {
                            let digits: String = e.value().chars().filter(|c| c.is_ascii_digit()).collect();
                            let v = digits.parse::<u64>().map(|n| group_digits(n, '.')).unwrap_or_default();
                            value.set(v);
                        },
                    }
                }
                div { class: "field",
                    label { r#for: "dc", {app.t("close")} }
                    input {
                        id: "dc",
                        class: "input",
                        r#type: "date",
                        value: "{close_iso}",
                        oninput: move |e| {
                            if let Some(d) = parse_iso(&e.value()) {
                                close.set(d);
                            }
                        },
                    }
                }
            }
            div { class: "form-actions sticky-mobile",
                Link { to: Route::CustomerDetail { id: cid }, class: "btn".to_string(), {app.t("cancel")} }
                button { class: "btn btn-primary", r#type: "submit", disabled: *busy.read(), {app.t("save")} }
            }
        }
    }
}
