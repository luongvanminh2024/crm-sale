# Kế hoạch kiểm thử CRM Sale

_Phiên bản 1, ngày 15/12/2026. Dựa trên `doc/plan.md` (phiên bản 2) và code hiện có trong `D:\ClaudeWorkspace\WebAppCRM`._

---

## 1. Mục đích

Kiểm tra xem app CRM Sale đã làm **đúng như `plan.md` mô tả** chưa, trước khi cho nhân viên thật dùng. Ưu tiên cao nhất là **phân quyền**: nhân viên không bao giờ được thấy khách của người khác.

Tài liệu này chỉ là **kế hoạch**: liệt kê cần thử gì, thử thế nào và kết quả đúng phải ra sao. Chưa chạy thử.

## 2. Phạm vi

**Có kiểm tra:** tất cả chức năng ở mục 3, 5 và 6 của `plan.md`: đăng nhập, phân quyền, khách hàng, deal, hoạt động, trang chủ nhân viên, trang admin, chuyển khách, import Excel, đổi ngôn ngữ, dùng trên điện thoại.

**Không kiểm tra:** những thứ `plan.md` mục 8 ghi là "chưa làm trong bản đầu" (nhắc hẹn qua Zalo/email, xuất Excel, đính kèm file, app cài trên điện thoại). Cũng chưa kiểm tra tốc độ khi có hàng nghìn khách.

## 3. Chuẩn bị trước khi thử

### 3.1. Nơi chạy app
- **Trên máy tính:** chạy `.\chay-app.ps1`, mở `http://127.0.0.1:8080`.
- **Trên mạng (Vercel):** theo README thì chưa đưa lên. Khi đã có đường link Vercel, chạy lại nhóm A, B, C và K trên đường link đó.
- **Điện thoại:** cần đường link Vercel. Nếu chưa có, dùng chế độ giả lập điện thoại của Chrome (bấm F12, rồi bấm biểu tượng điện thoại) để thử tạm.

### 3.2. Tài khoản thử

| Tài khoản | Vai trò | Tên hiện trong app |
|---|---|---|
| admin@congty.vn | Admin | Minh |
| lan@congty.vn | Nhân viên | Lan |
| hung@congty.vn | Nhân viên | Hùng |
| tuan@congty.vn | Nhân viên | Tuấn |

Mật khẩu nằm trong file `.env.local` (các dòng `TEST_PASSWORD_...`). **Không chép mật khẩu vào tài liệu này, vào ảnh chụp màn hình hay vào tin nhắn báo lỗi.**

**Mẹo:** để thử hai người cùng lúc (ví dụ Lan và Hùng), mở một cửa sổ Chrome thường và một cửa sổ ẩn danh (Ctrl+Shift+N), mỗi cửa sổ đăng nhập một người.

### 3.3. Dữ liệu mẫu

Script `supabase\tao-tai-khoan-va-du-lieu-mau.ps1` tạo sẵn **10 khách, 11 deal, 13 hoạt động**. Ngày tháng trong dữ liệu mẫu tính theo **ngày chạy script**, gọi là **ngày N**. Các con số "mong đợi" ở mục 5 đúng khi thử vào ngày N. Thử vào ngày sau đó thì một số con số sẽ đổi (deal nằm im lâu hơn, thêm khách trễ hẹn), nên tốt nhất là thử các nhóm H và I ngay trong ngày N.

**Khách của từng người:**

| Nhân viên | Khách phụ trách | Số khách |
|---|---|---|
| Lan | Nguyễn Văn An, Trần Thị Bích, Cửa hàng Hoa Mai, Nhà hàng Bếp Quê | 4 |
| Hùng | Công ty TNHH Minh Phát, Lê Quốc Bảo, Đỗ Minh Khang | 3 |
| Tuấn | Công ty CP Sao Việt, Phạm Thu Hà, Võ Hoàng Yến | 3 |
| **Admin thấy** | **tất cả** | **10** |

