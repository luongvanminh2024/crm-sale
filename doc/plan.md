# Kế hoạch xây dựng CRM Sale

_Phiên bản 2, ngày 14/12/2026. Tên app tạm thời: **CRM Sale**. Bản bấm thử: https://claude.ai/artifact/2CCauTC2ay5NobQ8Mbvh5j_

_Thiết kế giao diện nằm trong thư mục `design/` (xem `design/design.md`). Mọi màn hình ở mục 5 phải làm theo thiết kế đó._

---

## 1. Mục tiêu

Một trang web giúp đội sale từ 3 đến 10 người:

- **Gom thông tin khách hàng về một chỗ**, không còn nằm rải rác trong điện thoại hay sổ tay của từng người.
- **Không quên khách**: mỗi lần chăm sóc khách đều được ghi lại, kèm ngày hẹn liên hệ lại.
- **Biết ngay deal nào đang "nằm im"**: deal quá **3 ngày** không có hoạt động nào sẽ được đánh dấu.

## 2. Công nghệ (giải thích đơn giản)

| Thành phần | Dùng gì | Nói đơn giản là |
|---|---|---|
| Giao diện | **Rust + Dioxus** | Phần người dùng nhìn thấy và bấm vào. Code viết bằng Rust, chạy trong trình duyệt. |
| Dữ liệu và đăng nhập | **Supabase** | "Kho" lưu khách hàng, deal, hoạt động. Lo luôn việc đăng nhập và **chặn người không có quyền xem dữ liệu**. |
| Đưa lên mạng | **Vercel** | Nơi "treo" trang web để mọi người vào bằng một đường link. |
| Ngôn ngữ | Tiếng Việt mặc định, **nút chuyển sang tiếng Anh** | App nhớ lựa chọn của từng người trên máy họ. |
| Thiết bị | Điện thoại (xoay dọc và ngang) và máy tính | Giao diện tự co giãn theo màn hình. |

**Hai điều cần biết trước:**

1. **Phân quyền được khóa ở Supabase, không chỉ ở giao diện.** Nghĩa là dù ai đó cố tình "mò" thì nhân viên vẫn không thể lấy được khách của người khác. Supabase gọi tính năng này là _Row Level Security_ (khóa theo từng dòng dữ liệu).
2. **Việc admin tạo tài khoản cho nhân viên** cần một "chìa khóa quản trị" không được để lộ trên trình duyệt. Mình sẽ đặt nó trong một hàm nhỏ chạy trên Supabase (gọi là _Edge Function_). Đây là phần duy nhất không viết bằng Rust (viết bằng TypeScript, khoảng vài chục dòng).

## 3. Ai được làm gì

| Việc | Nhân viên | Admin |
|---|---|---|
| Đăng nhập | ✅ | ✅ |
| Tự đăng ký tài khoản | ❌ | ❌ (admin tạo cho nhân viên) |
| Tạo tài khoản nhân viên, khóa tài khoản khi nghỉ | ❌ | ✅ |
| Xem khách hàng | Chỉ khách mình phụ trách | Tất cả |
| Thêm khách mới | ✅ (tự động thuộc về mình) | ✅ (chọn người phụ trách) |
| Sửa khách hàng | Khách của mình | Tất cả |
| **Xóa** khách hàng | ❌ | ✅ (có hỏi xác nhận) |
| Chuyển khách sang nhân viên khác | ❌ | ✅ |
| Tạo, sửa deal và ghi hoạt động | Với khách của mình | Tất cả |
| Xem danh sách nhân viên và khách của từng người | ❌ | ✅ |
| Import khách hàng từ Excel | ❌ | ✅ |

**Quy tắc chống trùng:** khi nhập một **số điện thoại đã có** trong hệ thống, app **không cho tạo mới** và báo: _"Khách này đang do nhân viên A phụ trách, hãy liên hệ admin."_ (Nhân viên chỉ thấy tên người phụ trách, không thấy thông tin khách đó.)

## 4. Dữ liệu cần lưu

Có 4 "bảng" dữ liệu, giống 4 sheet trong Excel.

### 4.1. Nhân viên (`profiles`)
- Họ tên
- Email (dùng để đăng nhập)
- Vai trò: **admin** hoặc **nhân viên**
- Trạng thái: **đang làm** hoặc **đã khóa**
- Ngày tạo

### 4.2. Khách hàng (`customers`)
- Tên khách hàng (người hoặc công ty) — _bắt buộc_
- Số điện thoại — _bắt buộc, không được trùng_
- Email
- Zalo
- Địa chỉ
- Nguồn khách: Facebook, Giới thiệu, Gặp trực tiếp, Website, Khác
- Nhân viên phụ trách
- Ghi chú chung
- Ngày tạo, ngày sửa gần nhất

