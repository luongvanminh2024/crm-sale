-- CRM Sale: 4 bảng dữ liệu + khóa phân quyền (Row Level Security).
-- Chạy lại nhiều lần vẫn an toàn (xóa và tạo lại các hàm/policy).
-- Thứ tự: profiles (nhân viên) -> customers (khách) -> deals -> activities.

-- ============ 1. Bảng ============

create table if not exists public.profiles (
  id          bigint generated always as identity primary key,
  user_id     uuid not null unique references auth.users(id) on delete cascade,
  full_name   text not null check (length(trim(full_name)) > 0),
  email       text not null unique,
  role        text not null default 'staff' check (role in ('admin', 'staff')),
  active      boolean not null default true,
  created_at  timestamptz not null default now()
);

create table if not exists public.customers (
  id          bigint generated always as identity primary key,
  name        text not null check (length(trim(name)) > 0),
  phone       text not null unique check (phone ~ '^[0-9]{8,12}$'),
  email       text not null default '',
  zalo        text not null default '',
  address     text not null default '',
  source      text not null default 'src_other'
              check (source in ('src_fb', 'src_ref', 'src_meet', 'src_web', 'src_other')),
  owner_id    bigint not null references public.profiles(id),
  note        text not null default '',
  created_at  timestamptz not null default now(),
  updated_at  timestamptz not null default now()
);
create index if not exists customers_owner_idx on public.customers(owner_id);

create table if not exists public.deals (
  id              bigint generated always as identity primary key,
  customer_id     bigint not null references public.customers(id) on delete cascade,
  name            text not null check (length(trim(name)) > 0),
  stage           text not null default 's1' check (stage in ('s1', 's2', 's3', 's4', 's5')),
  value           bigint not null default 0 check (value >= 0),
  expected_close  date,
  created_at      timestamptz not null default now(),
  updated_at      timestamptz not null default now()
);
create index if not exists deals_customer_idx on public.deals(customer_id);

create table if not exists public.activities (
  id            bigint generated always as identity primary key,
  customer_id   bigint not null references public.customers(id) on delete cascade,
  deal_id       bigint references public.deals(id) on delete set null,
  type          text not null check (type in ('t_call', 't_msg', 't_meet', 't_mail')),
  done_on       date not null default (now() at time zone 'Asia/Ho_Chi_Minh')::date,
  note          text not null check (length(trim(note)) > 0),
  next_contact  date,
  created_by    bigint not null references public.profiles(id),
  created_at    timestamptz not null default now()
);
create index if not exists activities_customer_idx on public.activities(customer_id);
create index if not exists activities_deal_idx on public.activities(deal_id);

-- Tự cập nhật "ngày sửa gần nhất".
create or replace function public.touch_updated_at() returns trigger
language plpgsql as $$
begin
  new.updated_at := now();
  return new;
end $$;

drop trigger if exists customers_touch on public.customers;
create trigger customers_touch before update on public.customers
  for each row execute function public.touch_updated_at();
drop trigger if exists deals_touch on public.deals;
create trigger deals_touch before update on public.deals
  for each row execute function public.touch_updated_at();

-- ============ 2. Hàm hỗ trợ phân quyền ============
-- "security definer" = hàm chạy với quyền chủ database, chỉ trả về đúng thông tin cần.

-- ID nhân viên của người đang đăng nhập (null nếu không có hồ sơ hoặc đã bị khóa).
create or replace function public.my_profile_id() returns bigint
language sql stable security definer set search_path = public as $$
  select id from public.profiles where user_id = auth.uid() and active
$$;

create or replace function public.is_admin() returns boolean
language sql stable security definer set search_path = public as $$
  select exists (select 1 from public.profiles where user_id = auth.uid() and active and role = 'admin')
$$;

-- Khách này có thuộc quyền của người đang đăng nhập không.
create or replace function public.can_access_customer(cid bigint) returns boolean
language sql stable security definer set search_path = public as $$
  select public.is_admin()
      or exists (select 1 from public.customers c where c.id = cid and c.owner_id = public.my_profile_id())
$$;

-- Chống trùng: trả về tên người phụ trách nếu số đã có, không lộ thông tin khách.
create or replace function public.phone_owner(p_phone text) returns text
language sql stable security definer set search_path = public as $$
  select pr.full_name from public.customers c join public.profiles pr on pr.id = c.owner_id
  where c.phone = p_phone and public.my_profile_id() is not null
$$;

-- Tên của các nhân viên (để hiện "người ghi" hoạt động). Không có email.
create or replace function public.staff_names() returns table (id bigint, full_name text)
language sql stable security definer set search_path = public as $$
  select p.id, p.full_name from public.profiles p where public.my_profile_id() is not null
$$;

revoke all on function public.my_profile_id(), public.is_admin(), public.can_access_customer(bigint),
  public.phone_owner(text), public.staff_names() from public, anon;
grant execute on function public.my_profile_id(), public.is_admin(), public.can_access_customer(bigint),
  public.phone_owner(text), public.staff_names() to authenticated;

