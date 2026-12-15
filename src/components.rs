//! Các mảnh giao diện dùng lại nhiều nơi: khung app, menu, nhãn, thẻ số liệu...

use crate::prelude::*;

// Biểu tượng nét vẽ 2px, dùng màu chữ hiện tại.
pub const ICON_MENU: &str = r#"<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M4 6h16M4 12h16M4 18h16"/></svg>"#;
pub const ICON_PHONE: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M22 16.9v3a2 2 0 0 1-2.2 2 19.8 19.8 0 0 1-8.6-3.1 19.5 19.5 0 0 1-6-6A19.8 19.8 0 0 1 2.1 4.2 2 2 0 0 1 4.1 2h3a2 2 0 0 1 2 1.7c.1.9.4 1.8.7 2.7a2 2 0 0 1-.5 2.1L8 9.8a16 16 0 0 0 6 6l1.3-1.3a2 2 0 0 1 2.1-.4c.9.3 1.8.6 2.7.7a2 2 0 0 1 1.7 2z"/></svg>"#;
pub const ICON_PLUS: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg>"#;
pub const ICON_BACK: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 18l-6-6 6-6"/></svg>"#;
pub const ICON_NEXT: &str = r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18l6-6-6-6"/></svg>"#;

/// Thông báo nhỏ ở đáy màn hình, tự tắt sau 3 giây.
#[component]
pub fn ToastView() -> Element {
    let app = use_app();
    let toast = app.toast;
    use_effect(move || {
        if let Some((id, _)) = toast.read().clone() {
            spawn(async move {
                gloo_timers::future::TimeoutFuture::new(3200).await;
                let mut t = toast;
                if t.peek().as_ref().map(|x| x.0) == Some(id) {
                    t.set(None);
                }
            });
        }
    });
    let cur = toast.read().clone();
    match cur {
        Some((_, msg)) => rsx! {
            div { class: "toast", role: "status", "{msg}" }
        },
        None => rsx! {},
    }
}

/// Nút chuyển ngôn ngữ VI / EN.
#[component]
pub fn LangToggle() -> Element {
    let app = use_app();
    let l = app.lang();
    rsx! {
        div { class: "lang-toggle", role: "group", aria_label: app.t("lang_label"),
            button {
                class: if l == Lang::Vi { "on" } else { "" },
                aria_pressed: if l == Lang::Vi { "true" } else { "false" },
                onclick: move |_| app.set_lang(Lang::Vi),
                {app.t("lang_vi")}
            }
            button {
                class: if l == Lang::En { "on" } else { "" },
                aria_pressed: if l == Lang::En { "true" } else { "false" },
                onclick: move |_| app.set_lang(Lang::En),
                {app.t("lang_en")}
            }
        }
    }
}

fn section_of(r: &Route) -> &'static str {
    match r {
        Route::Home {} => "home",
        Route::Dashboard {} => "dash",
        Route::Customers {}
        | Route::CustomerNew {}
        | Route::CustomerDetail { .. }
        | Route::CustomerEdit { .. }
        | Route::DealNew { .. }
        | Route::ActivityNew { .. } => "cust",
        Route::Deals {} | Route::DealEdit { .. } => "deals",
        Route::Staff {} | Route::StaffDetail { .. } => "staff",
        Route::Transfer {} => "transfer",
        Route::Import {} => "import",
        _ => "",
    }
}

