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

// ======================= UNIT TEST =======================
// Kiểm tra các quy tắc nghiệp vụ: deal nằm im, việc cần làm hôm nay,
// ai được xem khách nào, trùng số điện thoại, xóa khách.
// Chạy bằng lệnh: cargo test
// Các test dùng dữ liệu giả trong bộ nhớ, không gọi Supabase.
#[cfg(test)]
mod tests {
    use super::*;

    /// "Hôm nay" giả trong các test: 15/12/2026.
    fn hom_nay() -> Day {
        days_from_civil(2026, 12, 15)
    }

    fn nguoi(id: Id, ten: &str, role: Role) -> User {
        User {
            id,
            name: ten.into(),
            email: format!("{}@congty.vn", ten.to_lowercase()),
            role,
            active: true,
        }
    }

    fn khach(id: Id, ten: &str, sdt: &str, nguoi_phu_trach: Id) -> Customer {
        Customer {
            id,
            name: ten.into(),
            phone: sdt.into(),
            email: String::new(),
            zalo: String::new(),
            addr: String::new(),
            source: Source::Facebook,
            owner: nguoi_phu_trach,
            note: String::new(),
            created: hom_nay() - 30,
        }
    }

    /// Deal tạo cách hôm nay `tao_cach` ngày.
    fn deal(id: Id, khach: Id, stage: Stage, tao_cach: i32) -> Deal {
        Deal {
            id,
            cid: khach,
            name: format!("Deal {id}"),
            stage,
            value: 10_000_000,
            close: hom_nay() + 10,
            created: hom_nay() - tao_cach,
            updated: hom_nay() - tao_cach,
        }
    }

    /// Hoạt động làm cách hôm nay `cach` ngày, có thể gắn với một deal và có hẹn liên hệ lại.
    fn hoat_dong(id: Id, khach: Id, deal: Option<Id>, cach: i32, hen: Option<Day>) -> Activity {
        Activity {
            id,
            cid: khach,
            did: deal,
            kind: ActType::Call,
            date: hom_nay() - cach,
            note: String::new(),
            next: hen,
            by: 2,
        }
    }

    /// Dữ liệu mẫu: admin Hùng (1), nhân viên Lan (2) và Tuấn (3).
    /// Khách 10 của Lan, khách 20 của Tuấn.
    fn du_lieu() -> Db {
        Db {
            users: vec![
                nguoi(1, "Hung", Role::Admin),
                nguoi(2, "Lan", Role::Staff),
                nguoi(3, "Tuan", Role::Staff),
            ],
            customers: vec![
                khach(10, "Khách của Lan", "0905555401", 2),
                khach(20, "Khách của Tuấn", "0285551402", 3),
            ],
            deals: vec![],
            acts: vec![],
        }
    }

    // ---------- Deal nằm im (quá 3 ngày không có hoạt động) ----------

    /// Deal mới tạo 2 ngày, chưa có hoạt động: chưa bị coi là nằm im.
    #[test]
    fn deal_moi_tao_chua_nam_im() {
        let db = du_lieu();
        let d = deal(1, 10, Stage::New, 2);
        assert_eq!(db.stale_days(&d, hom_nay()), 2);
        assert!(!db.is_stale(&d, hom_nay()));
    }

    /// Đúng 3 ngày chưa phải nằm im; từ ngày thứ 4 mới là nằm im.
    #[test]
    fn nam_im_tinh_tu_ngay_thu_4() {
        let db = du_lieu();
        assert!(!db.is_stale(&deal(1, 10, Stage::Quoted, 3), hom_nay()));
        assert!(db.is_stale(&deal(2, 10, Stage::Quoted, 4), hom_nay()));
    }

    /// Deal tạo 10 ngày trước nhưng hôm qua mới gọi điện: chỉ tính 1 ngày, không nằm im.
    /// (Đếm từ lần hoạt động gần nhất của deal, không đếm từ ngày tạo.)
    #[test]
    fn co_hoat_dong_gan_day_thi_khong_nam_im() {
        let mut db = du_lieu();
        let d = deal(1, 10, Stage::Negotiating, 10);
        db.acts.push(hoat_dong(100, 10, Some(1), 1, None));
        assert_eq!(db.stale_days(&d, hom_nay()), 1);
        assert!(!db.is_stale(&d, hom_nay()));
    }

    /// Hoạt động gắn với deal KHÁC không làm deal này hết nằm im.
    #[test]
    fn hoat_dong_cua_deal_khac_khong_tinh() {
        let mut db = du_lieu();
        let d = deal(1, 10, Stage::New, 10);
        db.acts.push(hoat_dong(100, 10, Some(2), 0, None));
        db.acts.push(hoat_dong(101, 10, None, 0, None));
        assert_eq!(db.stale_days(&d, hom_nay()), 10);
        assert!(db.is_stale(&d, hom_nay()));
    }