-- ============ 3. Khóa phân quyền theo từng dòng ============

alter table public.profiles   enable row level security;
alter table public.customers  enable row level security;
alter table public.deals      enable row level security;
alter table public.activities enable row level security;

-- Người chưa đăng nhập không được đụng vào bảng nào.
revoke all on public.profiles, public.customers, public.deals, public.activities from anon;
grant select, update on public.profiles to authenticated;
grant select, insert, update, delete on public.customers, public.deals, public.activities to authenticated;

-- Nhân viên: tự xem hồ sơ của mình. Admin: xem tất cả, khóa / mở khóa.
drop policy if exists profiles_select on public.profiles;
create policy profiles_select on public.profiles for select to authenticated
  using (user_id = auth.uid() or public.is_admin());
drop policy if exists profiles_update on public.profiles;
create policy profiles_update on public.profiles for update to authenticated
  using (public.is_admin()) with check (public.is_admin());

-- Khách hàng: nhân viên chỉ thấy và sửa khách mình; admin tất cả; chỉ admin xóa.
drop policy if exists customers_select on public.customers;
create policy customers_select on public.customers for select to authenticated
  using (public.is_admin() or owner_id = public.my_profile_id());
drop policy if exists customers_insert on public.customers;
create policy customers_insert on public.customers for insert to authenticated
  with check (public.is_admin() or owner_id = public.my_profile_id());
drop policy if exists customers_update on public.customers;
create policy customers_update on public.customers for update to authenticated
  using (public.is_admin() or owner_id = public.my_profile_id())
  with check (public.is_admin() or owner_id = public.my_profile_id());
drop policy if exists customers_delete on public.customers;
create policy customers_delete on public.customers for delete to authenticated
  using (public.is_admin());

-- Deal: theo quyền của khách mà deal thuộc về.
drop policy if exists deals_all on public.deals;
create policy deals_all on public.deals for all to authenticated
  using (public.can_access_customer(customer_id))
  with check (public.can_access_customer(customer_id));

-- Hoạt động: theo quyền của khách; người ghi phải là chính mình.
drop policy if exists activities_select on public.activities;
create policy activities_select on public.activities for select to authenticated
  using (public.can_access_customer(customer_id));
drop policy if exists activities_insert on public.activities;
create policy activities_insert on public.activities for insert to authenticated
  with check (public.can_access_customer(customer_id) and created_by = public.my_profile_id());
drop policy if exists activities_update on public.activities;
create policy activities_update on public.activities for update to authenticated
  using (public.can_access_customer(customer_id) and (created_by = public.my_profile_id() or public.is_admin()));
drop policy if exists activities_delete on public.activities;
create policy activities_delete on public.activities for delete to authenticated
  using (public.is_admin());

-- ============ 4. Dữ liệu mẫu ============
-- Gọi một lần sau khi đã tạo tài khoản thử: select public.seed_sample_data();
-- Chỉ chìa khóa quản trị (service_role) gọi được.
create or replace function public.seed_sample_data() returns text
language plpgsql security definer set search_path = public as $fn$
declare
  t date := (now() at time zone 'Asia/Ho_Chi_Minh')::date;
  lan bigint; hung bigint; tuan bigint;
  c bigint[] := '{}';
  d bigint[] := '{}';
  x bigint;
