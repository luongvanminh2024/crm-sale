//! Trạng thái dùng chung cho cả app: dữ liệu, ngôn ngữ, người đang đăng nhập.

use crate::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy)]
pub struct AppCtx {
    pub db: Signal<Db>,
    pub lang: Signal<Lang>,
    pub me: Signal<Option<Id>>,
    pub toast: Signal<Option<(u32, String)>>,
    pub today: Day,
    /// Nhân viên được chọn sẵn ở màn hình Chuyển khách.
    pub tr_from: Signal<Id>,
    pub menu_open: Signal<bool>,
}

static TOAST_SEQ: AtomicU32 = AtomicU32::new(0);

impl AppCtx {
    pub fn lang(&self) -> Lang {
        *self.lang.read()
    }
    /// Chữ giao diện theo ngôn ngữ đang chọn.
    pub fn t(&self, key: &str) -> String {
        tr(self.lang(), key)
    }
    pub fn tf(&self, key: &str, args: &[(&str, String)]) -> String {
        trf(self.lang(), key, args)
    }
    pub fn set_lang(&self, l: Lang) {
        let mut s = self.lang;
        s.set(l);
        save_lang(l);
    }
    pub fn me(&self) -> Option<User> {
        let id = (*self.me.read())?;
        self.db.read().user(id).cloned()
    }
    pub fn is_admin(&self) -> bool {
        self.me().map(|u| u.role == Role::Admin).unwrap_or(false)
    }
    pub fn money(&self, v: u64) -> String {
        money(v, self.lang())
    }
    /// Hiện thông báo nhỏ ở đáy màn hình trong vài giây.
    pub fn notify(&self, msg: String) {
        let n = TOAST_SEQ.fetch_add(1, Ordering::Relaxed) + 1;
        let mut t = self.toast;
        t.set(Some((n, msg)));
    }
}

pub fn use_app() -> AppCtx {
    use_context::<AppCtx>()
}
