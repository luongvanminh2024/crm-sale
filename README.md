# CRM Sale

Web quản lý khách hàng cho đội sale nhỏ (3–10 người): lưu khách, theo dõi deal theo từng giai đoạn, ghi lại cuộc gọi và lịch hẹn liên hệ lại, để không quên khách nào.

- Nhân viên chỉ thấy và sửa khách của mình.
- Admin thấy toàn bộ, xem tổng quan, khóa hoặc mở tài khoản, chuyển khách giữa nhân viên, nhập khách từ Excel.
- Giao diện tiếng Việt, có nút chuyển sang tiếng Anh.

## Công nghệ

| Phần | Dùng gì |
|---|---|
| Giao diện | Rust + [Dioxus](https://dioxuslabs.com) 0.7 (chạy trên trình duyệt bằng WebAssembly) |
| Dữ liệu, đăng nhập | [Supabase](https://supabase.com) (Postgres + Auth, khóa phân quyền theo từng dòng) |
| Đưa lên mạng | GitHub Actions dựng app, Vercel treo lên mạng (xem `doc/huong-dan-vercel.md`) |

## Chuẩn bị máy

1. Cài Rust bằng [rustup](https://rustup.rs), rồi thêm đích WebAssembly:
   ```powershell
   rustup target add wasm32-unknown-unknown
   ```
2. Cài công cụ Dioxus `dx` bản 0.7.
3. (Chỉ khi cần tạo bảng) Tải [Supabase CLI](https://github.com/supabase/cli/releases).

## File cấu hình `.env.local`

Tạo file `.env.local` ở thư mục gốc với các dòng sau (lấy giá trị trên trang Supabase của project). File này **không bao giờ được đưa lên Git** (đã có trong `.gitignore`).

```
SUPABASE_URL=...
SUPABASE_PUBLISHABLE_KEY=...
SUPABASE_SECRET_KEY=...
DATABASE_URL=...
```

- `SUPABASE_URL`, `SUPABASE_PUBLISHABLE_KEY`: được đưa vào app trên trình duyệt (an toàn để công khai).
- `SUPABASE_SECRET_KEY`, `DATABASE_URL`: chìa khóa quản trị, **chỉ dùng trên máy này** cho việc cài đặt, không bao giờ đưa vào app.

## Cài database (chỉ làm một lần)

1. Tạo bảng và khóa phân quyền:
   ```powershell
   supabase db push --db-url "<DATABASE_URL>" --include-all
   ```
   Hoặc mở từng file trong `supabase/migrations/` theo thứ tự, dán vào **SQL Editor** trên Supabase và bấm Run.
2. Tạo tài khoản thử và dữ liệu mẫu:
   ```powershell
   powershell -ExecutionPolicy Bypass -File supabase\tao-tai-khoan-va-du-lieu-mau.ps1
   ```
   Script tạo 4 tài khoản (admin@congty.vn là admin; lan@, hung@, tuan@congty.vn là nhân viên) và ghi mật khẩu vào `.env.local` ở các dòng `TEST_PASSWORD_...`.

## Chạy app trên máy

```powershell
.\chay-app.ps1
```

Khi thấy dòng `Serving at http://127.0.0.1:8080`, mở địa chỉ đó trong trình duyệt và đăng nhập bằng một tài khoản thử.

## Cấu trúc thư mục

```
src/
  main.rs         Khởi động app, danh sách các màn hình
  api.rs          Gọi Supabase (đăng nhập, đọc, ghi)
  data.rs         Kiểu dữ liệu: khách hàng, deal, hoạt động
  state.rs        Trạng thái chung của app (người đang đăng nhập, ngôn ngữ...)
  components.rs   Khung trang, menu, các phần dùng chung
  i18n.rs         Đọc chữ từ file ngôn ngữ
  pages/          Từng màn hình (đăng nhập, khách hàng, deal, admin, import...)
locales/          Chữ hiển thị: vi.json (tiếng Việt), en.json (tiếng Anh)
assets/main.css   Màu, chữ, bố cục theo bản thiết kế
supabase/         Lệnh tạo bảng và script dữ liệu mẫu
design/           Bản thiết kế giao diện
doc/plan.md       Kế hoạch và thứ tự làm
```

## Quy tắc khi sửa

- Mọi chữ hiện trên giao diện phải nằm trong `locales/vi.json` và `locales/en.json`, không viết thẳng vào code.
- Không đưa key, mật khẩu hay token vào code hoặc Git.
- Giao diện làm theo `design/design.md`.
- Xem thêm `CLAUDE.md` và `doc/plan.md`.
