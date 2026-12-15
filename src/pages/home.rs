use crate::prelude::*;

/// Trang chủ của nhân viên: việc hôm nay, trễ hẹn, deal nằm im.
#[component]
pub fn Home() -> Element {
    let app = use_app();
    let Some(me) = app.me() else { return rsx! {} };
    let today = app.today;

    let (tasks, stale) = {
        let db = app.db.read();
        let tasks = db.tasks(&me, today);
        let mut stale: Vec<(Deal, String, i32)> = db
            .visible_deals(&me)
            .into_iter()
            .filter(|d| db.is_stale(d, today))
            .map(|d| {
                let s = db.stale_days(&d, today);
                let cname = db
                    .customer(d.cid)
                    .map(|c| c.name.clone())
                    .unwrap_or_default();
                (d, cname, s)
            })
            .collect();
        stale.sort_by_key(|d| std::cmp::Reverse(d.2));
        (tasks, stale)
    };
    let overdue = tasks
        .iter()
        .filter(|(_, a)| a.next.map(|n| n < today).unwrap_or(false))
        .count();

    rsx! {
        div { class: "page-head",
            div {
                h1 { class: "page-title", {app.tf("hello", &[("n", me.name.clone())])} }
                div { class: "page-sub", {app.tf("hello_sub", &[("d", fmt_date(today))])} }
            }
        }
        div { class: "metrics",
            Metric { label: app.t("m_tasks"), value: tasks.len().to_string(), tone: "" }
            Metric { label: app.t("m_overdue"), value: overdue.to_string(), tone: if overdue > 0 { "danger" } else { "" } }
            Metric { label: app.t("m_stale"), value: stale.len().to_string(), tone: if stale.is_empty() { "" } else { "stale" } }
        }
        div { class: "grid-3-2",
            section { class: "card",
                h2 { class: "card-title",
                    {app.t("today_tasks")}
                    span { class: "chip chip-neutral", "{tasks.len()}" }
                }
                if tasks.is_empty() {
                    p { class: "empty", {app.t("no_tasks")} }
                }
                for (c , a) in tasks {
                    TaskRow { key: "{c.id}", customer: c, activity: a }
                }
            }
            section { class: "card",
                h2 { class: "card-title",
                    {app.t("my_stale")}
                    span { class: "chip chip-neutral", "{stale.len()}" }
                }
                if stale.is_empty() {
                    p { class: "empty", {app.t("no_stale")} }
                }
                for (d , cname , days) in stale {
                    Link {
                        key: "{d.id}",
                        to: Route::CustomerDetail { id: d.cid },
                        class: "warn-card".to_string(),
                        div { class: "warn-main",
                            div { class: "row-title", "{d.name}" }
                            div { class: "row-sub", "{cname} · " {app.t(d.stage.key())} }
                        }
                        StaleChip { days }
                    }
                }
            }
        }
    }
}

/// Hàng "việc cần làm": vạch màu bên trái, tên, nhãn, SĐT/ghi chú, nút Gọi và Ghi lại.
#[component]
pub fn TaskRow(customer: Customer, activity: Activity) -> Element {
    let app = use_app();
    let next = activity.next.unwrap_or(app.today);
    let late = app.today - next;
    let tel = format!("tel:{}", customer.phone);
    let kind = app.t(activity.kind.key());
    rsx! {
        div { class: if late > 0 { "task overdue" } else { "task" },
            div { class: "task-main",
                div { class: "task-name",
                    Link { to: Route::CustomerDetail { id: customer.id }, class: "row-title link-plain".to_string(), "{customer.name}" }
                    if late > 0 {
                        span { class: "chip chip-overdue", {app.tf("overdue", &[("n", late.to_string())])} }
                    } else {
                        span { class: "chip chip-today", {app.t("due_today")} }
                    }
                }
                div { class: "row-sub", "{customer.phone} · {kind}: {activity.note}" }
            }
            div { class: "task-actions",
                a { class: "btn btn-sm", href: tel,
                    span { class: "icon", dangerous_inner_html: ICON_PHONE }
                    {app.t("call")}
                }
                Link { to: Route::ActivityNew { id: customer.id }, class: "btn btn-sm".to_string(), {app.t("log_short")} }
            }
        }
    }
}