**Deal theo giai đoạn (admin thấy):**

| Giai đoạn | Số deal | Tổng giá trị |
|---|---|---|
| Mới liên hệ | 3 | 69.000.000 ₫ |
| Đã tư vấn / gửi báo giá | 3 | 90.000.000 ₫ |
| Đang thương lượng | 2 | 330.000.000 ₫ |
| Chốt thành công | 2 | 105.000.000 ₫ |
| Thất bại | 1 | 12.000.000 ₫ |

**Vào ngày N, app phải tính ra:**

| Nội dung | Kết quả đúng |
|---|---|
| Deal nằm im của cả đội | 4 deal: Báo giá 50 bộ bàn ghế (Hùng, 8 ngày), Thẻ thành viên 200 khách (Lan, 6 ngày), Thiết kế showroom (Lan, 5 ngày), Hợp đồng bảo trì năm (Tuấn, 4 ngày) |
| Việc hôm nay của Lan | 3 khách: Nguyễn Văn An (hẹn hôm nay), Trần Thị Bích và Nhà hàng Bếp Quê (trễ hẹn, tô đỏ) |
| Việc hôm nay của Hùng | 1 khách: Công ty TNHH Minh Phát (trễ hẹn) |
| Việc hôm nay của Tuấn | Không có |
| Kết quả tháng này | Lan: 1 deal chốt, 25.000.000 ₫. Tuấn: 1 deal chốt, 80.000.000 ₫. Hùng: 0 |

## 4. Cách ghi kết quả

Mỗi tình huống ở mục 5 có một ô **Kết quả**. Ghi một trong ba:

- **Đạt**: app làm đúng như cột "Kết quả đúng".
- **Lỗi**: app làm khác. Ghi lỗi theo mẫu ở mục 8.
- **Chưa làm được**: chức năng chưa có, hoặc chưa đủ điều kiện để thử (ví dụ chưa có link Vercel).

**Mức độ lỗi:**
- **Nghiêm trọng**: lộ dữ liệu khách của người khác, mất dữ liệu, không đăng nhập được, app trắng trang.
- **Cao**: một chức năng chính không chạy (không thêm được khách, không ghi được hoạt động...).
- **Thấp**: sai chữ, lệch giao diện, thiếu bản dịch tiếng Anh.

## 5. Các tình huống kiểm thử

Nhóm được xếp theo thứ tự các bước trong `plan.md` mục 7. Cột "Ai" là tài khoản dùng để thử.

### A. Khung app, đổi ngôn ngữ (bước 1, 12)

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| A1 | Chưa đăng nhập | Mở app lần đầu | Trang đăng nhập hiện bằng tiếng Việt | |
| A2 | Chưa đăng nhập | Bấm nút EN ở trang đăng nhập | Mọi chữ đổi sang tiếng Anh | |
| A3 | Lan | Đăng nhập, bấm EN, rồi bấm F5 tải lại trang | Vẫn là tiếng Anh (app nhớ lựa chọn) | |
| A4 | Admin | Chọn EN, đi qua **tất cả** màn hình (kể cả thông báo lỗi, hộp xác nhận xóa, trang import) | Không còn chữ tiếng Việt nào của app. (Tên khách, ghi chú là dữ liệu nên vẫn tiếng Việt, không tính.) | |
| A5 | Lan | Nhìn khung trang trên máy tính | Menu nằm bên trái, có tên "Lan", nút VI/EN, nút đăng xuất | |
| A6 | Lan | Gõ một địa chỉ không có, ví dụ `/abc` | Hiện trang "không tìm thấy", không trắng trang | |
| A7 | Admin | So giao diện với `design/design.md` (màu, nút, nhãn trễ hẹn đỏ, nhãn nằm im cam) | Giống bản thiết kế | |

