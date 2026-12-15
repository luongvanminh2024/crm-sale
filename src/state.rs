//! Trạng thái dùng chung cho cả app: dữ liệu, ngôn ngữ, người đang đăng nhập.

use crate::api::{self, ApiError};
use crate::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// Tình trạng tải dữ liệu sau khi đăng nhập.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// Chưa đăng nhập.
    SignedOut,
    /// Đang tải dữ liệu từ Supabase.
    Loading,
    /// Đã có dữ liệu.
    Ready,
}

#[derive(Clone, Copy)]
pub struct AppCtx {
    pub db: Signal<Db>,
    pub lang: Signal<Lang>,
    pub me: Signal<Option<Id>>,
    pub phase: Signal<Phase>,
    pub toast: Signal<Option<(u32, String)>>,
    pub today: Day,
    /// Nhân viên được chọn sẵn ở màn hình Chuyển khách.
    pub tr_from: Signal<Id>,
    pub menu_open: Signal<bool>,
}

static TOAST_SEQ: AtomicU32 = AtomicU32::new(0);

/// Kết quả khi tải dữ liệu sau đăng nhập.
pub enum StartResult {
    Ok {
        admin: bool,
    },
    /// Tài khoản không có hồ sơ nhân viên hoặc đã bị khóa.
    NoProfile,
    Failed(ApiError),
}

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
    /// Báo lỗi khi lưu/tải không được (chi tiết ghi vào Console của trình duyệt).
    pub fn api_error(&self, e: &ApiError) {
        e.log();
        let key = if e.status == 0 {
            "err_network"
        } else if e.status == 401 {
            "err_session"
        } else {
            "err_save"
        };
        self.notify(self.t(key));
    }

    /// Tải dữ liệu sau khi đăng nhập (hoặc khi mở lại trang mà vẫn còn phiên đăng nhập).
    pub async fn start(&self) -> StartResult {
        let (mut phase, mut db, mut me) = (self.phase, self.db, self.me);
        phase.set(Phase::Loading);
        match load_all(self.today).await {
            Ok(Some((id, data))) => {
                let admin = data
                    .user(id)
                    .map(|u| u.role == Role::Admin)
                    .unwrap_or(false);
                if let Some(first) = data.staff().first() {
                    let mut f = self.tr_from;
                    f.set(first.id);
                }
                db.set(data);
                me.set(Some(id));
                phase.set(Phase::Ready);
                StartResult::Ok { admin }
            }
            Ok(None) => {
                api::sign_out().await;
                phase.set(Phase::SignedOut);
                StartResult::NoProfile
            }
            Err(e) => {
                if e.status == 401 {
                    api::clear_session();
                }
                phase.set(Phase::SignedOut);
                StartResult::Failed(e)
            }
        }
    }

    pub async fn sign_out(&self) {
        api::sign_out().await;
        let (mut phase, mut db, mut me) = (self.phase, self.db, self.me);
        me.set(None);
        db.set(Db::default());
        phase.set(Phase::SignedOut);
    }
}

pub fn use_app() -> AppCtx {
    use_context::<AppCtx>()
}
