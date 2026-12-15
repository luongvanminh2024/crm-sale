//! Nói chuyện với Supabase: đăng nhập (Auth) và đọc/ghi bảng (REST).
//!
//! App trong trình duyệt CHỈ dùng địa chỉ Supabase và publishable key (key công khai,
//! được phép nằm ở trình duyệt). Quyền xem dữ liệu do khóa phân quyền trên Supabase quyết định.
//! Hai giá trị này được đọc lúc biên dịch từ biến môi trường SUPABASE_URL và
//! SUPABASE_PUBLISHABLE_KEY (xem chay-app.ps1).

use gloo_net::http::{Request, RequestBuilder, Response};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

pub const SUPABASE_URL: &str = match option_env!("SUPABASE_URL") {
    Some(s) => s,
    None => "",
};
pub const SUPABASE_KEY: &str = match option_env!("SUPABASE_PUBLISHABLE_KEY") {
    Some(s) => s,
    None => "",
};

pub fn configured() -> bool {
    !SUPABASE_URL.is_empty() && !SUPABASE_KEY.is_empty()
}

fn url(path: &str) -> String {
    format!("{}{}", SUPABASE_URL.trim_end_matches('/'), path)
}

/// Lỗi khi gọi Supabase. `status` = 0 nghĩa là lỗi mạng.
#[derive(Clone, Debug, PartialEq)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
}

