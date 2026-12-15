# Hướng dẫn đưa app CRM Sale lên Vercel

Làm một lần. Sau đó mỗi lần code mới được đưa lên GitHub, Vercel tự dựng lại và web tự cập nhật.

## Biến môi trường cần khai báo trên Vercel

Chỉ **2 biến**. Lấy giá trị trong file `.env.local` trên máy (copy đúng phần sau dấu `=`).

| Tên biến | Là gì |
|---|---|
| `SUPABASE_URL` | Địa chỉ project Supabase |
| `SUPABASE_PUBLISHABLE_KEY` | Khóa công khai (bắt đầu bằng `sb_publishable_`) |

**Tuyệt đối không** khai báo `SUPABASE_SECRET_KEY`, `DATABASE_URL` hay các dòng `TEST_PASSWORD_...` lên Vercel. Đó là chìa khóa quản trị và mật khẩu, chỉ nằm trên máy bạn.

## Phần A: Đưa app lên Vercel

1. Vào https://vercel.com, bấm **Sign Up** (hoặc **Log In**), chọn **Continue with GitHub** và đăng nhập bằng tài khoản GitHub `luongvanminh2024`.
2. Ở trang chính của Vercel, bấm **Add New…** rồi chọn **Project**.
3. Ở mục **Import Git Repository**, tìm `crm-sale`.
   - Nếu không thấy: bấm **Adjust GitHub App Permissions** (hoặc **Configure GitHub App**), cho Vercel quyền đọc repository `crm-sale`, rồi quay lại.
4. Bấm **Import** cạnh `crm-sale`.
5. Ở trang cấu hình:
   - **Project Name**: để `crm-sale` (tên này sẽ thành địa chỉ web, ví dụ `crm-sale.vercel.app`).
   - **Framework Preset**: để **Other**.
   - **Build and Output Settings**: không cần chỉnh, app đã có sẵn file `vercel.json`.
6. Mở mục **Environment Variables**, thêm lần lượt 2 biến ở bảng trên:
   - Ô **Key**: gõ tên biến, ví dụ `SUPABASE_URL`.
   - Ô **Value**: dán giá trị từ `.env.local`.
   - Bấm **Add**. Làm tương tự với `SUPABASE_PUBLISHABLE_KEY`.
7. Bấm **Deploy**. Lần đầu mất khoảng **5–10 phút** vì Vercel phải cài Rust. Những lần sau nhanh hơn.
8. Khi thấy chữ **Congratulations!**, bấm vào hình trang web để mở. Ghi lại địa chỉ web (dạng `https://crm-sale-xxxx.vercel.app`). Địa chỉ chính xác xem ở mục **Domains** trong trang project.

Nếu bước 7 báo lỗi (chữ đỏ, **Build Failed**): bấm vào bản dựng đó, copy phần chữ báo lỗi ở cuối và gửi cho Claude.

## Phần B: Chỉnh Supabase để đăng nhập chạy trên địa chỉ mới

1. Vào https://supabase.com/dashboard, mở project của app.
2. Ở thanh bên trái chọn **Authentication**, rồi chọn **URL Configuration**.
3. Ô **Site URL**: thay bằng địa chỉ web Vercel ở bước A8, ví dụ `https://crm-sale-xxxx.vercel.app` (không có dấu `/` ở cuối). Bấm **Save**.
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
- Nếu sau này đổi giá trị biến trên Vercel, phải vào tab **Deployments**, bấm **⋯** ở bản mới nhất, chọn **Redeploy** thì app mới nhận giá trị mới.