/// Khung chung: menu trái (điện thoại: nút ☰), nút VI/EN, người đang đăng nhập, đăng xuất.
#[component]
pub fn Shell() -> Element {
    let app = use_app();
    let route = use_route::<Route>();
    use_effect(move || {
        if *app.phase.read() == Phase::SignedOut {
            navigator().replace(Route::Login {});
        }
    });
    if *app.phase.read() == Phase::Loading {
        return rsx! {
            div { class: "loading-screen", role: "status",
                span { class: "brand-mark", {app.t("brand_short")} }
                p { {app.t("loading")} }
            }
        };
    }
    let Some(me) = app.me() else {
        return rsx! {};
    };
    let admin = me.role == Role::Admin;
    let mut menu_open = app.menu_open;
    let section = section_of(&route);

    let main_items: Vec<(Route, &str, &str)> = if admin {
        vec![
            (Route::Dashboard {}, "nav_dash", "dash"),
            (Route::Customers {}, "nav_cust", "cust"),
            (Route::Deals {}, "nav_deals", "deals"),
        ]
    } else {
        vec![
            (Route::Home {}, "nav_home", "home"),
            (Route::Customers {}, "nav_cust", "cust"),
            (Route::Deals {}, "nav_deals", "deals"),
        ]
    };
    let admin_items: Vec<(Route, &str, &str)> = vec![
        (Route::Staff {}, "nav_staff", "staff"),
        (Route::Transfer {}, "nav_transfer", "transfer"),
        (Route::Import {}, "nav_import", "import"),
    ];
    let role_label = app.t(if admin { "role_admin" } else { "role_staff" });
    let initials = initials(&me.name);
    let open = *menu_open.read();

    rsx! {
        div { class: if open { "app menu-open" } else { "app" },
            aside { class: "sidebar", id: "sidebar",
                div { class: "brand",
                    span { class: "brand-mark", {app.t("brand_short")} }
                    span { {app.t("app")} }
                }
                nav { class: "nav",
                    for (to , key , sec) in main_items {
                        NavItem { to, label: app.t(key), active: sec == section }
                    }
                    if admin {
                        div { class: "nav-group", {app.t("nav_admin_group")} }
                        for (to , key , sec) in admin_items {
                            NavItem { to, label: app.t(key), active: sec == section }
                        }
                    }
                }
                div { class: "side-user",
                    span { class: "avatar", "{initials}" }
                    div { class: "side-user-info",
                        div { class: "side-user-name", "{me.name}" }
                        div { class: "side-user-role", "{role_label} · {me.email}" }
                    }
                }
                button {
                    class: "side-logout",
                    onclick: move |_| {
                        menu_open.set(false);
                        spawn(async move {
                            app.sign_out().await;
                            navigator().replace(Route::Login {});
                        });
                    },
                    {app.t("logout")}
                }
            }
            div { class: "scrim", onclick: move |_| menu_open.set(false) }
            div { class: "main-col",
                header { class: "topbar",
                    button {
                        class: "ham",
                        aria_label: app.t("menu"),
                        aria_expanded: if open { "true" } else { "false" },
                        aria_controls: "sidebar",
                        onclick: move |_| menu_open.set(!open),
                        span { dangerous_inner_html: ICON_MENU }
                    }
                    span { class: "mobile-brand",
                        span { class: "brand-mark small", {app.t("brand_short")} }
                        {app.t("app")}
                    }
                    div { class: "spacer" }
                    LangToggle {}
                }
                main { class: if admin { "content wide" } else { "content" }, Outlet::<Route> {} }
            }
        }
    }
}

#[component]
fn NavItem(to: Route, label: String, active: bool) -> Element {
    let app = use_app();
    let mut m = app.menu_open;
    let cls = if active {
        "nav-item active"
    } else {
        "nav-item"
    };
    rsx! {
        div { onclick: move |_| m.set(false),
            Link { to, class: cls.to_string(), "{label}" }
        }
    }
}

/// Thẻ số liệu. `tone`: "", "danger", "stale", "success".
#[component]
pub fn Metric(label: String, value: String, tone: String) -> Element {
    let cls = format!("metric {tone}");
    rsx! {
        div { class: cls,
            div { class: "metric-label", "{label}" }
            div { class: "metric-value", "{value}" }
        }
    }
}

#[component]
pub fn StageChip(stage: Stage) -> Element {
    let app = use_app();
    let cls = format!("chip chip-{}", stage.key());
    rsx! {
        span { class: cls, {app.t(stage.key())} }
    }
}

/// Nhãn cam "Nằm im N ngày".
#[component]
pub fn StaleChip(days: i32) -> Element {
    let app = use_app();
    rsx! {
        span { class: "chip chip-stale", {app.tf("stale", &[("n", days.to_string())])} }
    }
}

/// Thanh giai đoạn 4 đoạn.
#[component]
pub fn StageBar(stage: Stage) -> Element {
    let app = use_app();
    let Some(step) = stage.step() else {
        return rsx! {};
    };
    rsx! {
        div { class: "stagebar", role: "img", aria_label: app.t(stage.key()),
            for i in 1..=4usize {
                span { key: "{i}", class: if i <= step { "on" } else { "" } }
            }
        }
    }
}

#[component]
pub fn BackLink(to: Route, label: String) -> Element {
    rsx! {
        Link { to, class: "back-link".to_string(),
            span { dangerous_inner_html: ICON_BACK }
            "{label}"
        }
    }
}

#[component]
pub fn NoAccess() -> Element {
    let app = use_app();
    rsx! {
        div { class: "card empty-state",
            p { {app.t("no_access")} }
        }
    }
}

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let app = use_app();
    let _ = segments;
    rsx! {
        div { class: "content",
            div { class: "card empty-state",
                p { {app.t("not_found")} }
                Link { to: Route::Login {}, class: "btn".to_string(), {app.t("go_home")} }
            }
        }
    }
}