impl ApiError {
    fn net(e: impl std::fmt::Display) -> Self {
        ApiError {
            status: 0,
            message: e.to_string(),
        }
    }
    pub fn log(&self) {
        web_sys::console::error_1(&format!("Supabase {}: {}", self.status, self.message).into());
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

// ---------------- Phiên đăng nhập ----------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    /// Giây kể từ 1970 khi access_token hết hạn.
    pub expires_at: f64,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: String,
    expires_in: f64,
}

const SESSION_KEY: &str = "crm-session";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load_session() -> Option<Session> {
    let s = storage()?.get_item(SESSION_KEY).ok()??;
    serde_json::from_str(&s).ok()
}

fn save_session(s: &Session) {
    if let (Some(st), Ok(j)) = (storage(), serde_json::to_string(s)) {
        let _ = st.set_item(SESSION_KEY, &j);
    }
}

pub fn clear_session() {
    if let Some(st) = storage() {
        let _ = st.remove_item(SESSION_KEY);
    }
}

fn now_secs() -> f64 {
    js_sys::Date::now() / 1000.0
}

async fn read_error(res: Response) -> ApiError {
    let status = res.status();
    let text = res.text().await.unwrap_or_default();
    ApiError {
        status,
        message: text,
    }
}

async fn token_request(grant: &str, body: serde_json::Value) -> ApiResult<Session> {
    let res = Request::post(&url(&format!("/auth/v1/token?grant_type={grant}")))
        .header("apikey", SUPABASE_KEY)
        .json(&body)
        .map_err(ApiError::net)?
        .send()
        .await
        .map_err(ApiError::net)?;
    if !res.ok() {
        return Err(read_error(res).await);
    }
    let t: TokenResponse = res.json().await.map_err(ApiError::net)?;
    let s = Session {
        access_token: t.access_token,
        refresh_token: t.refresh_token,
        expires_at: now_secs() + t.expires_in,
    };
    save_session(&s);
    Ok(s)
}

pub async fn sign_in(email: &str, password: &str) -> ApiResult<Session> {
    token_request(
        "password",
        serde_json::json!({ "email": email, "password": password }),
    )
    .await
}

/// Gửi email đặt lại mật khẩu.
pub async fn recover(email: &str) -> ApiResult<()> {
    let res = Request::post(&url("/auth/v1/recover"))
        .header("apikey", SUPABASE_KEY)
        .json(&serde_json::json!({ "email": email }))
        .map_err(ApiError::net)?
        .send()
        .await
        .map_err(ApiError::net)?;
    if !res.ok() {
        return Err(read_error(res).await);
    }
    Ok(())
}

pub async fn sign_out() {
    if let Some(s) = load_session() {
        let _ = Request::post(&url("/auth/v1/logout"))
            .header("apikey", SUPABASE_KEY)
            .header("Authorization", &format!("Bearer {}", s.access_token))
            .send()
            .await;
    }
    clear_session();
}

/// Mã truy cập còn hạn (tự gia hạn khi sắp hết).
async fn access_token() -> ApiResult<String> {
    let s = load_session().ok_or(ApiError {
        status: 401,
        message: "no session".into(),
    })?;
    if s.expires_at - now_secs() > 60.0 {
        return Ok(s.access_token);
    }
    let fresh = token_request(
        "refresh_token",
        serde_json::json!({ "refresh_token": s.refresh_token }),
    )
    .await;
    match fresh {
        Ok(f) => Ok(f.access_token),
        Err(e) => {
            clear_session();
            Err(e)
        }
    }
}

// ---------------- Đọc / ghi bảng ----------------

async fn authed(b: RequestBuilder) -> ApiResult<RequestBuilder> {
    let token = access_token().await?;
    Ok(b.header("apikey", SUPABASE_KEY)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/json"))
}

async fn finish<T: DeserializeOwned>(res: Response) -> ApiResult<T> {
    if !res.ok() {
        return Err(read_error(res).await);
    }
    res.json().await.map_err(ApiError::net)
}

/// GET /rest/v1/{path}
pub async fn select<T: DeserializeOwned>(path: &str) -> ApiResult<T> {
    let res = authed(Request::get(&url(&format!("/rest/v1/{path}"))))
        .await?
        .send()
        .await
        .map_err(ApiError::net)?;
    finish(res).await
}

/// POST /rest/v1/{table}: thêm dòng, trả về các dòng vừa thêm.
pub async fn insert<B: Serialize, T: DeserializeOwned>(table: &str, body: &B) -> ApiResult<Vec<T>> {
    let res = authed(Request::post(&url(&format!("/rest/v1/{table}"))))
        .await?
        .header("Prefer", "return=representation")
        .json(body)
        .map_err(ApiError::net)?
        .send()
        .await
        .map_err(ApiError::net)?;
    finish(res).await
}

/// PATCH /rest/v1/{table}?{filter}: sửa dòng, trả về các dòng đã sửa.
pub async fn update<B: Serialize, T: DeserializeOwned>(
    table: &str,
    filter: &str,
    body: &B,
) -> ApiResult<Vec<T>> {
    let res = authed(Request::patch(&url(&format!("/rest/v1/{table}?{filter}"))))
        .await?
        .header("Prefer", "return=representation")
        .json(body)
        .map_err(ApiError::net)?
        .send()
        .await
        .map_err(ApiError::net)?;
    finish(res).await
}

/// DELETE /rest/v1/{table}?{filter}
pub async fn delete(table: &str, filter: &str) -> ApiResult<()> {
    let res = authed(Request::delete(&url(&format!("/rest/v1/{table}?{filter}"))))
        .await?
        .send()
        .await
        .map_err(ApiError::net)?;
    if !res.ok() {
        return Err(read_error(res).await);
    }
    Ok(())
}

/// Gọi hàm trên database: POST /rest/v1/rpc/{name}
pub async fn rpc<B: Serialize, T: DeserializeOwned>(name: &str, body: &B) -> ApiResult<T> {
    let res = authed(Request::post(&url(&format!("/rest/v1/rpc/{name}"))))
        .await?
        .json(body)
        .map_err(ApiError::net)?
        .send()
        .await
        .map_err(ApiError::net)?;
    finish(res).await
}

// ---------------- Dòng dữ liệu như trên Supabase ----------------

#[derive(Clone, Debug, Deserialize)]
pub struct ProfileRow {
    pub id: i64,
    pub full_name: String,
    pub email: String,
    pub role: String,
    pub active: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NameRow {
    pub id: i64,
    pub full_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomerRow {
    #[serde(default, skip_serializing)]
    pub id: i64,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub zalo: String,
    pub address: String,
    pub source: String,
    pub owner_id: i64,
    pub note: String,
    #[serde(default, skip_serializing)]
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DealRow {
    #[serde(default, skip_serializing)]
    pub id: i64,
    pub customer_id: i64,
    pub name: String,
    pub stage: String,
    pub value: i64,
    pub expected_close: Option<String>,
    #[serde(default, skip_serializing)]
    pub created_at: String,
    #[serde(default, skip_serializing)]
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityRow {
    #[serde(default, skip_serializing)]
    pub id: i64,
    pub customer_id: i64,
    pub deal_id: Option<i64>,
    #[serde(rename = "type")]
    pub kind: String,
    pub done_on: String,
    pub note: String,
    pub next_contact: Option<String>,
    pub created_by: i64,
}
