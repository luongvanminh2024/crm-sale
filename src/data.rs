//! Dữ liệu của app (đọc từ Supabase, giữ một bản trong bộ nhớ để hiển thị nhanh).
//! Quyền xem do Supabase quyết định: nhân viên chỉ nhận về khách của mình.

use crate::util::*;

pub type Id = i64;

/// Deal quá số ngày này không có hoạt động thì bị coi là "nằm im".
pub const STALE_AFTER_DAYS: i32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Admin,
    Staff,
}

#[derive(Clone, PartialEq, Debug)]
pub struct User {
    pub id: Id,
    pub name: String,
    pub email: String,
    pub role: Role,
    pub active: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Facebook,
    Referral,
    InPerson,
    Website,
    Other,
}

impl Source {
    pub const ALL: [Source; 5] = [
        Source::Facebook,
        Source::Referral,
        Source::InPerson,
        Source::Website,
        Source::Other,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Source::Facebook => "src_fb",
            Source::Referral => "src_ref",
            Source::InPerson => "src_meet",
            Source::Website => "src_web",
            Source::Other => "src_other",
        }
    }
    pub fn from_key(k: &str) -> Option<Source> {
        Source::ALL.into_iter().find(|s| s.key() == k)
    }
    /// Đọc tên nguồn trong file Excel (tiếng Việt theo mẫu).
    pub fn from_excel(s: &str) -> Source {
        match s.trim() {
            "Facebook" => Source::Facebook,
            "Giới thiệu" => Source::Referral,
            "Gặp trực tiếp" => Source::InPerson,
            "Website" => Source::Website,
            _ => Source::Other,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    New,
    Quoted,
    Negotiating,
    Won,
    Lost,
}

impl Stage {
    pub const ALL: [Stage; 5] = [
        Stage::New,
        Stage::Quoted,
        Stage::Negotiating,
        Stage::Won,
        Stage::Lost,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Stage::New => "s1",
            Stage::Quoted => "s2",
            Stage::Negotiating => "s3",
            Stage::Won => "s4",
            Stage::Lost => "s5",
        }
    }
    pub fn is_closed(self) -> bool {
        matches!(self, Stage::Won | Stage::Lost)
    }
    /// Vị trí trên thanh 4 đoạn (Thất bại không có vị trí).
    pub fn step(self) -> Option<usize> {
        match self {
            Stage::New => Some(1),
            Stage::Quoted => Some(2),
            Stage::Negotiating => Some(3),
            Stage::Won => Some(4),
            Stage::Lost => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActType {
    Call,
    Message,
    Meeting,
    Email,
}

impl ActType {
    pub const ALL: [ActType; 4] = [
        ActType::Call,
        ActType::Message,
        ActType::Meeting,
        ActType::Email,
    ];
    pub fn key(self) -> &'static str {
        match self {
            ActType::Call => "t_call",
            ActType::Message => "t_msg",
            ActType::Meeting => "t_meet",
            ActType::Email => "t_mail",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Customer {
    pub id: Id,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub zalo: String,
    pub addr: String,
    pub source: Source,
    pub owner: Id,
    pub note: String,
    pub created: Day,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Deal {
    pub id: Id,
    pub cid: Id,
    pub name: String,
    pub stage: Stage,
    pub value: u64,
    pub close: Day,
    pub created: Day,
    pub updated: Day,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Activity {
    pub id: Id,
    pub cid: Id,
    pub did: Option<Id>,
    pub kind: ActType,
    pub date: Day,
    pub note: String,
    pub next: Option<Day>,
    pub by: Id,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Db {
    pub users: Vec<User>,
    pub customers: Vec<Customer>,
    pub deals: Vec<Deal>,
    pub acts: Vec<Activity>,
}

impl Db {
    pub fn user(&self, id: Id) -> Option<&User> {
        self.users.iter().find(|u| u.id == id)
    }
    pub fn user_name(&self, id: Id) -> String {
        self.user(id).map(|u| u.name.clone()).unwrap_or_default()
    }
    pub fn staff(&self) -> Vec<User> {
        self.users
            .iter()
            .filter(|u| u.role == Role::Staff)
            .cloned()
            .collect()
    }
    pub fn customer(&self, id: Id) -> Option<&Customer> {
        self.customers.iter().find(|c| c.id == id)
    }
    pub fn deal(&self, id: Id) -> Option<&Deal> {
        self.deals.iter().find(|d| d.id == id)
    }

    /// Nhân viên chỉ thấy khách của mình; admin thấy tất cả.
    pub fn can_see(&self, me: &User, c: &Customer) -> bool {
        me.role == Role::Admin || c.owner == me.id
    }
    pub fn visible_customers(&self, me: &User) -> Vec<Customer> {
        self.customers
            .iter()
            .filter(|c| self.can_see(me, c))
            .cloned()
            .collect()
    }
    pub fn visible_deals(&self, me: &User) -> Vec<Deal> {
        self.deals
            .iter()
            .filter(|d| {
                self.customer(d.cid)
                    .map(|c| self.can_see(me, c))
                    .unwrap_or(false)
            })
            .cloned()
            .collect()
    }
    pub fn deals_of(&self, cid: Id) -> Vec<Deal> {
        self.deals
            .iter()
            .filter(|d| d.cid == cid)
            .cloned()
            .collect()
    }
    /// Lịch sử hoạt động, mới nhất ở trên.
    pub fn acts_of(&self, cid: Id) -> Vec<Activity> {
        let mut v: Vec<Activity> = self.acts.iter().filter(|a| a.cid == cid).cloned().collect();
        v.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
        v
    }
    pub fn last_activity(&self, cid: Id) -> Option<Activity> {
        self.acts_of(cid).into_iter().next()
    }

    /// Số ngày deal không có hoạt động (0 nếu đã chốt hoặc thất bại).
    pub fn stale_days(&self, d: &Deal, today: Day) -> i32 {
        if d.stage.is_closed() {
            return 0;
        }
        let last = self
            .acts
            .iter()
            .filter(|a| a.did == Some(d.id))
            .map(|a| a.date)
            .fold(d.created, i32::max);
        (today - last).max(0)
    }
    pub fn is_stale(&self, d: &Deal, today: Day) -> bool {
        self.stale_days(d, today) > STALE_AFTER_DAYS
    }

    /// Khách có hẹn liên hệ lại hôm nay hoặc đã trễ, trễ lâu nhất lên đầu.
    pub fn tasks(&self, me: &User, today: Day) -> Vec<(Customer, Activity)> {
        let mut v: Vec<(Customer, Activity)> = self
            .visible_customers(me)
            .into_iter()
            .filter_map(|c| {
                let a = self.last_activity(c.id)?;
                match a.next {
                    Some(n) if n <= today => Some((c, a)),
                    _ => None,
                }
            })
            .collect();
        v.sort_by_key(|(_, a)| a.next);
        v
    }

    /// Tìm khách đã có số điện thoại này (bỏ qua khách đang sửa).
    pub fn find_by_phone(&self, phone: &str, except: Option<Id>) -> Option<&Customer> {
        let p = normalize_phone(phone);
        if p.is_empty() {
            return None;
        }
        self.customers
            .iter()
            .find(|c| c.phone == p && Some(c.id) != except)
    }

    pub fn delete_customer(&mut self, cid: Id) {
        self.customers.retain(|c| c.id != cid);
        self.deals.retain(|d| d.cid != cid);
        self.acts.retain(|a| a.cid != cid);
    }
}

// ---------------- Đổi dòng Supabase thành dữ liệu của app ----------------

use crate::api::{self, ActivityRow, ApiResult, CustomerRow, DealRow, NameRow, ProfileRow};

impl Stage {
    pub fn from_key(k: &str) -> Stage {
        Stage::ALL
            .into_iter()
            .find(|s| s.key() == k)
            .unwrap_or(Stage::New)
    }
}

impl ActType {
    pub fn from_key(k: &str) -> ActType {
        ActType::ALL
            .into_iter()
            .find(|s| s.key() == k)
            .unwrap_or(ActType::Call)
    }
}

impl From<ProfileRow> for User {
    fn from(p: ProfileRow) -> User {
        User {
            id: p.id,
            name: p.full_name,
            email: p.email,
            role: if p.role == "admin" {
                Role::Admin
            } else {
                Role::Staff
            },
            active: p.active,
        }
    }
}

impl Customer {
    pub fn from_row(r: CustomerRow, today: Day) -> Customer {
        Customer {
            id: r.id,
            name: r.name,
            phone: r.phone,
            email: r.email,
            zalo: r.zalo,
            addr: r.address,
            source: Source::from_key(&r.source).unwrap_or(Source::Other),
            owner: r.owner_id,
            note: r.note,
            created: parse_ts_vn(&r.created_at).unwrap_or(today),
        }
    }
    pub fn to_row(&self) -> CustomerRow {
        CustomerRow {
            id: 0,
            name: self.name.clone(),
            phone: self.phone.clone(),
            email: self.email.clone(),
            zalo: self.zalo.clone(),
            address: self.addr.clone(),
            source: self.source.key().to_string(),
            owner_id: self.owner,
            note: self.note.clone(),
            created_at: String::new(),
        }
    }
}

impl Deal {
    pub fn from_row(r: DealRow, today: Day) -> Deal {
        let created = parse_ts_vn(&r.created_at).unwrap_or(today);
        Deal {
            id: r.id,
            cid: r.customer_id,
            name: r.name,
            stage: Stage::from_key(&r.stage),
            value: r.value.max(0) as u64,
            close: r
                .expected_close
                .as_deref()
                .and_then(parse_iso)
                .unwrap_or(created),
            created,
            updated: parse_ts_vn(&r.updated_at).unwrap_or(created),
        }
    }
    pub fn to_row(&self) -> DealRow {
        DealRow {
            id: 0,
            customer_id: self.cid,
            name: self.name.clone(),
            stage: self.stage.key().to_string(),
            value: self.value as i64,
            expected_close: Some(iso(self.close)),
            created_at: String::new(),
            updated_at: String::new(),
        }
    }
}

impl Activity {
    pub fn from_row(r: ActivityRow, today: Day) -> Activity {
        Activity {
            id: r.id,
            cid: r.customer_id,
            did: r.deal_id,
            kind: ActType::from_key(&r.kind),
            date: parse_iso(&r.done_on).unwrap_or(today),
            note: r.note,
            next: r.next_contact.as_deref().and_then(parse_iso),
            by: r.created_by,
        }
    }
    pub fn to_row(&self) -> ActivityRow {
        ActivityRow {
            id: 0,
            customer_id: self.cid,
            deal_id: self.did,
            kind: self.kind.key().to_string(),
            done_on: iso(self.date),
            note: self.note.clone(),
            next_contact: self.next.map(iso),
            created_by: self.by,
        }
    }
}

/// Tải mọi dữ liệu người đang đăng nhập được phép xem.
/// Trả về (ID nhân viên của mình, dữ liệu). Ok(None) = tài khoản chưa có hồ sơ hoặc đã bị khóa.
pub async fn load_all(today: Day) -> ApiResult<Option<(Id, Db)>> {
    let me: Option<Id> = api::rpc("my_profile_id", &serde_json::json!({})).await?;
    let Some(me) = me else { return Ok(None) };
    let profiles: Vec<ProfileRow> =
        api::select("profiles?select=id,full_name,email,role,active&order=id").await?;
    let names: Vec<NameRow> = api::rpc("staff_names", &serde_json::json!({})).await?;
    let customers: Vec<CustomerRow> = api::select("customers?select=*&order=id").await?;
    let deals: Vec<DealRow> = api::select("deals?select=*&order=id").await?;
    let acts: Vec<ActivityRow> = api::select("activities?select=*&order=id").await?;

    let mut users: Vec<User> = profiles.into_iter().map(User::from).collect();
    // Nhân viên không xem được hồ sơ người khác, chỉ biết tên (để hiện "người ghi").
    for n in names {
        if !users.iter().any(|u| u.id == n.id) {
            users.push(User {
                id: n.id,
                name: n.full_name,
                email: String::new(),
                role: Role::Staff,
                active: true,
            });
        }
    }
    Ok(Some((
        me,
        Db {
            users,
            customers: customers
                .into_iter()
                .map(|r| Customer::from_row(r, today))
                .collect(),
            deals: deals
                .into_iter()
                .map(|r| Deal::from_row(r, today))
                .collect(),
            acts: acts
                .into_iter()
                .map(|r| Activity::from_row(r, today))
                .collect(),
        },
    )))
}