### B. Đăng nhập, đăng xuất, quên mật khẩu (bước 4)

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| B1 | Admin | Đăng nhập đúng | Vào trang **Tổng quan** admin | |
| B2 | Lan | Đăng nhập đúng | Vào **Trang chủ của tôi** | |
| B3 | Hùng, Tuấn | Đăng nhập đúng | Vào trang chủ, đúng tên mình ở góc | |
| B4 | Lan | Nhập sai mật khẩu | Báo lỗi sai email hoặc mật khẩu, không vào được | |
| B5 | – | Nhập email không có trong hệ thống | Báo lỗi giống B4 (không tiết lộ email có tồn tại hay không) | |
| B6 | – | Để trống email hoặc mật khẩu rồi bấm Đăng nhập | Báo lỗi, không gửi đi | |
| B7 | Lan | Đăng nhập, rồi F5 tải lại trang | Vẫn đăng nhập, dữ liệu hiện lại | |
| B8 | Lan | Bấm Đăng xuất, rồi bấm nút Back của trình duyệt | Quay về trang đăng nhập, không thấy dữ liệu cũ | |
| B9 | – | Bấm "Quên mật khẩu" khi chưa nhập email | Nhắc nhập email | |
| B10 | – | Nhập email rồi bấm "Quên mật khẩu" | Báo "đã gửi email". _Lưu ý: các email @congty.vn là email giả nên sẽ không nhận được thư. Muốn thử thật thì cần một tài khoản dùng email thật. Supabase cũng giới hạn vài email mỗi giờ._ | |
| B11 | Lan | Ngắt mạng (tắt Wi-Fi) rồi đăng nhập | Báo lỗi mạng dễ hiểu, không trắng trang | |

### C. Phân quyền: ai thấy gì (bước 3, quan trọng nhất)

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| C1 | Lan | Mở Danh sách khách hàng | Đúng 4 khách của Lan (xem bảng 3.3) | |
| C2 | Hùng | Mở Danh sách khách hàng | Đúng 3 khách của Hùng | |
| C3 | Tuấn | Mở Danh sách khách hàng | Đúng 3 khách của Tuấn | |
| C4 | Admin | Mở Danh sách khách hàng | Đủ 10 khách | |
| C5 | Lan | Mở Danh sách deal | Chỉ deal của khách Lan phụ trách | |
| C6 | Lan | Tìm theo tên "Minh Phát" hoặc số `0285551000` (khách của Hùng) | Không ra kết quả | |
| C7 | Admin, rồi Lan | Admin mở chi tiết khách của Hùng, chép địa chỉ trên thanh địa chỉ (dạng `/khach-hang/<số>`). Đăng nhập Lan ở cửa sổ khác, dán địa chỉ đó | Lan **không** thấy thông tin khách này (báo không tìm thấy hoặc không có quyền) | |
| C8 | Lan | Làm như C7 với địa chỉ sửa khách (`/khach-hang/<số>/sua`), thêm deal (`/khach-hang/<số>/them-deal`) và ghi hoạt động (`/khach-hang/<số>/ghi-hoat-dong`) của khách Hùng | Không mở được form, không lưu được gì | |
| C9 | Lan | Nhìn menu | Không có mục Tổng quan, Nhân viên, Chuyển khách, Import Excel | |
| C10 | Lan | Gõ thẳng địa chỉ `/tong-quan`, `/nhan-vien`, `/chuyen-khach`, `/import-excel` | Báo không có quyền, không hiện dữ liệu | |
| C11 | Lan | Mở chi tiết một khách của mình | Không có nút Xóa khách | |
| C12 | Hùng | Mở lịch sử hoạt động của khách mình | Thấy đúng tên người ghi; không thấy email của nhân viên khác ở bất kỳ đâu | |
| C13 | – | **Kiểm tra sâu** (nhờ Claude làm): gọi thẳng vào Supabase bằng tài khoản Lan, bỏ qua giao diện, thử đọc, sửa, xóa khách của Hùng; thử đọc khi chưa đăng nhập | Supabase từ chối tất cả. Đây là bằng chứng phân quyền được khóa ở Supabase chứ không chỉ ẩn trên giao diện | |