begin
  if exists (select 1 from public.customers) then
    null;
    return 'skipped';
  end if;
  select id into lan  from public.profiles where email = 'lan@congty.vn';
  select id into hung from public.profiles where email = 'hung@congty.vn';
  select id into tuan from public.profiles where email = 'tuan@congty.vn';
  if lan is null or hung is null or tuan is null then
    raise exception 'Thieu ho so nhan vien mau (lan/hung/tuan).';
  end if;

  -- Khách hàng (c[1]..c[10])
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Nguyễn Văn An', '0905551234', 'an.nguyen@gmail.com', '0905551234', '12 Lê Lợi, Q1, TP.HCM', 'src_fb', lan, 'Quan tâm gói cơ bản', t - 39) returning id into x; c := c || x;
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Công ty TNHH Minh Phát', '0285551000', 'lienhe@minhphat.vn', '', '45 Trần Hưng Đạo, Hà Nội', 'src_ref', hung, 'Anh Tuấn giới thiệu', t - 38) returning id into x; c := c || x;
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Trần Thị Bích', '0985551321', '', '0985551321', 'Hải Châu, Đà Nẵng', 'src_meet', lan, '', t - 37) returning id into x; c := c || x;
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Cửa hàng Hoa Mai', '0935551777', 'hoamai@gmail.com', '0935551777', 'Ninh Kiều, Cần Thơ', 'src_web', lan, 'Đặt hoa sự kiện theo quý', t - 36) returning id into x; c := c || x;
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Lê Quốc Bảo', '0915551888', 'bao.le@gmail.com', '0915551888', 'Thủ Đức, TP.HCM', 'src_fb', hung, '', t - 35) returning id into x; c := c || x;
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Công ty CP Sao Việt', '0245551999', 'muahang@saoviet.vn', '', 'Cầu Giấy, Hà Nội', 'src_ref', tuan, 'Khách lớn, ra quyết định chậm', t - 34) returning id into x; c := c || x;
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Phạm Thu Hà', '0975551222', '', '0975551222', 'Biên Hòa, Đồng Nai', 'src_other', tuan, '', t - 33) returning id into x; c := c || x;
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Đỗ Minh Khang', '0865551333', 'khang.do@gmail.com', '0865551333', 'Q7, TP.HCM', 'src_web', hung, '', t - 32) returning id into x; c := c || x;
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Nhà hàng Bếp Quê', '0945551444', 'datban@bepque.vn', '0945551444', '88 Nguyễn Huệ, TP. Huế', 'src_fb', lan, 'Muốn làm thẻ thành viên cho khách quen', t - 31) returning id into x; c := c || x;
  insert into public.customers (name, phone, email, zalo, address, source, owner_id, note, created_at) values
    ('Võ Hoàng Yến', '0335551555', 'yen.vo@gmail.com', '0335551555', 'Nha Trang, Khánh Hòa', 'src_meet', tuan, 'Gặp ở hội chợ, thích liên lạc qua Zalo', t - 30) returning id into x; c := c || x;

  -- Deal (d[1]..d[11]); giờ 12:00 Việt Nam để ngày không bị lệch.
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[1], 'Gói cơ bản 12 tháng', 's2', 18000000, t + 10, (t - 12) + time '05:00', (t - 12) + time '05:00') returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[2], 'Báo giá 50 bộ bàn ghế', 's3', 120000000, t + 5, (t - 20) + time '05:00', (t - 20) + time '05:00') returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[3], 'Thiết kế showroom', 's1', 45000000, t + 30, (t - 6) + time '05:00', (t - 6) + time '05:00') returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[4], 'Hoa sự kiện quý 1', 's4', 25000000, t - 2, (t - 25) + time '05:00', now()) returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[5], 'Gói nâng cao', 's2', 32000000, t + 14, (t - 9) + time '05:00', (t - 9) + time '05:00') returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[6], 'Hợp đồng bảo trì năm', 's3', 210000000, t + 20, (t - 15) + time '05:00', (t - 15) + time '05:00') returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[7], 'Gói cơ bản', 's5', 12000000, t - 5, (t - 18) + time '05:00', (t - 6) + time '05:00') returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[8], 'Tư vấn triển khai', 's1', 15000000, t + 21, (t - 2) + time '05:00', (t - 2) + time '05:00') returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[6], 'Mở rộng chi nhánh', 's4', 80000000, t - 4, (t - 30) + time '05:00', now()) returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[9], 'Thẻ thành viên 200 khách', 's2', 40000000, t + 12, (t - 7) + time '05:00', (t - 7) + time '05:00') returning id into x; d := d || x;
  insert into public.deals (customer_id, name, stage, value, expected_close, created_at, updated_at) values
    (c[10], 'Gói cơ bản 6 tháng', 's1', 9000000, t + 25, (t - 1) + time '05:00', (t - 1) + time '05:00') returning id into x; d := d || x;

  -- Hoạt động
  insert into public.activities (customer_id, deal_id, type, done_on, note, next_contact, created_by) values
    (c[1],  d[1],  't_call', t - 1,  'Gọi tư vấn, khách hẹn xem lại báo giá', t,       lan),
    (c[3],  d[3],  't_meet', t - 5,  'Gặp ở quán cà phê, gửi hồ sơ công ty',  t - 2,   lan),
    (c[4],  d[4],  't_msg',  t,      'Khách xác nhận đặt hoa qua Zalo',      t + 7,   lan),
    (c[2],  d[2],  't_mail', t - 8,  'Gửi báo giá lần 2',                    t - 4,   hung),
    (c[5],  d[5],  't_call', t - 2,  'Khách hỏi thêm về bảo hành',           t + 1,   hung),
    (c[6],  d[6],  't_meet', t - 4,  'Họp với phòng mua hàng',               t,       tuan),
    (c[8],  d[8],  't_call', t,      'Gọi lần đầu, khách cần tài liệu',      t + 3,   hung),
    (c[1],  null,  't_msg',  t - 10, 'Kết bạn Zalo, gửi catalogue',          t - 7,   lan),
    (c[7],  d[7],  't_call', t - 6,  'Khách chọn bên khác',                  null,    tuan),
    (c[9],  d[10], 't_call', t - 6,  'Gửi bảng giá thẻ thành viên',          t - 1,   lan),
    (c[10], d[11], 't_meet', t - 1,  'Gặp tại hội chợ, xin số điện thoại',   t + 2,   tuan),
    (c[2],  d[2],  't_call', t - 12, 'Khách muốn giảm giá 5%',               t - 8,   hung),
    (c[6],  d[9],  't_meet', t,      'Ký hợp đồng mở rộng chi nhánh',        t + 30,  tuan);
  return 'ok';
end $fn$;

revoke all on function public.seed_sample_data() from public, anon, authenticated;
grant execute on function public.seed_sample_data() to service_role;
