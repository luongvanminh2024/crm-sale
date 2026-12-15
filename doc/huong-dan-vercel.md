# Hướng dẫn đưa app CRM Sale lên Vercel

Làm một lần. Sau đó mỗi lần code mới được đưa lên nhánh `main` trên GitHub:

1. **GitHub** tự dựng app (khoảng 5–10 phút) rồi cất bản đã dựng vào nhánh `deploy`.
2. **Vercel** thấy nhánh `deploy` thay đổi thì treo bản mới lên mạng (vài giây).

Vì sao không để Vercel tự dựng: máy dựng của Vercel dùng hệ điều hành cũ, không chạy được công cụ Dioxus. Máy của GitHub mới hơn nên dựng được.

## Biến cần khai báo

Chỉ **2 biến**, khai báo trên **GitHub** (không phải Vercel). Lấy giá trị trong file `.env.local` trên máy (copy đúng phần sau dấu `=`).

| Tên biến | Là gì |
|---|---|
| `SUPABASE_URL` | Địa chỉ project Supabase |
| `SUPABASE_PUBLISHABLE_KEY` | Khóa công khai (bắt đầu bằng `sb_publishable_`) |

**Tuyệt đối không** khai báo `SUPABASE_SECRET_KEY`, `DATABASE_URL` hay các dòng `TEST_PASSWORD_...` ở bất kỳ đâu ngoài máy bạn.

Trên Vercel **không cần** biến nào. Nếu đã thêm 2 biến ở Vercel thì để đó cũng không sao.

## Phần A1: Khai báo 2 biến trên GitHub

1. Mở https://github.com/luongvanminh2024/crm-sale, bấm tab **Settings** (bánh răng, phía trên bên phải).
2. Ở thanh bên trái, chọn **Secrets and variables**, rồi **Actions**.
3. Ở tab **Secrets**, bấm **New repository secret**:
   - **Name**: `SUPABASE_URL`
   - **Secret**: dán giá trị từ `.env.local`
   - Bấm **Add secret**.
4. Làm lại bước 3 với `SUPABASE_PUBLISHABLE_KEY`.

## Phần A2: Cho GitHub dựng app lần đầu

1. Vẫn ở trang repo, bấm tab **Actions**.
2. Bên trái chọn **Dựng app và cập nhật nhánh deploy**, bấm **Run workflow** rồi bấm nút **Run workflow** màu xanh.
3. Chờ khoảng 5–10 phút đến khi có dấu tích xanh ✓.
   - Nếu có dấu ✗ đỏ: bấm vào, bấm vào bước bị đỏ, copy phần chữ báo lỗi và gửi cho Claude.

## Phần A3: Cho Vercel treo nhánh `deploy`

1. Vào https://vercel.com, mở project `crm-sale` (đã tạo lúc trước).
   - Nếu chưa có project: bấm **Add New…**, **Project**, **Import** cạnh `crm-sale`, Framework để **Other**, rồi bấm **Deploy** (lần này lỗi cũng không sao).
2. Bấm **Settings**, chọn **Environments**, chọn **Production**.
3. Ở mục **Branch Tracking**, đổi `main` thành `deploy`, bấm **Save**.
   - Giao diện cũ của Vercel: **Settings**, **Git**, mục **Production Branch**.
4. Bấm tab **Deployments**. Nếu chưa thấy bản mới từ nhánh `deploy`: quay lại GitHub, chạy lại Phần A2 lần nữa (sau khi đã đổi nhánh, Vercel sẽ nhận).
5. Khi bản dựng có chữ **Ready** và nhãn **Production**, bấm vào để mở web. Ghi lại địa chỉ web (dạng `https://crm-sale-xxxx.vercel.app`, xem ở mục **Domains**).

## Phần B: Chỉnh Supabase để đăng nhập chạy trên địa chỉ mới

1. Vào https://supabase.com/dashboard, mở project của app.
2. Ở thanh bên trái chọn **Authentication**, rồi chọn **URL Configuration**.
3. Ô **Site URL**: thay bằng địa chỉ web Vercel ở Phần A3, ví dụ `https://crm-sale-xxxx.vercel.app` (không có dấu `/` ở cuối). Bấm **Save**.
   - Đây là địa chỉ mà email "quên mật khẩu" sẽ dẫn người dùng về.
4. Ở mục **Redirect URLs**, bấm **Add URL** và thêm 2 dòng:
   - `https://crm-sale-xxxx.vercel.app/**` (địa chỉ web mới)
   - `http://127.0.0.1:8080/**` (để vẫn chạy thử được trên máy)
   Bấm **Save URLs**.
5. (Nên làm) Ở **Authentication**, chọn **Sign In / Providers**, tắt **Allow new users to sign up**, rồi bấm **Save**. Như vậy người lạ không tự tạo tài khoản được; chỉ admin cấp tài khoản.

## Phần C: Kiểm tra

1. Mở địa chỉ web Vercel trên máy tính và trên điện thoại.
2. Đăng nhập bằng `admin@congty.vn` (mật khẩu ở dòng `TEST_PASSWORD_ADMIN` trong `.env.local`). Thấy đủ 10 khách là đúng.
3. Đăng xuất, đăng nhập bằng `lan@congty.vn`. Chỉ thấy khách của Lan là đúng.
4. Đang ở một trang bất kỳ (ví dụ danh sách khách), bấm F5. Trang vẫn mở đúng, không báo "404".

## Lưu ý

- Đăng nhập bằng email và mật khẩu không phụ thuộc địa chỉ web, nên chạy được ngay sau Phần A. Phần B cần cho email "quên mật khẩu" và để an toàn hơn.
- App hiện mới gửi được email "quên mật khẩu". Màn hình để đặt mật khẩu mới sau khi bấm link trong email chưa làm (sẽ làm ở bước sau).
- Nếu sau này đổi giá trị 2 biến trên GitHub, vào tab **Actions** và chạy lại **Run workflow** (Phần A2) thì app mới nhận giá trị mới.