### D. Admin quản lý nhân viên (bước 5)

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| D1 | Admin | Mở mục Nhân viên | Thấy 4 người, đúng vai trò, trạng thái "Đang làm", số khách: Lan 4, Hùng 3, Tuấn 3 | |
| D2 | Admin | Bấm vào tên Lan | Thấy đúng 4 khách Lan phụ trách, kèm deal của từng khách | |
| D3 | Admin | Tạo tài khoản mới (tên + email), rồi đăng nhập bằng tài khoản đó | Tạo được, người mới đăng nhập được và vào trang chủ nhân viên. **Xem mục 6: chức năng này chưa làm xong** | |
| D4 | Admin | Tạo tài khoản với email đã có (ví dụ lan@congty.vn), hoặc email sai dạng, hoặc bỏ trống tên | Báo lỗi ngay dưới ô nhập, không tạo | |
| D5 | Admin, Tuấn | Admin khóa Tuấn. Tuấn đăng nhập | Tuấn không vào được, có thông báo tài khoản bị khóa / không có hồ sơ | |
| D6 | Admin, Tuấn | Tuấn đang đăng nhập ở cửa sổ khác thì admin khóa. Tuấn bấm F5 | Tuấn không còn thấy dữ liệu khách | |
| D7 | Admin, Tuấn | Admin mở khóa Tuấn, Tuấn đăng nhập lại | Vào được, thấy lại đủ 3 khách | |
| D8 | Admin | Khi Tuấn đang bị khóa, mở Chuyển khách | Tuấn không có trong danh sách người nhận | |

### E. Khách hàng (bước 6)

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| E1 | Lan | Tìm "bích" (chữ thường, không cần đủ tên) | Ra Trần Thị Bích | |
| E2 | Lan | Tìm theo một phần số điện thoại, ví dụ `5551777` | Ra Cửa hàng Hoa Mai | |
| E3 | Lan | Lọc nguồn "Facebook" | Chỉ còn Nguyễn Văn An và Nhà hàng Bếp Quê | |
| E4 | Lan | Thêm khách mới đủ thông tin, số `0909000111` | Lưu được, khách thuộc về Lan, hiện trong danh sách | |
| E5 | Hùng | Kiểm tra lại sau E4 | Hùng **không** thấy khách Lan vừa thêm | |
| E6 | Hùng | Thêm khách với số `0905551234` (đang là khách của Lan) | **Không cho lưu**, báo "Khách này đang do nhân viên Lan phụ trách, hãy liên hệ admin". Không hiện tên, địa chỉ hay thông tin nào khác của khách đó | |
| E7 | Hùng | Như E6 nhưng gõ số kiểu khác: `0905 551 234`, `090.555.1234`, `+84905551234` | Vẫn bị chặn như E6 (app tự chuẩn hóa số) | |
| E8 | Lan | Thêm khách trùng số với khách của chính mình | Bị chặn, báo trùng | |
| E9 | Lan | Sửa một khách của mình nhưng giữ nguyên số điện thoại | Lưu được (không tự báo trùng với chính nó) | |
| E10 | Lan | Sửa số điện thoại thành số đang thuộc khách khác | Bị chặn, báo trùng | |
| E11 | Lan | Bỏ trống tên, hoặc bỏ trống số điện thoại | Báo lỗi ở đúng ô, không lưu | |
| E12 | Lan | Nhập số điện thoại có chữ hoặc quá ngắn (ví dụ `12345`) | Báo lỗi, không lưu | |
| E13 | Lan | Sửa ghi chú một khách, lưu | Ghi chú mới hiện ra; ngày sửa gần nhất là hôm nay | |
| E14 | Admin | Thêm khách mới, chọn người phụ trách là Hùng | Khách thuộc về Hùng; Hùng thấy, Lan không thấy | |
| E15 | Admin | Sửa khách của Tuấn | Lưu được | |
| E16 | Admin | Tạo một khách thử, thêm 1 deal và 1 hoạt động cho nó, rồi bấm Xóa → bấm **Hủy** ở hộp xác nhận | Khách vẫn còn | |
| E17 | Admin | Làm lại E16 nhưng bấm **Xóa** ở hộp xác nhận | Khách biến mất, deal và hoạt động của khách đó cũng biến mất. _Chỉ xóa khách thử, không xóa khách mẫu_ | |

