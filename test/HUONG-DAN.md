# Hướng dẫn test tự động CRM Sale

Thư mục này chứa **bộ test tự động**: máy tự mở trình duyệt, tự bấm và gõ như người dùng thật, rồi so kết quả với `test-plan.md`. Không cần biết code vẫn đọc và chạy được.

## 1. Trong thư mục có gì

```
test/
├── HUONG-DAN.md          ← file này
├── test-plan.md          ← kế hoạch kiểm thử (danh sách tình huống A1, B4, C13...)
├── cac-test/             ← CÁC TEST, mỗi file là một nhóm trong test-plan.md
│   ├── 00-chuan-bi.setup.ts       chạy đầu tiên: đăng nhập sẵn 4 tài khoản, dọn dữ liệu cũ
│   ├── A-giao-dien-ngon-ngu.spec.ts
│   ├── B-dang-nhap.spec.ts
│   ├── C-phan-quyen.spec.ts       ← quan trọng nhất
│   ├── D-nhan-vien.spec.ts
│   ├── E-khach-hang.spec.ts
│   ├── F-deal.spec.ts
│   ├── G-hoat-dong.spec.ts
│   ├── H-trang-chu.spec.ts
│   ├── I-admin.spec.ts
│   ├── J-import-excel.spec.ts
│   ├── K-dien-thoai.spec.ts
│   ├── L-an-toan.spec.ts
│   └── 99-don-dep.teardown.ts     chạy cuối cùng: xóa dữ liệu thử
├── tro-giup/             ← các thao tác dùng chung (đăng nhập, tạo khách thử...). Thường không cần mở.
├── playwright.config.ts  ← cấu hình. Thường không cần sửa.
└── package.json          ← danh sách lệnh và thư viện
```

## 2. Đọc một test như thế nào

Mỗi test có tên bắt đầu bằng **mã tình huống trong test-plan.md**, kèm chú thích tiếng Việt. Ví dụ trong `E-khach-hang.spec.ts`:

```ts
test('E6 · Hùng nhập số đã có của khách Lan: không cho lưu, chỉ báo tên người phụ trách', ...
  // Kết quả đúng: báo "khách này đang do Lan phụ trách", nút Lưu bị khóa,
  // và Hùng KHÔNG thấy tên hay thông tin nào khác của khách đó.
  await page.getByLabel('Số điện thoại').fill('0905551234');      ← gõ số vào ô "Số điện thoại"
  await page.getByRole('button', { name: 'Lưu' }).click();         ← bấm nút "Lưu"
  await expect(page.getByRole('alert')).toHaveText('...Lan phụ trách...');  ← phải thấy dòng báo này
```

Cách đọc nhanh:
- `fill(...)` = gõ chữ vào ô. `click()` = bấm. `selectOption(...)` = chọn trong danh sách thả xuống.
- `expect(...).toBeVisible()` = **phải thấy** trên màn hình. `toHaveCount(0)` = **không được thấy**.
- `test.step('...')` = một bước nhỏ, tên bước hiện trong báo cáo.
- `moAppBang(browser, 'lan', ...)` = mở một cửa sổ mới, đã đăng nhập bằng tài khoản Lan.
- `test.fixme(...)` = tình huống **chưa làm được** vì app chưa có chức năng đó (xem test-plan.md mục 6). Báo cáo ghi là "skipped". Khi app làm xong chức năng, đổi `test.fixme` thành `test`.

## 3. Chạy trên máy mình

**Cần có:** Node.js (bản 20 trở lên) và file `.env.local` ở thư mục gốc dự án, có các dòng `SUPABASE_URL`, `SUPABASE_PUBLISHABLE_KEY` và 4 dòng `TEST_PASSWORD_...`. Bộ test tự đọc file này, không in mật khẩu ra màn hình.

Mở PowerShell trong thư mục `test`:

```powershell
cd D:\ClaudeWorkspace\WebAppCRM\test
npm install                 # chỉ cần làm lần đầu
npm run cai-trinh-duyet     # chỉ cần làm lần đầu: tải Chrome dành riêng cho test
```

Sau đó chọn một trong các cách chạy:

| Lệnh | Dùng khi |
|---|---|
| `npm run xem-chay` | Muốn **nhìn thấy** trình duyệt tự bấm từng bước |
| `npm run giao-dien` | Mở **màn hình điều khiển**: chọn từng test để chạy, xem lại từng bước, có ảnh chụp mỗi bước. Cách xem: bấm `>` để mở nhóm, bấm vào **một test**, rồi bấm từng bước trong ô **Actions** để xem ảnh trang web (thẻ Before / After = trước / sau khi bấm). Muốn thấy cửa sổ Chrome bấm trực tiếp: mở **TESTING OPTIONS** (góc dưới trái), đánh dấu **Show browser** |
| `npm test` | Chạy nhanh, không hiện trình duyệt |
| `npm run bao-cao` | Mở trang báo cáo của lần chạy gần nhất |

