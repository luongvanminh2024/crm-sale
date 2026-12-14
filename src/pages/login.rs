use crate::prelude::*;

/// Màn hình đăng nhập (giả lập: chưa có đăng nhập thật).
#[component]
pub fn Login() -> Element {
    let app = use_app();
    let mut email = use_signal(String::new);
    let mut pass = use_signal(String::new);
    let mut err = use_signal(|| false);
    let mut forgot = use_signal(|| false);

    let enter = move |uid: Id| {
        let admin = app.db.read().user(uid).map(|u| u.role == Role::Admin).unwrap_or(false);
        let mut me = app.me;
        me.set(Some(uid));
        navigator().push(if admin { Route::Dashboard {} } else { Route::Home {} });
    };

    let submit = move |e: FormEvent| {
        e.prevent_default();
        let mail = email.read().trim().to_lowercase();
        let found = app
            .db
            .read()
            .users
            .iter()
            .find(|u| u.email == mail && u.active)
            .map(|u| u.id);
        match found {
            Some(id) if !pass.read().is_empty() => {
                err.set(false);
                enter(id);
            }
            _ => err.set(true),
        }
    };

    let pipe = [(Stage::New, 92), (Stage::Quoted, 70), (Stage::Negotiating, 46), (Stage::Won, 28)];
    let has_err = *err.read();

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
                form { class: "card login-card", onsubmit: submit,
                    div { class: "login-head",
                        h2 { class: "page-title", {app.t("login_t")} }
                        LangToggle {}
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
                        if has_err {
                            div { class: "field-error", role: "alert", {app.t("login_err")} }
                        }
                    }
                    button { class: "btn btn-primary btn-block", r#type: "submit", {app.t("login_btn")} }
                    button {
                        class: "btn-link forgot",
                        r#type: "button",
                        onclick: move |_| forgot.set(true),
                        {app.t("forgot")}
                    }
                    if *forgot.read() {
                        p { class: "hint", role: "status", {app.t("forgot_msg")} }
                    }
                    div { class: "divider", span { {app.t("login_demo_title")} } }
                    div { class: "demo-buttons",
                        button { class: "btn btn-block", r#type: "button", onclick: move |_| enter(1), {app.t("as_admin")} }
                        button { class: "btn btn-block", r#type: "button", onclick: move |_| enter(2), {app.t("as_staff")} }
                    }
                    p { class: "hint", {app.t("login_hint")} }
                }
            }
        }
    }
}