### F. Deal (bước 7)

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| F1 | Lan | Vào chi tiết khách, bấm "Thêm deal", nhập tên, giá trị `85000000`, ngày dự kiến chốt | Lưu được, deal hiện trong chi tiết khách và danh sách deal | |
| F2 | Lan | Xem giá trị deal vừa tạo | Tiếng Việt: `85.000.000 ₫`. Tiếng Anh: `85,000,000 ₫` | |
| F3 | Lan | Đổi giai đoạn deal lần lượt qua 5 giai đoạn | Lưu được mỗi lần, nhãn màu đổi theo | |
| F4 | Lan | Bỏ trống tên deal; nhập giá trị âm hoặc có chữ | Báo lỗi, không lưu | |
| F5 | Lan | Danh sách deal → lọc từng giai đoạn | Chỉ hiện deal ở giai đoạn đã chọn | |
| F6 | Lan | Nhìn danh sách deal vào ngày N | Thiết kế showroom và Thẻ thành viên 200 khách có nhãn "nằm im" | |
| F7 | Admin | Danh sách deal | Thấy đủ 11 deal mẫu, kèm tên khách | |

### G. Ghi hoạt động (bước 8)

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| G1 | Lan | Chi tiết khách → "Ghi hoạt động" | Form mở, loại chọn bằng nút bấm, ngày mặc định là hôm nay | |
| G2 | Lan | Ghi hoạt động "Gọi điện", có chọn deal, có ngày hẹn liên hệ lại | Lưu được, hiện ở **đầu** lịch sử hoạt động | |
| G3 | Lan | Ghi hoạt động không chọn deal | Lưu được | |
| G4 | Lan | Bỏ trống nội dung | Báo lỗi, không lưu | |
| G5 | Lan | Xem lịch sử của Nguyễn Văn An | Mới nhất ở trên, ghi đúng người ghi là Lan | |
| G6 | Lan, trên điện thoại | Bấm giờ từ lúc mở chi tiết khách đến lúc lưu xong một hoạt động | **Dưới 30 giây** | |

### H. Trang chủ nhân viên (bước 9)

Thử vào **ngày N** để so với bảng ở mục 3.3.

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| H1 | Lan | Mở Trang chủ | Việc cần làm: 3 khách. Nguyễn Văn An (hôm nay), Trần Thị Bích và Nhà hàng Bếp Quê (trễ hẹn, **tô đỏ**). Khách trễ lâu nhất ở trên | |
| H2 | Hùng | Mở Trang chủ | Việc cần làm: 1 khách (Minh Phát, trễ hẹn, tô đỏ). Deal nằm im: Báo giá 50 bộ bàn ghế | |
| H3 | Tuấn | Mở Trang chủ | Không có việc cần làm. Deal nằm im: Hợp đồng bảo trì năm | |
| H4 | Lan | Ghi hoạt động mới cho Trần Thị Bích với ngày hẹn là 7 ngày sau, quay lại Trang chủ | Trần Thị Bích biến mất khỏi danh sách trễ hẹn (chỉ hoạt động mới nhất được tính) | |
| H5 | Lan | Ghi hoạt động cho Cửa hàng Hoa Mai với ngày hẹn là hôm nay | Hoa Mai hiện trong việc hôm nay, không tô đỏ | |
| H6 | Lan | Ghi hoạt động cho deal "Thiết kế showroom", **ngày thực hiện = 3 ngày trước** | Deal **không** còn nằm im (đúng 3 ngày chưa tính là nằm im) | |
| H7 | Lan | Đổi ngày thực hiện ở H6 thành 4 ngày trước (hoặc ghi một hoạt động khác cho deal khác với ngày 4 ngày trước, không có hoạt động mới hơn) | Deal **có** nhãn nằm im, ghi "4 ngày" | |
| H8 | Lan | Ghi hoạt động hôm nay cho deal "Thẻ thành viên 200 khách" | Deal hết nằm im | |
| H9 | Lan | Chuyển một deal đang nằm im sang "Thất bại" | Deal không còn trong danh sách nằm im | |
| H10 | Bất kỳ | Thử lúc gần nửa đêm (khoảng 23:30 đến 00:30 giờ Việt Nam) | Ngày "hôm nay" đổi đúng lúc 00:00 giờ Việt Nam, không lệch 7 tiếng | |