    /// Deal đã Chốt hoặc Thất bại thì không bao giờ bị coi là nằm im.
    #[test]
    fn deal_da_dong_khong_nam_im() {
        let db = du_lieu();
        for stage in [Stage::Won, Stage::Lost] {
            let d = deal(1, 10, stage, 30);
            assert_eq!(db.stale_days(&d, hom_nay()), 0);
            assert!(!db.is_stale(&d, hom_nay()));
        }
    }

    /// Ngày trong tương lai (ghi trước) không làm số ngày bị âm.
    #[test]
    fn so_ngay_nam_im_khong_am() {
        let mut db = du_lieu();
        let d = deal(1, 10, Stage::New, 5);
        db.acts.push(hoat_dong(100, 10, Some(1), -2, None));
        assert_eq!(db.stale_days(&d, hom_nay()), 0);
    }

    // ---------- Việc cần làm hôm nay (hẹn liên hệ lại) ----------

    /// Hẹn hôm nay hoặc đã trễ thì hiện; hẹn ngày mai thì chưa hiện.
    /// Trễ lâu nhất đứng đầu danh sách.
    #[test]
    fn viec_hom_nay_gom_hen_hom_nay_va_tre_hen() {
        let mut db = du_lieu();
        db.customers
            .push(khach(11, "Khách hẹn mai", "0905555402", 2));
        db.customers
            .push(khach(12, "Khách trễ hẹn", "0905555403", 2));
        db.acts.push(hoat_dong(100, 10, None, 1, Some(hom_nay())));
        db.acts
            .push(hoat_dong(101, 11, None, 1, Some(hom_nay() + 1)));
        db.acts
            .push(hoat_dong(102, 12, None, 5, Some(hom_nay() - 2)));
        let lan = db.user(2).unwrap().clone();
        let viec: Vec<Id> = db
            .tasks(&lan, hom_nay())
            .iter()
            .map(|(c, _)| c.id)
            .collect();
        assert_eq!(viec, vec![12, 10]);
    }

    /// Chỉ xét hoạt động MỚI NHẤT của khách: đã gọi lại rồi (lần mới không hẹn) thì hết việc.
    #[test]
    fn da_lien_he_lai_thi_het_viec() {
        let mut db = du_lieu();
        db.acts
            .push(hoat_dong(100, 10, None, 3, Some(hom_nay() - 1)));
        db.acts.push(hoat_dong(101, 10, None, 0, None));
        let lan = db.user(2).unwrap().clone();
        assert!(db.tasks(&lan, hom_nay()).is_empty());
    }

    /// Nhân viên không thấy việc của khách người khác; admin thấy hết.
    #[test]
    fn viec_hom_nay_theo_quyen_xem() {
        let mut db = du_lieu();
        db.acts.push(hoat_dong(100, 10, None, 1, Some(hom_nay())));
        db.acts.push(hoat_dong(101, 20, None, 1, Some(hom_nay())));
        let lan = db.user(2).unwrap().clone();
        let hung = db.user(1).unwrap().clone();
        assert_eq!(db.tasks(&lan, hom_nay()).len(), 1);
        assert_eq!(db.tasks(&hung, hom_nay()).len(), 2);
    }

    // ---------- Ai được xem khách nào ----------

    /// Nhân viên chỉ thấy khách và deal của mình; admin thấy tất cả.
    #[test]
    fn nhan_vien_chi_thay_khach_cua_minh() {
        let mut db = du_lieu();
        db.deals.push(deal(1, 10, Stage::New, 0));
        db.deals.push(deal(2, 20, Stage::New, 0));
        let lan = db.user(2).unwrap().clone();
        let hung = db.user(1).unwrap().clone();

        let khach_lan: Vec<Id> = db.visible_customers(&lan).iter().map(|c| c.id).collect();
        assert_eq!(khach_lan, vec![10]);
        let deal_lan: Vec<Id> = db.visible_deals(&lan).iter().map(|d| d.id).collect();
        assert_eq!(deal_lan, vec![1]);

        assert_eq!(db.visible_customers(&hung).len(), 2);
        assert_eq!(db.visible_deals(&hung).len(), 2);
    }

    /// Danh sách nhân viên (để giao khách) không có admin.
    #[test]
    fn danh_sach_nhan_vien_khong_co_admin() {
        let db = du_lieu();
        let ten: Vec<String> = db.staff().into_iter().map(|u| u.name).collect();
        assert_eq!(ten, vec!["Lan", "Tuan"]);
    }

