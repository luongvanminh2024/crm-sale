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

---

# Quy trình phát triển phần mềm của dự án

Phần này ghi lại cách dự án đã được làm từ đầu tới giờ, theo đúng thứ tự. Lần sau làm tính năng mới hay dự án mới, đi lại các bước này.

| # | Giai đoạn | Dự án đã làm gì | Kết quả nằm ở đâu |
|---|---|---|---|
| 1 | **Yêu cầu và kế hoạch** | Ghi rõ app để làm gì, ai được làm gì, các màn hình, dữ liệu cần lưu, và chia việc thành các bước nhỏ (bước 0 đến 12), bước nào cũng có cách tự kiểm tra | `doc/plan.md` (mục 7 "Thứ tự làm") |
| 2 | **Thiết kế giao diện** | Chốt màu, chữ, khoảng cách, các thành phần và bố cục từng màn hình; kiểm tra độ tương phản màu (chuẩn AA); làm bản bấm thử để xem luồng đi giữa các màn hình | `design/design.md`, `design/design-tokens.json`, `design/design-a11y.md`, `design/prototype-flow.html` |
| 3 | **Quy tắc dự án** | Viết sẵn các quy tắc bắt buộc: mọi chữ nằm trong file ngôn ngữ, không để lộ key, làm từng bước nhỏ, giải thích trước thay đổi lớn, đi qua Pull Request | `CLAUDE.md` |
| 4 | **Dựng nền móng và lập trình từng bước** | Làm lần lượt từng bước trong `plan.md`: khung app → đưa lên Vercel sớm → bảng dữ liệu và khóa phân quyền trên Supabase → đăng nhập → khách hàng, deal, hoạt động → trang chủ, admin → import Excel. Xong mỗi bước thì dừng, chủ dự án kiểm tra rồi mới làm tiếp | `src/`, `locales/`, `supabase/migrations/` |
| 5 | **Kế hoạch kiểm thử** | Viết danh sách tình huống cần thử (nhóm A đến M), mỗi tình huống có cách làm và kết quả đúng | `test/test-plan.md` |
| 6 | **Test tự động bằng trình duyệt (E2E)** | Viết bộ test Playwright: máy tự mở Chrome, tự bấm như người dùng thật, theo đúng mã tình huống trong test plan. Chạy trên máy trước, rồi chạy trên GitHub | `test/cac-test/`, `test/HUONG-DAN.md` |
| 7 | **CI và Pull Request** | Không sửa thẳng `main`. Mỗi thay đổi đi qua Pull Request; GitHub tự chạy kiểm thử **kiem-thu**; bật branch protection để chỉ merge được khi kiểm thử xanh | `.github/workflows/kiem-thu.yml` |
| 8 | **Soát code (lint)** | Thêm `cargo fmt` (trình bày đúng chuẩn) và `cargo clippy` (tìm lỗi, chỗ viết chưa tốt) vào đầu kiem-thu, hỏng thì dừng sớm | `.github/workflows/kiem-thu.yml` |
| 9 | **Unit test** | Viết test cho từng hàm nhỏ (ngày, tiền, số điện thoại, deal nằm im, quyền xem, file ngôn ngữ, soát dòng Excel). Chạy trên máy bằng `cargo test`, rồi đưa vào kiem-thu | Cuối các file trong `src/` (phần `mod tests`), `test/test-plan.md` nhóm M |
| 10 | **Phát hành (release)** | Merge vào `main` → GitHub tự dựng app và cập nhật nhánh `deploy` → Vercel treo bản mới lên mạng | `.github/workflows/deploy.yml`, `deploy/vercel.json` |

Thứ tự các bước kiểm tra trong mỗi Pull Request hiện nay:

```
soát code (cargo fmt, cargo clippy) → unit test (cargo test) → dựng app → mở app trên máy GitHub → test trình duyệt (Playwright) → xanh thì Merge → tự phát hành
```

**Những phần của một quy trình chuẩn mà dự án chưa có** (làm sau, khi cần):