### I. Trang admin: tổng quan, nhân viên, chuyển khách (bước 10)

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| I1 | Admin | Mở Tổng quan vào ngày N | Số deal và tổng tiền từng giai đoạn đúng bảng ở mục 3.3 | |
| I2 | Admin | Xem phần deal nằm im | Đúng 4 deal ở mục 3.3, có tên nhân viên, xếp theo số ngày nằm im giảm dần | |
| I3 | Admin | Xem kết quả tháng | Lan 1 deal / 25.000.000 ₫; Tuấn 1 deal / 80.000.000 ₫; Hùng 0 | |
| I4 | Admin, Hùng | Hùng chuyển một deal sang "Chốt thành công". Admin tải lại Tổng quan | Kết quả tháng của Hùng tăng đúng số tiền deal đó | |
| I5 | Admin | Chuyển khách: chọn **một** khách của Tuấn (Võ Hoàng Yến) sang Hùng | Báo thành công | |
| I6 | Tuấn, Hùng | Tải lại trang sau I5 | Tuấn **hết** thấy Võ Hoàng Yến; Hùng thấy, kèm đủ deal và lịch sử hoạt động cũ | |
| I7 | Admin | Chuyển **nhiều** khách cùng lúc (2 khách của Lan sang Tuấn) | Cả 2 đều đổi người phụ trách; số khách ở mục Nhân viên cập nhật đúng | |
| I8 | Admin | Bấm chuyển mà chưa chọn khách nào | Không làm gì, có nhắc chọn khách | |
| I9 | Admin | Chuyển lại các khách ở I5, I7 về như cũ | Dữ liệu trở về như bảng 3.3 | |

### J. Import khách từ Excel (bước 11)

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| J1 | Admin | Bấm "Tải file mẫu" | Tải về file `.xlsx` đúng mẫu ở `plan.md` mục 6 (sheet `KhachHang`). **Xem mục 6: chưa làm xong** | |
| J2 | Admin | Chọn một file Excel thật có 3 dòng đúng | Bảng xem trước hiện **đúng nội dung file đã chọn**. **Xem mục 6: chưa làm xong** | |
| J3 | Admin | Bấm "Dùng file ví dụ" | Xem trước 6 dòng: dòng 2, 3, 7 hợp lệ; dòng 4 lỗi thiếu tên; dòng 5 lỗi trùng số (Nguyễn Văn An); dòng 6 lỗi email nhân viên không tồn tại | |
| J4 | Admin | Bấm "Nhập" sau J3 | Báo đã nhập 3 dòng, bỏ qua 3 dòng (dòng 4, 5, 6) và nói rõ lý do từng dòng | |
| J5 | Lan, Hùng, Tuấn | Xem danh sách khách sau J4 | Lan có thêm Vũ Thị Mai, Hùng có thêm Công ty TNHH Đại Lộc (số lưu là `0285551402`), Tuấn có thêm Trường Mầm Non Ánh Dương | |
| J6 | Admin | Import lại đúng file ở J3 lần nữa | Không nhập thêm gì; cả 3 dòng trước đây hợp lệ giờ bị báo trùng số | |
| J7 | Admin | File có 2 dòng trùng số với nhau | Dòng đầu nhập được, dòng sau báo "trùng trong file" | |
| J8 | Admin | File có nguồn khách lạ (ví dụ "TikTok") | Nhập được, nguồn khách thành "Khác" | |
| J9 | Admin | File sai định dạng (ví dụ file ảnh đổi đuôi thành .xlsx) hoặc file rỗng | Báo lỗi dễ hiểu, không nhập gì, không trắng trang | |