Chỉ chạy một nhóm: thêm tên file, ví dụ `npm run xem-chay -- C-phan-quyen`. Chỉ chạy một tình huống: `npm test -- -g "E6"`.

**Nếu PowerShell báo "running scripts is disabled"**: gõ `npm.cmd` thay cho `npm`, và `npx.cmd` thay cho `npx` (ví dụ `npm.cmd run giao-dien`).

**Tự bấm từng bước** (máy dừng lại, anh bấm thì máy mới làm bước tiếp theo):

```powershell
npx playwright test C-phan-quyen -g "C7" --debug
```

Một cửa sổ "Playwright Inspector" hiện ra bên cạnh trình duyệt. Bấm nút **Step over** để làm từng bước một, hoặc nút **▶ Resume** để chạy tiếp tới hết.

Lưu ý: phần **C13** trong nhóm C gọi thẳng vào Supabase (không qua giao diện) nên không có trình duyệt để xem; các test này chỉ hiện kết quả Đạt/Hỏng.

**Trên máy, bộ test chạy trên trang thật** `https://crm-sale-6cz8.vercel.app`. Muốn thử bản đang chạy trên máy (`.\chay-app.ps1`), gõ trước: `$env:BASE_URL="http://127.0.0.1:8080"`.

## 4. Chạy trên GitHub (CI) với Pull Request

**CI** là "máy kiểm tra tự động" của GitHub. Dự án dùng quy trình **Pull Request có kiểm tra bắt buộc**: code mới phải qua test trước rồi mới được lên web thật.

**Quy trình mỗi lần có thay đổi:**
1. Code mới được đẩy lên một **nhánh riêng** (không đẩy thẳng lên `main`).
2. Mở một **Pull Request (PR)** từ nhánh đó vào `main`. PR giống như một "đề nghị gộp code" có chỗ để xem thay đổi và bình luận.
3. GitHub tự chạy **kiem-thu**. Bước đầu là **soát code (lint)**, mất khoảng 1–2 phút: `cargo fmt` xem code có trình bày đúng chuẩn không, `cargo clippy` tìm lỗi hay chỗ viết chưa tốt. Tiếp theo là **unit test** (`cargo test`, xem mục 7). Hỏng ở đây thì dừng luôn, khỏi chờ phần sau. Đạt thì GitHub dựng app từ code của PR, mở app ngay trên máy của GitHub (không đụng tới web thật), rồi chạy toàn bộ test. Mất khoảng 10 phút.
4. Trong trang PR hiện dấu ✓ xanh (đạt) hoặc ✗ đỏ (có test hỏng) cạnh dòng **kiem-thu**.
5. Xanh thì bấm **Merge pull request**. Code vào `main`, GitHub tự dựng lại app và cập nhật web thật trên Vercel (file `deploy.yml`).
6. Đỏ thì nút Merge bị khóa (khi đã bật branch protection ở dưới). Sửa code trên cùng nhánh, đẩy lên lại, test tự chạy lại.

File điều khiển: `.github/workflows/kiem-thu.yml` (chạy test) và `.github/workflows/deploy.yml` (cập nhật web thật).

**Việc cần làm một lần (đã xong):** 6 secrets trong **Settings → Secrets and variables → Actions**: `SUPABASE_URL`, `SUPABASE_PUBLISHABLE_KEY`, `TEST_PASSWORD_ADMIN`, `TEST_PASSWORD_LAN`, `TEST_PASSWORD_HUNG`, `TEST_PASSWORD_TUAN`.

**Bật chặn merge khi test hỏng (branch protection), làm một lần:**
1. Repo `crm-sale` trên GitHub → **Settings** → **Branches** → **Add classic branch protection rule**.
2. Ô **Branch name pattern**: gõ `main`.
3. Đánh dấu **Require a pull request before merging**. Bỏ dấu ô "Require approvals" (vì chỉ có một người làm).
4. Đánh dấu **Require status checks to pass before merging**, rồi ở ô tìm kiếm gõ `kiem-thu` và chọn nó. Đánh dấu thêm **Require branches to be up to date before merging**.
5. Đánh dấu **Do not allow bypassing the above settings** (để cả chủ repo cũng phải đi qua PR).
6. Bấm **Create**.

Từ đó, không ai đẩy thẳng lên `main` được nữa, và PR chỉ merge được khi **kiem-thu** xanh.

**PR chỉ sửa tài liệu** (chỉ có file `.md` ở bất kỳ đâu, hoặc file trong thư mục `doc/`): kiem-thu vẫn chạy nhưng bỏ qua soát code, unit test, dựng app và test trình duyệt, nên báo xanh sau khoảng 10 giây. Chỉ cần PR có thêm một file khác (code, cấu hình, test) là kiem-thu chạy đủ mọi bước.