| Phần | Là gì | Hiện tại |
|---|---|---|
| Quét bảo mật | Tự kiểm tra thư viện có lỗ hổng đã biết, key có bị lộ trong code không | Chưa có. Mới kiểm tra lộ key bằng test nhóm L |
| Môi trường thử riêng (staging) | Một bản app và một kho Supabase riêng để thử trước khi lên bản thật | Chưa có. Test trên GitHub dùng chung Supabase với web thật (chỉ tạo và xóa khách `TEST-...`) |
| Người dùng thử (UAT) | 2–3 nhân viên thật dùng thử 1 tuần rồi góp ý | Chưa làm (bước 12 trong `plan.md`) |
| Giám sát sau khi phát hành | Tự báo khi web lỗi hoặc chậm | Chưa có. Xem tay trên Vercel (tab **Deployments**, **Logs**) |

Cách làm chung là **lặp từng vòng nhỏ** (kiểu Agile): mỗi vòng chọn một việc nhỏ, làm trên nhánh riêng, kiểm tra, merge, phát hành, rồi chủ dự án xem và quyết định việc tiếp theo.

---

# Dựng lại toàn bộ từ đầu đến khi chạy trên mạng (production)

Phần này dành cho lúc đã quên hết ngữ cảnh. Làm lần lượt từ Bước 1 đến Bước 9 là có lại: code trên máy, kho dữ liệu Supabase, kiểm thử tự động trên GitHub và trang web thật trên Vercel.

> **Quy tắc an toàn:** không bao giờ dán key, mật khẩu hay token vào file code, tin nhắn, ảnh chụp màn hình hay commit. Chỉ để trong `.env.local` (trên máy) và trong **GitHub Secrets**. Hướng dẫn này chỉ ghi **tên** biến, không ghi giá trị.

## Bức tranh tổng thể

```
 Máy của bạn (Windows)                GitHub                              Vercel
 ─────────────────────                ──────                              ──────
 sửa code trên nhánh riêng  ──push──▶ Pull Request
                                      │ kiem-thu tự chạy:
                                      │  soát code → unit test → dựng app → test trình duyệt
                                      │ xanh thì Merge vào main
                                      ▼
                                      main ──▶ "Dựng app và cập nhật nhánh deploy"
                                                │ dựng app, cất bản dựng vào nhánh deploy
                                                ▼
                                              nhánh deploy ─────────────▶ treo lên mạng
                                                                          https://crm-sale-6cz8.vercel.app
 App trên trình duyệt ◀────────── đọc/ghi dữ liệu, đăng nhập ──────────▶ Supabase
```

- **Supabase** giữ dữ liệu và lo đăng nhập. Quyền xem (nhân viên chỉ thấy khách của mình) được khóa ngay trong Supabase.
- **GitHub** giữ code, chạy kiểm thử và dựng app. Vercel không tự dựng vì máy dựng của Vercel quá cũ cho công cụ Dioxus.
- **Vercel** chỉ treo các file đã dựng sẵn trong nhánh `deploy`.

## Các giá trị bí mật: tên, lấy ở đâu, để ở đâu

| Tên | Là gì | Lấy ở đâu | Để ở `.env.local` | Để ở GitHub Secrets |
|---|---|---|---|---|
| `SUPABASE_URL` | Địa chỉ project Supabase | Supabase → **Project Settings** → **Data API** (hoặc nút **Connect**) | ✅ | ✅ |
| `SUPABASE_PUBLISHABLE_KEY` | Khóa công khai, bắt đầu bằng `sb_publishable_` | Supabase → **Project Settings** → **API Keys** | ✅ | ✅ |
| `SUPABASE_SECRET_KEY` | Khóa quản trị, bắt đầu bằng `sb_` rồi tới chữ `secret` | Supabase → **Project Settings** → **API Keys** | ✅ | ❌ **không bao giờ** |
| `DATABASE_URL` | Đường kết nối thẳng vào database | Supabase → nút **Connect** (chọn **Session pooler**), thay `[YOUR-PASSWORD]` bằng mật khẩu database | ✅ | ❌ **không bao giờ** |
| `TEST_PASSWORD_ADMIN`, `TEST_PASSWORD_LAN`, `TEST_PASSWORD_HUNG`, `TEST_PASSWORD_TUAN` | Mật khẩu 4 tài khoản thử | Script ở Bước 4 tự tạo và tự ghi vào `.env.local` | ✅ | ✅ (để bộ test chạy trên GitHub) |

Trên **Vercel không cần** biến nào.

## Bước 1: Cài công cụ trên máy Windows (làm một lần)

Mở **PowerShell** và làm lần lượt:

1. **Cho phép chạy script PowerShell** (nếu chưa làm):
   ```powershell
   Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
   ```