### K. Điện thoại và màn hình nhỏ

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| K1 | Lan | Mở app trên điện thoại, xoay dọc | Menu thu thành nút ☰; bấm ☰ mở menu, bấm mục là menu đóng lại | |
| K2 | Lan | Xoay ngang | Không bị tràn chữ, không phải kéo ngang cả trang | |
| K3 | Admin | Mở danh sách khách và trang Tổng quan trên điện thoại | Bảng đọc được (kéo ngang trong bảng thì được, cả trang thì không) | |
| K4 | Lan | Ghi hoạt động trên điện thoại | Nút đủ to để bấm bằng ngón tay; bàn phím không che nút Lưu | |
| K5 | Lan | Thử trên Chrome (Android) và Safari (iPhone) nếu có | Chạy giống nhau | |

### L. An toàn key và mật khẩu

| Mã | Ai | Cách làm | Kết quả đúng | Kết quả |
|---|---|---|---|---|
| L1 | – | Mở repo `crm-sale` trên GitHub | Không có file `.env.local`; không có mật khẩu hay key bí mật nào trong code | |
| L2 | – | **Nhờ Claude làm**: tìm trong bản app đã build xem có lẫn `SUPABASE_SECRET_KEY` hay không | Không có. Chỉ có `SUPABASE_URL` và key công khai (publishable) | |
| L3 | – | Làm vài thao tác rồi mở Console của trình duyệt (F12) | Không in ra mật khẩu, token hay key | |

### M. Unit test: kiểm tra từng hàm nhỏ (tự động, không cần trình duyệt)

Các test này nằm ngay **cuối file code** (phần `mod tests`), chạy bằng lệnh `cargo test` ở thư mục gốc dự án, mất vài giây. Chúng không mở app và không gọi Supabase. Cách chạy: xem `HUONG-DAN.md` mục 7.

| Mã | File code | Kiểm tra gì |
|---|---|---|
| M1 | `src/util.rs` | Ngày tháng: đổi qua lại, năm nhuận, hiện dd/mm/yyyy, đọc yyyy-mm-dd, ngày sai thì bỏ qua |
| M2 | `src/util.rs` | Giờ Supabase (UTC) đổi sang ngày Việt Nam: 17:00 UTC đã là ngày hôm sau |
| M3 | `src/util.rs` | Tiền: `85.000.000 ₫` (tiếng Việt), `85,000,000 ₫` (tiếng Anh) |
| M4 | `src/util.rs` | Số điện thoại: bỏ khoảng trắng, dấu chấm, gạch; đổi `+84` thành `0` |
| M5 | `src/util.rs` | Chữ viết tắt ảnh đại diện: "Nguyễn Văn An" thành "NA" |
| M6 | `src/data.rs` | Deal nằm im: đếm từ lần hoạt động gần nhất của deal; quá 3 ngày mới tính; deal đã đóng không tính |
| M7 | `src/data.rs` | Việc cần làm hôm nay: hẹn hôm nay hoặc trễ hẹn; trễ lâu nhất lên đầu; chỉ khách mình được xem |
| M8 | `src/data.rs` | Nhân viên chỉ thấy khách và deal của mình; admin thấy hết |
| M9 | `src/data.rs` | Trùng số điện thoại (kể cả gõ kiểu khác); sửa khách không báo trùng với chính mình |
| M10 | `src/data.rs` | Xóa khách thì xóa luôn deal và hoạt động; lịch sử mới nhất ở trên; giai đoạn deal, nguồn khách |
| M11 | `src/i18n.rs` | Hai file ngôn ngữ có cùng bộ khóa, không chữ nào để trống, mọi lựa chọn đều có chữ |
| M12 | `src/pages/customers.rs` | Số điện thoại hợp lệ: 8 đến 12 chữ số |
| M13 | `src/pages/import.rs` | Soát từng dòng Excel: thiếu tên, thiếu SĐT, trùng khách đã có, trùng trong file, nhân viên sai hoặc đã khóa |