    // ---------- Trùng số điện thoại ----------

    /// Gõ số có khoảng trắng hoặc +84 vẫn nhận ra là trùng với khách đã có.
    #[test]
    fn tim_trung_sdt_du_go_kieu_khac() {
        let db = du_lieu();
        assert_eq!(
            db.find_by_phone("0905 555 401", None).map(|c| c.id),
            Some(10)
        );
        assert_eq!(
            db.find_by_phone("+84 905 555 401", None).map(|c| c.id),
            Some(10)
        );
        assert!(db.find_by_phone("0912345678", None).is_none());
        assert!(db.find_by_phone("", None).is_none());
    }

    /// Đang sửa chính khách đó thì số của khách đó không bị báo trùng.
    #[test]
    fn sua_khach_khong_bao_trung_voi_chinh_minh() {
        let db = du_lieu();
        assert!(db.find_by_phone("0905555401", Some(10)).is_none());
        assert!(db.find_by_phone("0905555401", Some(20)).is_some());
    }

    // ---------- Xóa khách ----------

    /// Xóa khách thì xóa luôn deal và hoạt động của khách đó; khách khác giữ nguyên.
    #[test]
    fn xoa_khach_xoa_luon_deal_va_hoat_dong() {
        let mut db = du_lieu();
        db.deals.push(deal(1, 10, Stage::New, 0));
        db.deals.push(deal(2, 20, Stage::New, 0));
        db.acts.push(hoat_dong(100, 10, Some(1), 0, None));
        db.acts.push(hoat_dong(101, 20, Some(2), 0, None));
        db.delete_customer(10);
        assert!(db.customer(10).is_none());
        assert!(db.customer(20).is_some());
        assert_eq!(db.deals.iter().map(|d| d.id).collect::<Vec<_>>(), vec![2]);
        assert_eq!(db.acts.iter().map(|a| a.id).collect::<Vec<_>>(), vec![101]);
    }

    // ---------- Lịch sử hoạt động ----------

    /// Lịch sử hoạt động của khách: mới nhất ở trên.
    #[test]
    fn lich_su_moi_nhat_o_tren() {
        let mut db = du_lieu();
        db.acts.push(hoat_dong(100, 10, None, 5, None));
        db.acts.push(hoat_dong(101, 10, None, 1, None));
        db.acts.push(hoat_dong(102, 10, None, 3, None));
        let thu_tu: Vec<Id> = db.acts_of(10).iter().map(|a| a.id).collect();
        assert_eq!(thu_tu, vec![101, 102, 100]);
        assert_eq!(db.last_activity(10).map(|a| a.id), Some(101));
        assert!(db.last_activity(20).is_none());
    }

    // ---------- Giai đoạn deal, nguồn khách ----------

    /// Thanh tiến trình 4 đoạn: Mới=1 ... Chốt=4; Thất bại không nằm trên thanh.
    /// Chỉ Chốt và Thất bại là "đã đóng".
    #[test]
    fn giai_doan_deal() {
        assert_eq!(Stage::New.step(), Some(1));
        assert_eq!(Stage::Won.step(), Some(4));
        assert_eq!(Stage::Lost.step(), None);
        let da_dong: Vec<Stage> = Stage::ALL.into_iter().filter(|s| s.is_closed()).collect();
        assert_eq!(da_dong, vec![Stage::Won, Stage::Lost]);
    }

    /// Mã lưu trong Supabase đọc ra đúng giai đoạn / loại hoạt động / nguồn.
    /// Mã lạ thì dùng giá trị mặc định chứ không làm app hỏng.
    #[test]
    fn doc_ma_tu_supabase() {
        for s in Stage::ALL {
            assert_eq!(Stage::from_key(s.key()), s);
        }
        for a in ActType::ALL {
            assert_eq!(ActType::from_key(a.key()), a);
        }
        for s in Source::ALL {
            assert_eq!(Source::from_key(s.key()), Some(s));
        }
        assert_eq!(Stage::from_key("la"), Stage::New);
        assert_eq!(ActType::from_key("la"), ActType::Call);
        assert_eq!(Source::from_key("la"), None);
    }

    /// Cột "Nguồn" trong file Excel ghi tiếng Việt; chữ không khớp thì là "Khác".
    #[test]
    fn doc_nguon_tu_excel() {
        assert_eq!(Source::from_excel("Facebook"), Source::Facebook);
        assert_eq!(Source::from_excel(" Giới thiệu "), Source::Referral);
        assert_eq!(Source::from_excel("Gặp trực tiếp"), Source::InPerson);
        assert_eq!(Source::from_excel("Website"), Source::Website);
        assert_eq!(Source::from_excel("Tiktok"), Source::Other);
    }
}