2. **Git**: `winget install --id Git.Git -e`
3. **Visual Studio Build Tools (bộ C++)**: Rust trên Windows cần bộ này. Windows sẽ hỏi quyền quản trị, bấm **Yes**:
   ```powershell
   winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
4. **Rust**: `winget install --id Rustlang.Rustup -e`, đóng PowerShell, mở lại, rồi:
   ```powershell
   rustup default stable-x86_64-pc-windows-msvc
   rustup target add wasm32-unknown-unknown
   rustup component add rustfmt clippy
   ```
   Phải dùng bản **msvc**. Bản **gnu** dựng được app web nhưng `cargo test` sẽ bị sập.
5. **Công cụ Dioxus `dx` bản 0.7.10** (mất khoảng 10–20 phút):
   ```powershell
   cargo install dioxus-cli --version 0.7.10 --locked
   ```
6. **Node.js** (cho bộ test trình duyệt và Supabase CLI): `winget install --id OpenJS.NodeJS.LTS -e`
7. Đóng PowerShell, mở lại, kiểm tra: `git --version`, `cargo --version`, `dx --version`, `node --version` đều in ra số phiên bản.

## Bước 2: Lấy code từ GitHub

```powershell
cd D:\ClaudeWorkspace
git clone git@github.com:luongvanminh2024/crm-sale.git WebAppCRM
cd WebAppCRM
```

Lệnh trên dùng SSH (máy phải có SSH key đã thêm vào GitHub ở **Settings** → **SSH and GPG keys**). Chưa có SSH key thì dùng địa chỉ `https://github.com/luongvanminh2024/crm-sale.git`.

## Bước 3: Tạo project Supabase và file `.env.local`

Nếu project Supabase cũ vẫn còn thì **bỏ qua phần tạo mới**, chỉ cần lấy lại các giá trị.

1. Vào https://supabase.com/dashboard → **New project**. Đặt tên (ví dụ `crm-sale`), đặt **mật khẩu database** (lưu vào trình quản lý mật khẩu), chọn vùng **Southeast Asia (Singapore)**. Bấm **Create**.
2. Tạo file `.env.local` ở thư mục gốc dự án (cùng chỗ với `Cargo.toml`), điền 4 dòng theo bảng ở trên:
   ```
   SUPABASE_URL=...
   SUPABASE_PUBLISHABLE_KEY=...
   SUPABASE_SECRET_KEY=...
   DATABASE_URL=...
   ```
   File này đã nằm trong `.gitignore`, sẽ không bị đưa lên GitHub.

## Bước 4: Tạo bảng, khóa phân quyền và tài khoản trên Supabase

1. **Tạo bảng và khóa phân quyền.** Cách dễ nhất: trên Supabase mở **SQL Editor** → **New query**, mở file `supabase/migrations/20261215000000_crm_schema.sql`, copy toàn bộ, dán vào và bấm **Run**. Làm tiếp như vậy với file `supabase/migrations/20261215000100_service_role_grants.sql`. Phải chạy **đúng thứ tự tên file**. Chạy lại lần nữa cũng không sao.

   Cách khác bằng lệnh (cần `DATABASE_URL`):
   ```powershell
   npx --yes supabase db push --db-url "<dán DATABASE_URL vào đây>" --include-all
   ```
2. **Tạo 4 tài khoản thử và 10 khách mẫu** (bộ test tự động cần các tài khoản này):
   ```powershell
   powershell -ExecutionPolicy Bypass -File supabase\tao-tai-khoan-va-du-lieu-mau.ps1
   ```
   Script tạo `admin@congty.vn` (admin), `lan@`, `hung@`, `tuan@congty.vn` (nhân viên), rồi ghi mật khẩu vào cuối `.env.local` ở các dòng `TEST_PASSWORD_...`. Script không in mật khẩu ra màn hình.
3. **Thêm tài khoản cho nhân viên thật** (app chưa có nút tạo tài khoản):
   - Supabase → **Authentication** → **Users** → **Add user** → **Create new user**. Nhập email, mật khẩu, đánh dấu **Auto Confirm User**.
   - Mở **SQL Editor**, chạy câu sau (sửa tên, email và vai trò `staff` hoặc `admin`):
     ```sql
     insert into public.profiles (user_id, full_name, email, role)
     select id, 'Tên nhân viên', email, 'staff' from auth.users where email = 'email@congty.vn';
     ```