**Soát code hỏng thì sửa thế nào:** bấm **Details**, xem bước nào đỏ. Bước `cargo fmt` đỏ: trên máy chạy `cargo fmt` (tự sửa cách trình bày) rồi đẩy lên lại. Bước `cargo clippy` đỏ: đọc dòng `warning:` hoặc `error:`, nó chỉ đúng file và dòng cần sửa. Trên máy kiểm tra trước bằng `cargo clippy --target wasm32-unknown-unknown -- -D warnings`.

**Xem kết quả:** trong PR, bấm **Details** cạnh dòng kiem-thu. Hoặc tab **Actions** → **Kiểm thử tự động** → bấm vào lần chạy → kéo xuống cuối → tải **bao-cao-kiem-thu** → giải nén → mở `index.html`. Test hỏng có kèm ảnh chụp màn hình và video.

**Chạy lại bằng tay:** tab Actions → **Kiểm thử tự động** → nút **Run workflow**.

**Lưu ý về dữ liệu:** app dựng trong PR vẫn dùng chung kho dữ liệu Supabase với web thật. Hiện chấp nhận được vì test chỉ tạo khách `TEST-...` rồi tự xóa. Khi đội đã dùng app với khách thật, nên tạo một dự án Supabase riêng cho test.

## 5. Dữ liệu thử

- Test tạo khách mới đều đặt tên bắt đầu bằng **`TEST-`** và số điện thoại bắt đầu bằng `0999`. Cuối mỗi lần chạy, bước dọn dẹp tự xóa hết, kể cả khi có test hỏng.
- Test **không sửa, không xóa** 10 khách mẫu. Test khóa tài khoản Tuấn (D5) luôn mở khóa lại ngay sau đó.
- Test import (J4) nhập 3 khách từ file ví dụ, rồi bước dọn dẹp xóa đi.
- Khi đội đã dùng app thật với khách thật, nên tạo một dự án Supabase riêng cho việc test để không đụng dữ liệu thật.

## 6. Những tình huống vẫn phải thử bằng tay

| Mã | Vì sao chưa tự động được |
|---|---|
| A7 | So giao diện tổng thể với `design.md` cần mắt người (test chỉ kiểm tra màu chính) |
| B10 | Nhận thư đặt lại mật khẩu thật cần một hộp thư thật |
| D3, J1, J2, J7, J8, J9 | App chưa làm xong các chức năng này (test-plan.md mục 6) |
| G6 | Người thật bấm dưới 30 giây trên điện thoại (test chỉ đo app có chậm không) |
| H10 | Đổi ngày lúc nửa đêm giờ Việt Nam |
| K5 | Điện thoại thật: Safari trên iPhone, Chrome trên Android |

## 7. Unit test (cargo test): kiểm tra từng hàm nhỏ

Ngoài bộ test bấm trên trình duyệt ở trên, dự án có **unit test**: kiểm tra riêng từng hàm nhỏ trong code Rust (tính ngày, định dạng tiền, số điện thoại, deal nằm im, ai xem được khách nào...). Chạy trong vài giây, không cần mở app, không cần mật khẩu, không đụng Supabase. Danh sách: `test-plan.md` nhóm **M**.

**Test nằm ở đâu:** theo thói quen chung của Rust, test nằm ngay **cuối file code** mà nó kiểm tra, trong phần bắt đầu bằng `#[cfg(test)] mod tests`. Ví dụ cuối `src/util.rs`:

```rust
/// Đầu số quốc tế +84 đổi thành 0: "+84 905 555 401" -> "0905555401".
#[test]
fn sdt_doi_84_thanh_0() {
    assert_eq!(normalize_phone("+84 905 555 401"), "0905555401");
}
```

Đọc: dòng `///` là chú thích tiếng Việt. `assert_eq!(A, B)` nghĩa là "A phải bằng B". `assert!(X)` nghĩa là "X phải đúng".

**Chạy trên máy:** mở PowerShell ở thư mục gốc dự án (không phải thư mục `test`):

```powershell
cd D:\ClaudeWorkspace\WebAppCRM
cargo test                 # chạy tất cả unit test
cargo test sdt             # chỉ chạy các test có chữ "sdt" trong tên
```

Kết quả cuối cùng có dạng `test result: ok. 48 passed; 0 failed`. Trên GitHub, bước **Unit test** trong kiem-thu chạy đúng lệnh này cho mỗi Pull Request. Có test hỏng thì dòng đó ghi `FAILED`, phía trên in tên test, giá trị thật (`left`) và giá trị mong đợi (`right`).

