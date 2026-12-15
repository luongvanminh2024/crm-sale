use crate::api;
use crate::prelude::*;

/// Màn hình đăng nhập (Supabase Auth: email + mật khẩu).
#[component]
pub fn Login() -> Element {
    let app = use_app();
    let mut email = use_signal(String::new);
    let mut pass = use_signal(String::new);
    let mut err = use_signal(|| None::<String>);
    let mut info = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    // Đã đăng nhập sẵn (mở lại trang): vào thẳng trang đầu.
    use_effect(move || {
        if *app.phase.read() == Phase::Ready {
            navigator().replace(if app.is_admin() {
                Route::Dashboard {}
            } else {
                Route::Home {}
            });
        }
    });

    let submit = move |e: FormEvent| {
        e.prevent_default();
        if *busy.read() {
            return;
        }
        let mail = email.read().trim().to_lowercase();
        let pw = pass.read().clone();
        if mail.is_empty() || pw.is_empty() {
            err.set(Some(app.t("login_err")));
            return;
        }
        busy.set(true);
        err.set(None);
        info.set(None);
        spawn(async move {
            match api::sign_in(&mail, &pw).await {
                Err(e) => {
                    e.log();
                    let key = match e.status {
                        0 => "err_network",
                        400 | 401 => "login_err",
                        _ => "err_server",
                    };
                    err.set(Some(app.t(key)));
                }
                Ok(_) => match app.start().await {
                    StartResult::Ok { admin } => {
                        pass.set(String::new());
                        navigator().replace(if admin {
                            Route::Dashboard {}
                        } else {
                            Route::Home {}
                        });
                    }
                    StartResult::NoProfile => err.set(Some(app.t("login_no_profile"))),
                    StartResult::Failed(e) => {
                        e.log();
                        err.set(Some(app.t("err_server")));
                    }
                },
            }
            busy.set(false);
        });
    };

    let forgot = move |_| {
        let mail = email.read().trim().to_lowercase();
        if !mail.contains('@') {
            err.set(Some(app.t("forgot_need_email")));
            return;
        }
        err.set(None);
        spawn(async move {
            match api::recover(&mail).await {
                Ok(()) => info.set(Some(app.t("forgot_sent"))),
                Err(e) => {
                    e.log();
                    err.set(Some(app.t(if e.status == 429 {
                        "err_too_many"
                    } else {
                        "err_server"
                    })));
                }
            }
        });
    };

    let pipe = [
        (Stage::New, 92),
        (Stage::Quoted, 70),
        (Stage::Negotiating, 46),
        (Stage::Won, 28),
    ];
    let has_err = err.read().is_some();
    let is_busy = *busy.read();

    rsx! {
        div { class: "login",
            div { class: "login-side",
                div { class: "brand",
                    span { class: "brand-mark", {app.t("brand_short")} }
                    span { {app.t("app")} }
                }
                h1 { class: "login-title", {app.t("app")} }
                p { class: "login-lead", {app.t("login_side")} }
                div { class: "login-pipe", aria_hidden: "true",
                    for (stage , w) in pipe {
                        div { class: "pipe-row", key: "{stage.key()}",
                            span { class: "pipe-bar", style: "width:{w}%" }
                            span { class: "pipe-label", {app.t(stage.key())} }
                        }
                    }
                }
            }
            div { class: "login-form-wrap",
                form { class: "card login-card", onsubmit: submit, novalidate: true,
                    div { class: "login-head",
                        h2 { class: "page-title", {app.t("login_t")} }
                        LangToggle {}
                    }
                    if !api::configured() {
                        p { class: "field-error", role: "alert", {app.t("err_config")} }
                    }
                    div { class: "field",
                        label { r#for: "le", {app.t("email")} }
                        input {
                            id: "le",
                            class: if has_err { "input error" } else { "input" },
                            r#type: "email",
                            autocomplete: "username",
                            value: "{email}",
                            oninput: move |e| email.set(e.value()),
                        }
                    }
                    div { class: "field",
                        label { r#for: "lp", {app.t("pass")} }
                        input {
                            id: "lp",
                            class: if has_err { "input error" } else { "input" },
                            r#type: "password",
                            autocomplete: "current-password",
                            value: "{pass}",
                            oninput: move |e| pass.set(e.value()),
                        }
                        if let Some(m) = err.read().clone() {
                            div { class: "field-error", role: "alert", "{m}" }
                        }
                    }
                    button { class: "btn btn-primary btn-block", r#type: "submit", disabled: is_busy,
                        {app.t(if is_busy { "login_busy" } else { "login_btn" })}
                    }
                    button { class: "btn-link forgot", r#type: "button", onclick: forgot, {app.t("forgot")} }
                    if let Some(m) = info.read().clone() {
                        p { class: "hint", role: "status", "{m}" }
                    }
                }
            }
        }
    }
}