### 4.3. Deal / cơ hội bán hàng (`deals`)
Một khách có thể có nhiều deal.
- Khách hàng
- Tên deal (ví dụ "Báo giá 50 bộ bàn ghế")
- Giai đoạn: **Mới liên hệ → Đã tư vấn / gửi báo giá → Đang thương lượng → Chốt thành công / Thất bại**
- Giá trị dự kiến (VNĐ)
- Ngày dự kiến chốt
- Ngày tạo, ngày cập nhật

### 4.4. Hoạt động chăm sóc (`activities`)
- Khách hàng (và deal liên quan, nếu có)
- Loại: Gọi điện, Nhắn tin / Zalo, Gặp mặt, Email
- Ngày thực hiện
- Nội dung ngắn
- **Ngày hẹn liên hệ lại**
- Người ghi

**Deal "nằm im" được tính thế nào:** deal chưa ở giai đoạn "Chốt thành công" hoặc "Thất bại", và **đã hơn 3 ngày** không có hoạt động nào (tính từ hoạt động gần nhất của deal đó, hoặc từ ngày tạo deal nếu chưa có hoạt động). Giờ tính theo giờ Việt Nam.

## 5. Các màn hình

### Dùng chung
1. **Đăng nhập**: email + mật khẩu, có nút "Quên mật khẩu". Có nút đổi ngôn ngữ VI/EN.
2. **Khung chung**: thanh menu (trên máy tính nằm bên trái, trên điện thoại thu gọn thành nút ☰), nút VI/EN, tên người đang đăng nhập, nút đăng xuất.

### Nhân viên
3. **Trang chủ của tôi**
   - Việc cần làm hôm nay: khách hẹn liên hệ lại hôm nay hoặc **đã trễ hẹn** (tô màu đỏ)
   - Deal của tôi đang "nằm im"
4. **Danh sách khách hàng**: tìm theo tên hoặc số điện thoại, lọc theo nguồn khách. Nút "Thêm khách".
5. **Thêm / sửa khách hàng**: form các trường ở mục 4.2, báo trùng số điện thoại ngay khi nhập.
6. **Chi tiết khách hàng**: thông tin khách, các deal của khách, lịch sử hoạt động (mới nhất ở trên), nút "Ghi hoạt động" và "Thêm deal".
7. **Thêm / sửa deal**: form các trường ở mục 4.3.
8. **Ghi hoạt động**: form ngắn, làm cho thật nhanh trên điện thoại (chọn loại bằng nút bấm, ngày mặc định là hôm nay).
9. **Danh sách deal**: xem dạng bảng, lọc theo giai đoạn, deal "nằm im" có nhãn cảnh báo.

### Admin (thấy thêm)
10. **Trang tổng quan admin**
    - Số deal và tổng giá trị dự kiến ở mỗi giai đoạn
    - Tất cả deal "nằm im" của cả đội, kèm tên nhân viên
    - Kết quả từng nhân viên trong tháng: số deal chốt, tổng tiền chốt
11. **Nhân viên**: danh sách nhân viên → bấm vào một người để xem **các khách hàng người đó phụ trách**. Có nút tạo tài khoản mới, khóa / mở khóa.
12. **Chuyển khách**: chọn một hoặc nhiều khách → chuyển sang nhân viên khác (ví dụ khi có người nghỉ).
13. **Import từ Excel**: tải file mẫu, chọn file, **xem trước** các dòng sẽ nhập, các dòng lỗi (thiếu tên, trùng số điện thoại, email nhân viên không tồn tại) được báo rõ, rồi bấm "Nhập". **App nhập các dòng hợp lệ và bỏ qua các dòng lỗi**, sau đó báo lại đã nhập bao nhiêu dòng và dòng nào bị bỏ qua, vì sao.

## 6. Mẫu file Excel để import

Một sheet tên `KhachHang`, dòng 1 là tiêu đề, dữ liệu từ dòng 2:

| Tên khách hàng* | Số điện thoại* | Email | Zalo | Địa chỉ | Nguồn khách | Email nhân viên phụ trách* | Ghi chú |
|---|---|---|---|---|---|---|---|
| Nguyễn Văn An | 0901234567 | an.nguyen@gmail.com | 0901234567 | 12 Lê Lợi, Q1, TP.HCM | Facebook | lan@congty.vn | Quan tâm gói cơ bản |
| Công ty TNHH Minh Phát | 0283456789 | lienhe@minhphat.vn | | 45 Trần Hưng Đạo, Hà Nội | Giới thiệu | hung@congty.vn | Anh Tuấn giới thiệu |
| Trần Thị Bích | 0987654321 | | 0987654321 | Đà Nẵng | Gặp trực tiếp | lan@congty.vn | |

