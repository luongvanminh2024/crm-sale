//! CRM Sale: giao diện web viết bằng Rust + Dioxus.
//! Dữ liệu và đăng nhập dùng Supabase (xem src/api.rs).

mod api;
mod components;
mod data;
mod i18n;
mod pages;
mod state;
mod util;

pub mod prelude {
    pub use crate::components::*;
    pub use crate::data::*;
    pub use crate::i18n::*;
    pub use crate::state::*;
    pub use crate::util::*;
    pub use crate::Route;
    pub use dioxus::prelude::*;
}

use pages::*;
use prelude::*;

pub use routes::Route;

// Code do macro `Routable` của Dioxus tự sinh ra bị bản Rust mới báo "unreachable call".
// Đó không phải lỗi trong code của mình, nên tắt riêng cảnh báo này cho phần đường dẫn.
#[allow(unreachable_code)]
mod routes {
    use super::*;

    /// Các đường dẫn (màn hình) của app.
    #[derive(Routable, Clone, PartialEq, Debug)]
    #[rustfmt::skip]
    pub enum Route {
        #[route("/")]
        Login {},
        #[layout(Shell)]
            #[route("/trang-chu")]
            Home {},
            #[route("/tong-quan")]
            Dashboard {},
            #[route("/khach-hang")]
            Customers {},
            #[route("/them-khach")]
            CustomerNew {},
            #[route("/khach-hang/:id")]
            CustomerDetail { id: Id },
            #[route("/khach-hang/:id/sua")]
            CustomerEdit { id: Id },
            #[route("/khach-hang/:id/them-deal")]
            DealNew { id: Id },
            #[route("/khach-hang/:id/ghi-hoat-dong")]
            ActivityNew { id: Id },
            #[route("/deal")]
            Deals {},
            #[route("/deal/:id")]
            DealEdit { id: Id },
            #[route("/nhan-vien")]
            Staff {},
            #[route("/nhan-vien/:id")]
            StaffDetail { id: Id },
            #[route("/chuyen-khach")]
            Transfer {},
            #[route("/import-excel")]
            Import {},
        #[end_layout]
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
    }
}

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let today = use_hook(util::today);
    let db = use_signal(Db::default);
    let lang = use_signal(load_lang);
    let me = use_signal(|| None::<Id>);
    let toast = use_signal(|| None::<(u32, String)>);
    let tr_from = use_signal(|| 0 as Id);
    let phase = use_signal(|| {
        if api::load_session().is_some() {
            Phase::Loading
        } else {
            Phase::SignedOut
        }
    });
    let menu_open = use_signal(|| false);
    let app = use_context_provider(|| AppCtx {
        db,
        lang,
        me,
        phase,
        toast,
        today,
        tr_from,
        menu_open,
    });

    // Mở lại trang mà vẫn còn phiên đăng nhập: tải lại dữ liệu.
    use_hook(move || {
        if api::load_session().is_some() {
            spawn(async move {
                let _ = app.start().await;
            });
        }
    });

    use_effect(move || set_doc_lang(*lang.read()));

    rsx! {
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Stylesheet { href: "https://fonts.googleapis.com/css2?family=Be+Vietnam+Pro:wght@400;500;600;700&display=swap" }
        document::Stylesheet { href: MAIN_CSS }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1" }
        Router::<Route> {}
        ToastView {}
    }
}