4. **Tắt tự đăng ký:** **Authentication** → **Sign In / Providers** → tắt **Allow new users to sign up** → **Save**. Như vậy chỉ admin mới tạo được tài khoản.

## Bước 5: Chạy thử trên máy

```powershell
.\chay-app.ps1
```

Thấy dòng `Serving at http://127.0.0.1:8080` thì mở địa chỉ đó, đăng nhập bằng `admin@congty.vn` (mật khẩu ở dòng `TEST_PASSWORD_ADMIN` trong `.env.local`). Thấy 10 khách mẫu là Supabase đã nối đúng.

Kiểm tra code (không cần mở app):
```powershell
cargo fmt --check                                              # trình bày code đúng chuẩn
cargo clippy --target wasm32-unknown-unknown -- -D warnings     # không có cảnh báo
cargo test                                                     # unit test, mong đợi: 48 passed
```

Bộ test trình duyệt: xem `test/HUONG-DAN.md` mục 3.

## Bước 6: Cài đặt GitHub (làm một lần)

Repo: https://github.com/luongvanminh2024/crm-sale

1. **6 secrets**: **Settings** → **Secrets and variables** → **Actions** → **New repository secret**. Thêm từng cái, tên đúng như sau, giá trị copy từ `.env.local` (phần sau dấu `=`):
   `SUPABASE_URL`, `SUPABASE_PUBLISHABLE_KEY`, `TEST_PASSWORD_ADMIN`, `TEST_PASSWORD_LAN`, `TEST_PASSWORD_HUNG`, `TEST_PASSWORD_TUAN`.
2. **Cho phép workflow ghi vào repo** (để cập nhật nhánh `deploy`): **Settings** → **Actions** → **General** → mục **Workflow permissions** chọn **Read and write permissions** → **Save**.
3. **Dựng app lần đầu**: tab **Actions** → **Dựng app và cập nhật nhánh deploy** → **Run workflow**. Chờ dấu ✓ xanh (khoảng 5–10 phút). Xong sẽ có nhánh `deploy`.
4. **Chặn merge khi test hỏng (branch protection)**: làm theo `test/HUONG-DAN.md` mục 4. Tóm tắt: **Settings** → **Branches** → **Add classic branch protection rule**, pattern `main`, đánh dấu **Require a pull request before merging** (bỏ "Require approvals"), **Require status checks to pass** và chọn `kiem-thu`, **Require branches to be up to date**, **Do not allow bypassing the above settings**, rồi **Create**.

## Bước 7: Đưa lên Vercel

1. Vào https://vercel.com → **Add New…** → **Project** → **Import** cạnh `crm-sale`. **Framework Preset** để **Other**, các ô khác để trống, bấm **Deploy** (lần này báo lỗi cũng không sao).
2. Vào project → **Settings** → **Environments** → **Production** → mục **Branch Tracking** đổi `main` thành `deploy` → **Save**.
3. Tab **Deployments**: nếu chưa có bản từ nhánh `deploy`, quay lại GitHub chạy lại **Run workflow** ở Bước 6.3.
4. Khi bản mới có chữ **Ready** và nhãn **Production**, xem địa chỉ web ở mục **Domains** (dạng `https://crm-sale-xxxx.vercel.app`).

Hai file quyết định cách Vercel làm việc, thường không cần sửa:
- `deploy/vercel.json`: được chép vào nhánh `deploy`. Nó bảo Vercel không dựng gì, chỉ treo thư mục `public`, và mọi đường dẫn đều mở app (để bấm F5 không bị lỗi 404).
- `vercel.json` ở thư mục gốc: tắt việc Vercel tự dựng nhánh `main`.

## Bước 8: Nối địa chỉ web vào Supabase

Supabase → **Authentication** → **URL Configuration**:

1. **Site URL**: địa chỉ Vercel ở Bước 7, không có dấu `/` ở cuối → **Save**.
2. **Redirect URLs** → **Add URL**, thêm 2 dòng: `https://crm-sale-xxxx.vercel.app/**` và `http://127.0.0.1:8080/**` → **Save URLs**.

## Bước 9: Kiểm tra trang thật

1. Mở địa chỉ Vercel trên máy tính và điện thoại.
2. Đăng nhập `admin@congty.vn`: thấy đủ khách. Đăng xuất, đăng nhập `lan@congty.vn`: chỉ thấy khách của Lan.
3. Đang ở trang danh sách khách, bấm F5: trang vẫn mở đúng, không báo 404.
4. Bấm nút **EN**: giao diện đổi sang tiếng Anh.