_Dấu * là bắt buộc._ Nguồn khách phải là một trong: Facebook, Giới thiệu, Gặp trực tiếp, Website, Khác. Số điện thoại sẽ được tự chuẩn hóa (bỏ khoảng trắng, dấu chấm, đổi +84 thành 0) trước khi kiểm tra trùng.

File `.xlsx` mẫu thật sẽ được làm ở bước 11 và đặt tại `doc/mau-import-khach-hang.xlsx`.

## 7. Thứ tự làm (từng bước nhỏ, bước nào cũng kiểm tra được)

Mỗi bước làm xong, Minh tự kiểm tra theo cột "Cách kiểm tra" rồi mới sang bước tiếp theo.

| # | Việc làm | Cách kiểm tra (Minh tự làm được) |
|---|---|---|
| 0 | **Chuẩn bị**: tạo tài khoản GitHub, Supabase, Vercel; cài Rust và công cụ Dioxus trên máy. Mình sẽ hướng dẫn từng lệnh. | Chạy một lệnh, trình duyệt mở ra trang "Xin chào". |
| 1 | **Khung app**: menu, nút VI/EN, giao diện co giãn. Chưa có dữ liệu thật. | Bấm VI/EN thấy chữ đổi. Mở trên điện thoại, xoay ngang dọc vẫn đẹp. |
| 2 | **Đưa lên Vercel ngay từ sớm.** Từ giờ mỗi lần cập nhật code là web tự cập nhật. | Mở đường link trên điện thoại, thấy đúng khung app ở bước 1. |
| 3 | **Tạo 4 bảng dữ liệu trên Supabase + khóa phân quyền.** Tạo sẵn 1 admin và 2 nhân viên thử. | Mình đưa danh sách tình huống, Minh xem kết quả trong trang quản trị Supabase (ví dụ: nhân viên A không đọc được khách của B). |
| 4 | **Đăng nhập / đăng xuất / quên mật khẩu.** | Đăng nhập bằng 3 tài khoản thử; sai mật khẩu thì báo lỗi; nhân viên không thấy menu của admin. |
| 5 | **Admin quản lý nhân viên**: tạo tài khoản, khóa / mở khóa. | Admin tạo một nhân viên mới, người đó đăng nhập được. Khóa xong thì không đăng nhập được nữa. |
| 6 | **Khách hàng**: danh sách, tìm kiếm, thêm, sửa, chặn trùng số điện thoại. Admin xóa được. | Nhân viên A thêm khách, B không thấy. B nhập trùng số thì bị báo "đang do A phụ trách". |
| 7 | **Deal**: thêm, sửa, đổi giai đoạn; danh sách deal. | Tạo deal, đổi giai đoạn, giá trị hiện đúng định dạng VNĐ. |
| 8 | **Hoạt động**: ghi hoạt động, ngày hẹn liên hệ lại, lịch sử trong trang chi tiết khách. | Ghi hoạt động trên điện thoại dưới 30 giây. Lịch sử hiện đúng thứ tự. |
| 9 | **Trang chủ nhân viên**: việc hôm nay, trễ hẹn, deal nằm im. | Tạo một hẹn cho hôm nay và một deal cũ hơn 3 ngày, cả hai hiện đúng chỗ. |
| 10 | **Admin**: trang tổng quan, mục Nhân viên (bấm vào xem khách của từng người), chuyển khách. | Số liệu khớp với dữ liệu thử. Chuyển khách từ A sang B: A hết thấy, B thấy. |
| 11 | **Import Excel** + file mẫu. | Import file mẫu thành công; file có dòng lỗi thì các dòng đúng vẫn được nhập, dòng lỗi bị bỏ qua và app chỉ ra đúng dòng nào, lỗi gì. |
| 12 | **Hoàn thiện**: dịch đủ tiếng Anh, sửa lỗi nhỏ, cho 2–3 nhân viên thật dùng thử 1 tuần. | Không còn chữ tiếng Việt khi chọn EN. Đội góp ý xong và đã sửa. |

**Gợi ý:** bước 0 đến 4 là "nền móng", làm xong thì phần còn lại đi nhanh hơn nhiều. Nếu muốn dùng sớm, sau bước 8 đội đã có thể bắt đầu nhập khách thật.

## 8. Chưa làm trong bản đầu (để sau nếu cần)

- Gửi thông báo nhắc hẹn qua Zalo / email / điện thoại (bản đầu chỉ nhắc trong app)
- Xuất báo cáo ra Excel
- Đính kèm file (hợp đồng, báo giá)
- App cài trên điện thoại (bản đầu là web, mở bằng trình duyệt)
