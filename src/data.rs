//! Dữ liệu giả để xem giao diện (chưa nối Supabase).
//! Ngày tháng tính theo "hôm nay" nên lúc nào mở cũng có việc trễ hẹn và deal nằm im.

use crate::util::*;

pub type Id = u32;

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
    pub const ALL: [Source; 5] =
        [Source::Facebook, Source::Referral, Source::InPerson, Source::Website, Source::Other];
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
    pub const ALL: [Stage; 5] =
        [Stage::New, Stage::Quoted, Stage::Negotiating, Stage::Won, Stage::Lost];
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
    pub const ALL: [ActType; 4] = [ActType::Call, ActType::Message, ActType::Meeting, ActType::Email];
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

#[derive(Clone, PartialEq, Debug)]
pub struct Db {
    pub users: Vec<User>,
    pub customers: Vec<Customer>,
    pub deals: Vec<Deal>,
    pub acts: Vec<Activity>,
    seq: Id,
}

impl Db {
    pub fn next_id(&mut self) -> Id {
        self.seq += 1;
        self.seq
    }

    pub fn user(&self, id: Id) -> Option<&User> {
        self.users.iter().find(|u| u.id == id)
    }
    pub fn user_name(&self, id: Id) -> String {
        self.user(id).map(|u| u.name.clone()).unwrap_or_default()
    }
    pub fn staff(&self) -> Vec<User> {
        self.users.iter().filter(|u| u.role == Role::Staff).cloned().collect()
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
        self.customers.iter().filter(|c| self.can_see(me, c)).cloned().collect()
    }
    pub fn visible_deals(&self, me: &User) -> Vec<Deal> {
        self.deals
            .iter()
            .filter(|d| self.customer(d.cid).map(|c| self.can_see(me, c)).unwrap_or(false))
            .cloned()
            .collect()
    }
    pub fn deals_of(&self, cid: Id) -> Vec<Deal> {
        self.deals.iter().filter(|d| d.cid == cid).cloned().collect()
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
        self.customers.iter().find(|c| c.phone == p && Some(c.id) != except)
    }

    pub fn delete_customer(&mut self, cid: Id) {
        self.customers.retain(|c| c.id != cid);
        self.deals.retain(|d| d.cid != cid);
        self.acts.retain(|a| a.cid != cid);
    }

