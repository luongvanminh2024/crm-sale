use crate::api::{self, ActivityRow};
use crate::prelude::*;

/// Form "Ghi hoạt động" dùng được bằng một tay trên điện thoại.
#[component]
pub fn ActivityNew(id: Id) -> Element {
    let app = use_app();
    let today = app.today;
    let mut kind = use_signal(|| ActType::Call);
    let mut date = use_signal(move || today);
    let mut next = use_signal(move || Some(today + 3));
    let open_deals: Vec<Deal> = app
        .db
        .read()
        .deals_of(id)
        .into_iter()
        .filter(|d| !d.stage.is_closed())
        .collect();
    let first_deal = open_deals.first().map(|d| d.id);
    let mut deal = use_signal(move || first_deal);
    let mut note = use_signal(String::new);
    let mut tried = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let Some(me) = app.me() else { return rsx! {} };

    let customer = {
        let db = app.db.read();
        db.customer(id).filter(|c| db.can_see(&me, c)).cloned()
    };
    let Some(customer) = customer else {
        return rsx! { NoAccess {} };
    };

    let cur_kind = *kind.read();
    let cur_next = *next.read();
    let note_err = *tried.read() && note.read().trim().is_empty();
    let quick: Vec<(&str, Option<Day>)> = vec![
        ("next_tomorrow", Some(today + 1)),
        ("next_3d", Some(today + 3)),
        ("next_1w", Some(today + 7)),
        ("next_none", None),
    ];
    let next_text = match cur_next {
        Some(d) => app.tf("next_on", &[("d", fmt_date(d))]),
        None => app.t("next_off"),
    };
    let date_iso = iso(*date.read());
    let next_iso = cur_next.map(iso).unwrap_or_default();
    let cur_deal = *deal.read();
    let req = app.t("req");
    let me_id = me.id;

    let save = move |e: FormEvent| {
        e.prevent_default();
        tried.set(true);
        if *busy.read() {
            return;
        }
        let n = note.read().trim().to_string();
        if n.is_empty() {
            return;
        }
        let a = Activity {
            id: 0,
            cid: id,
            did: *deal.read(),
            kind: *kind.read(),
            date: *date.read(),
            note: n,
            next: *next.read(),
            by: me_id,
        };
        busy.set(true);
        spawn(async move {
            let res = api::insert::<_, ActivityRow>("activities", &a.to_row()).await;
            busy.set(false);
            match res {
                Ok(rows) if !rows.is_empty() => {
                    let saved = Activity::from_row(rows[0].clone(), today);
                    let mut db = app.db;
                    db.write().acts.push(saved);
                    app.notify(app.t("saved"));
                    navigator().push(Route::CustomerDetail { id });
                }
                Ok(_) => app.notify(app.t("err_save")),
                Err(e) => app.api_error(&e),
            }
        });
    };

    rsx! {
        BackLink { to: Route::CustomerDetail { id }, label: customer.name.clone() }
        div { class: "page-head",
            div {
                h1 { class: "page-title", {app.t("new_act")} }
                div { class: "page-sub", "{customer.name} · {customer.phone}" }
            }
        }
        form { class: "card form-card", onsubmit: save, novalidate: true,
            div { class: "field",
                span { class: "label", {app.t("act_type")} }
                div { class: "choice-group big", role: "radiogroup", aria_label: app.t("act_type"),
                    for k in ActType::ALL {
                        button {
                            key: "{k.key()}",
                            r#type: "button",
                            class: if cur_kind == k { "choice big on" } else { "choice big" },
                            role: "radio",
                            aria_checked: if cur_kind == k { "true" } else { "false" },
                            onclick: move |_| kind.set(k),
                            {app.t(k.key())}
                        }
                    }
                }
            }
            div { class: "field",
                label { r#for: "anote", {app.t("act_note")} span { class: "req", " · {req}" } }
                textarea {
                    id: "anote",
                    class: if note_err { "input error" } else { "input" },
                    placeholder: app.t("act_note_ph"),
                    value: "{note}",
                    oninput: move |e| note.set(e.value()),
                }
                if note_err {
                    div { class: "field-error", {app.t("err_act_note")} }
                }
            }
            div { class: "field",
                span { class: "label", {app.t("act_next")} }
                div { class: "choice-group", role: "radiogroup", aria_label: app.t("act_next"),
                    for (key , val) in quick {
                        button {
                            key: "{key}",
                            r#type: "button",
                            class: if cur_next == val { "choice on" } else { "choice" },
                            role: "radio",
                            aria_checked: if cur_next == val { "true" } else { "false" },
                            onclick: move |_| next.set(val),
                            {app.t(key)}
                        }
                    }
                }
                div { class: if cur_next.is_some() { "next-preview" } else { "next-preview off" }, "{next_text}" }
            }
            div { class: "form-grid",
                div { class: "field",
                    label { r#for: "an2", {app.t("next_pick")} }
                    input {
                        id: "an2",
                        class: "input",
                        r#type: "date",
                        value: "{next_iso}",
                        oninput: move |e| next.set(parse_iso(&e.value())),
                    }
                }
                div { class: "field",
                    label { r#for: "ad", {app.t("act_date")} }
                    input {
                        id: "ad",
                        class: "input",
                        r#type: "date",
                        value: "{date_iso}",
                        oninput: move |e| {
                            if let Some(d) = parse_iso(&e.value()) {
                                date.set(d);
                            }
                        },
                    }
                }
                div { class: "field span-2",
                    label { r#for: "adl", {app.t("act_deal")} }
                    select {
                        id: "adl",
                        class: "input select",
                        onchange: move |e| deal.set(e.value().parse::<Id>().ok()),
                        option { value: "", selected: cur_deal.is_none(), {app.t("no_deal_opt")} }
                        for d in open_deals {
                            option { key: "{d.id}", value: "{d.id}", selected: cur_deal == Some(d.id), "{d.name}" }
                        }
                    }
                }
            }
            div { class: "form-actions sticky-mobile",
                Link { to: Route::CustomerDetail { id }, class: "btn".to_string(), {app.t("cancel")} }
                button { class: "btn btn-primary", r#type: "submit", disabled: *busy.read(), {app.t("save")} }
            }
        }
    }
}