## 6. Những phần đã biết là chưa xong

Khi đọc code (ngày 15/12/2026), mình thấy mấy chỗ sau chưa làm xong. Các tình huống liên quan nhiều khả năng sẽ ra **"Chưa làm được"**; vẫn nên giữ trong danh sách để thử lại khi đã làm xong.

| Phần | Tình trạng trong code | Tình huống bị ảnh hưởng |
|---|---|---|
| Admin tạo tài khoản nhân viên | Bấm "Tạo" chỉ hiện thông báo "cần máy chủ". Hàm Edge Function trên Supabase chưa được viết (bước 5 của `plan.md`) | D3 |
| Tải file Excel mẫu | Nút chỉ hiện thông báo, chưa tải file. File `doc/mau-import-khach-hang.xlsx` chưa có | J1 |
| Đọc file Excel thật | Chọn file nào thì app cũng hiện **6 dòng ví dụ cố định**, chưa đọc nội dung file | J2, J7, J8, J9 |
| Đưa lên Vercel | README ghi là "bước sau" | Thử trên điện thoại thật (nhóm K) |

## 7. Thứ tự thử và khi nào coi là xong

**Thứ tự đề xuất** (khoảng 3–4 tiếng nếu làm một mình):

1. Chạy script dữ liệu mẫu (nếu chưa), ghi lại **ngày N**.
2. Nhóm **B** (đăng nhập) và **C** (phân quyền) trước. Nếu C có lỗi thì dừng lại sửa trước, vì đây là lỗi nghiêm trọng.
3. Nhóm **H** và **I** (các con số phụ thuộc ngày N), trong ngày N.
4. Nhóm **E, F, G** (thêm, sửa dữ liệu).
5. Nhóm **D, J** (admin quản lý nhân viên, import).
6. Nhóm **A, K, L** (ngôn ngữ, điện thoại, an toàn).

**Coi là xong khi:**
- Toàn bộ nhóm **C** (phân quyền) và **L** (an toàn) đều **Đạt**.
- Không còn lỗi **Nghiêm trọng** hay **Cao** nào.
- Các lỗi **Thấp** còn lại đã được ghi lại và Minh đồng ý để sửa sau.
- Các mục "Chưa làm được" ở mục 6 đã làm xong và thử lại Đạt, hoặc Minh quyết định để sang bản sau.

Sau đó mới sang bước 12 của `plan.md`: cho 2–3 nhân viên thật dùng thử 1 tuần.

## 8. Mẫu ghi lỗi

Mỗi lỗi ghi một mục như sau (có thể dán thẳng vào tin nhắn cho Claude):

```
Mã tình huống: E6
Tài khoản: hung@congty.vn  (KHÔNG ghi mật khẩu)
Trình duyệt / thiết bị: Chrome trên máy tính / iPhone Safari...
Đã làm gì: Thêm khách, nhập số 0905551234, bấm Lưu
Mong đợi: Báo "đang do Lan phụ trách", không lưu
Thực tế: Lưu được, khách mới hiện trong danh sách của Hùng
Mức độ: Nghiêm trọng / Cao / Thấp
Ảnh chụp màn hình: (đính kèm, che mật khẩu nếu có)
```