    pub fn seed(t: Day) -> Db {
        let users = vec![
            user(1, "Minh", "admin@congty.vn", Role::Admin),
            user(2, "Lan", "lan@congty.vn", Role::Staff),
            user(3, "Hùng", "hung@congty.vn", Role::Staff),
            user(4, "Tuấn", "tuan@congty.vn", Role::Staff),
        ];
        use Source::*;
        let c = |id, name: &str, phone: &str, email: &str, zalo: bool, addr: &str, source, owner, note: &str| Customer {
            id,
            name: name.into(),
            phone: phone.into(),
            email: email.into(),
            zalo: if zalo { phone.into() } else { String::new() },
            addr: addr.into(),
            source,
            owner,
            note: note.into(),
            created: t - 40 + id as i32,
        };
        let customers = vec![
            c(1, "Nguyễn Văn An", "0905551234", "an.nguyen@gmail.com", true, "12 Lê Lợi, Q1, TP.HCM", Facebook, 2, "Quan tâm gói cơ bản"),
            c(2, "Công ty TNHH Minh Phát", "0285551000", "lienhe@minhphat.vn", false, "45 Trần Hưng Đạo, Hà Nội", Referral, 3, "Anh Tuấn giới thiệu"),
            c(3, "Trần Thị Bích", "0985551321", "", true, "Hải Châu, Đà Nẵng", InPerson, 2, ""),
            c(4, "Cửa hàng Hoa Mai", "0935551777", "hoamai@gmail.com", true, "Ninh Kiều, Cần Thơ", Website, 2, "Đặt hoa sự kiện theo quý"),
            c(5, "Lê Quốc Bảo", "0915551888", "bao.le@gmail.com", true, "Thủ Đức, TP.HCM", Facebook, 3, ""),
            c(6, "Công ty CP Sao Việt", "0245551999", "muahang@saoviet.vn", false, "Cầu Giấy, Hà Nội", Referral, 4, "Khách lớn, ra quyết định chậm"),
            c(7, "Phạm Thu Hà", "0975551222", "", true, "Biên Hòa, Đồng Nai", Other, 4, ""),
            c(8, "Đỗ Minh Khang", "0865551333", "khang.do@gmail.com", true, "Q7, TP.HCM", Website, 3, ""),
            c(9, "Nhà hàng Bếp Quê", "0945551444", "datban@bepque.vn", true, "88 Nguyễn Huệ, TP. Huế", Facebook, 2, "Muốn làm thẻ thành viên cho khách quen"),
            c(10, "Võ Hoàng Yến", "0335551555", "yen.vo@gmail.com", true, "Nha Trang, Khánh Hòa", InPerson, 4, "Gặp ở hội chợ, thích liên lạc qua Zalo"),
        ];
        use Stage::*;
        let d = |id, cid, name: &str, stage, value: u64, close: i32, created: i32, updated: Option<i32>| Deal {
            id,
            cid,
            name: name.into(),
            stage,
            value,
            close: t + close,
            created: t + created,
            updated: t + updated.unwrap_or(created),
        };
        let deals = vec![
            d(1, 1, "Gói cơ bản 12 tháng", Quoted, 18_000_000, 10, -12, None),
            d(2, 2, "Báo giá 50 bộ bàn ghế", Negotiating, 120_000_000, 5, -20, None),
            d(3, 3, "Thiết kế showroom", New, 45_000_000, 30, -6, None),
            d(4, 4, "Hoa sự kiện quý 1", Won, 25_000_000, -2, -25, Some(0)),
            d(5, 5, "Gói nâng cao", Quoted, 32_000_000, 14, -9, None),
            d(6, 6, "Hợp đồng bảo trì năm", Negotiating, 210_000_000, 20, -15, None),
            d(7, 7, "Gói cơ bản", Lost, 12_000_000, -5, -18, Some(-6)),
            d(8, 8, "Tư vấn triển khai", New, 15_000_000, 21, -2, None),
            d(9, 6, "Mở rộng chi nhánh", Won, 80_000_000, -4, -30, Some(0)),
            d(10, 9, "Thẻ thành viên 200 khách", Quoted, 40_000_000, 12, -7, None),
            d(11, 10, "Gói cơ bản 6 tháng", New, 9_000_000, 25, -1, None),
        ];
        use ActType::*;
        let a = |id, cid, did: Option<Id>, kind, date: i32, note: &str, next: Option<i32>, by| Activity {
            id,
            cid,
            did,
            kind,
            date: t + date,
            note: note.into(),
            next: next.map(|n| t + n),
            by,
        };
        let acts = vec![
            a(1, 1, Some(1), Call, -1, "Gọi tư vấn, khách hẹn xem lại báo giá", Some(0), 2),
            a(2, 3, Some(3), Meeting, -5, "Gặp ở quán cà phê, gửi hồ sơ công ty", Some(-2), 2),
            a(3, 4, Some(4), Message, 0, "Khách xác nhận đặt hoa qua Zalo", Some(7), 2),
            a(4, 2, Some(2), Email, -8, "Gửi báo giá lần 2", Some(-4), 3),
            a(5, 5, Some(5), Call, -2, "Khách hỏi thêm về bảo hành", Some(1), 3),
            a(6, 6, Some(6), Meeting, -4, "Họp với phòng mua hàng", Some(0), 4),
            a(7, 8, Some(8), Call, 0, "Gọi lần đầu, khách cần tài liệu", Some(3), 3),
            a(8, 1, None, Message, -10, "Kết bạn Zalo, gửi catalogue", Some(-7), 2),
            a(9, 7, Some(7), Call, -6, "Khách chọn bên khác", None, 4),
            a(10, 9, Some(10), Call, -6, "Gửi bảng giá thẻ thành viên", Some(-1), 2),
            a(11, 10, Some(11), Meeting, -1, "Gặp tại hội chợ, xin số điện thoại", Some(2), 4),
            a(12, 2, Some(2), Call, -12, "Khách muốn giảm giá 5%", Some(-8), 3),
            a(13, 6, Some(9), Meeting, 0, "Ký hợp đồng mở rộng chi nhánh", Some(30), 4),
        ];
        Db { users, customers, deals, acts, seq: 1000 }
    }
}

fn user(id: Id, name: &str, email: &str, role: Role) -> User {
    User { id, name: name.into(), email: email.into(), role, active: true }
}