Xong. Từ đây mọi thay đổi đi theo quy trình dưới.

## Quy trình mỗi lần sửa code và phát hành

1. Tạo nhánh riêng: `git checkout -b ten-nhanh-moi` (không sửa thẳng trên `main`).
2. Sửa code. Thêm chữ mới vào **cả** `locales/vi.json` và `locales/en.json`. Thêm hoặc sửa test tương ứng.
3. Kiểm tra trên máy: `cargo fmt`, `cargo clippy --target wasm32-unknown-unknown -- -D warnings`, `cargo test`.
4. `git add`, `git commit`, `git push -u origin ten-nhanh-moi`.
5. Trên GitHub bấm **Compare & pull request** → **Create pull request**.
6. Chờ dấu **kiem-thu** (khoảng 10 phút). Thứ tự các bước bên trong: soát code (`cargo fmt`, `cargo clippy`) → unit test (`cargo test`) → dựng app → chạy app trên máy GitHub → test trình duyệt (Playwright). Nếu PR **chỉ sửa tài liệu** (file `.md`, thư mục `doc/`) thì các bước này được bỏ qua và kiem-thu xanh sau khoảng 10 giây.
7. **Xanh** → bấm **Merge pull request**. GitHub tự dựng lại và Vercel tự cập nhật web thật sau khoảng 10 phút. **Đỏ** → bấm **Details** xem bước nào hỏng, sửa trên cùng nhánh rồi push lại.

**Quay lại bản cũ khi bản mới bị lỗi:** Vercel → tab **Deployments** → chọn bản cũ đang chạy tốt → nút **⋯** → **Promote to Production** (hoặc **Instant Rollback**). Sau đó sửa lỗi bằng một Pull Request mới. Lưu ý: sau khi quay lại bản cũ, Vercel tạm ngừng tự cập nhật bản mới. Khi bản sửa lỗi đã merge và dựng xong, vào **Deployments**, chọn bản mới nhất, bấm **⋯** → **Promote to Production** để bật lại.

## Khi gặp sự cố

| Hiện tượng | Cách xử lý |
|---|---|
| PowerShell báo `running scripts is disabled` | Chạy `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` |
| `cargo test` bị sập (`STATUS_ACCESS_VIOLATION`) hoặc thiếu `dlltool` | Máy đang dùng Rust bản gnu. Làm lại Bước 1 mục 3 và 4 (Build Tools + `rustup default stable-x86_64-pc-windows-msvc`) |
| `dx` không tìm thấy | Làm lại Bước 1 mục 5, rồi mở PowerShell mới |
| App mở được nhưng báo thiếu cấu hình hoặc không đăng nhập được | Kiểm tra `SUPABASE_URL` và `SUPABASE_PUBLISHABLE_KEY` trong `.env.local` (trên máy) hoặc trong GitHub Secrets (trên web thật), rồi dựng lại |
| GitHub Actions đỏ ở bước "Kiểm tra đã khai báo đủ 6 secrets" | Thiếu secret ở Bước 6.1 |
| "Dựng app và cập nhật nhánh deploy" đỏ ở bước cuối (403) | Chưa bật **Read and write permissions** ở Bước 6.2 |
| kiem-thu đỏ ở bước `cargo fmt` | Trên máy chạy `cargo fmt`, commit và push lại |
| Web thật bấm F5 bị 404 | Vercel chưa treo nhánh `deploy` (Bước 7.2), hoặc nhánh `deploy` thiếu `vercel.json` |
| Đổi giá trị secret trên GitHub nhưng web chưa đổi | Tab **Actions** → **Dựng app và cập nhật nhánh deploy** → **Run workflow** |
| Lộ `SUPABASE_SECRET_KEY` hoặc mật khẩu | Supabase → **Project Settings** → **API Keys**: tạo khóa mới, xóa khóa cũ; đổi mật khẩu tài khoản bị lộ; cập nhật `.env.local` và GitHub Secrets |

Tài liệu liên quan: `doc/huong-dan-vercel.md` (chi tiết Vercel), `test/HUONG-DAN.md` (bộ test và CI), `doc/plan.md` (kế hoạch), `CLAUDE.md` (quy tắc dự án).
