# Quy tắc dự án Web CRM

Dự án: web CRM cho đội sale 3–10 người. Công nghệ: Rust + Dioxus (giao diện), Supabase (dữ liệu, đăng nhập), Vercel (đưa lên mạng). Kế hoạch chi tiết: `doc/plan.md`. Thiết kế giao diện: thư mục `design/`.

Chủ dự án không rành kỹ thuật. Luôn trả lời bằng tiếng Việt, lời đơn giản.

## Quy tắc bắt buộc

1. **Ngôn ngữ giao diện**: giao diện mặc định tiếng Việt, có nút chuyển sang tiếng Anh. **Mọi chữ hiện trên giao diện phải nằm trong file ngôn ngữ** (một file tiếng Việt, một file tiếng Anh), không bao giờ viết thẳng chữ vào code. Khi thêm chữ mới, thêm vào cả hai file.
2. **Giải thích trước mỗi thay đổi lớn**: trước khi làm một thay đổi lớn (thêm màn hình, đổi cấu trúc dữ liệu, đổi phân quyền, thêm thư viện, đổi cách đưa lên mạng...), giải thích bằng lời đơn giản sẽ làm gì và vì sao, rồi mới làm.
3. **Không bao giờ đưa key hay mật khẩu vào code hoặc in ra màn hình**: không ghi key, mật khẩu, token vào file code, không commit chúng lên Git, không in chúng ra terminal hay log. Dùng biến môi trường hoặc file `.env` (đã nằm trong `.gitignore`). Chìa khóa quản trị Supabase (service role key) chỉ được nằm trên máy chủ (Supabase Edge Function), không bao giờ ở phía trình duyệt.
4. **Làm từng bước nhỏ theo `doc/plan.md`**: chỉ làm một bước trong mục "Thứ tự làm" mỗi lần. Làm xong một bước thì **dừng lại**, nói rõ đã làm gì và cách kiểm tra, rồi chờ chủ dự án kiểm tra và đồng ý trước khi sang bước tiếp theo.
5. **Không đẩy thẳng lên nhánh `main`**: mọi thay đổi làm trên một nhánh riêng, đẩy nhánh đó lên GitHub rồi mở Pull Request vào `main`. Chỉ merge khi dấu kiểm tra **kiem-thu** (bộ test tự động trong `test/`) xanh. Khi thêm hoặc đổi chức năng, thêm hoặc sửa test tương ứng trong `test/cac-test/` và `test/test-plan.md`. Xem `test/HUONG-DAN.md` mục 4.

## Thiết kế giao diện (thư mục `design/`)

Trước khi làm bất kỳ màn hình nào, đọc các file sau và làm theo:

- `design/design.md`: **nguồn chuẩn về giao diện**: màu, chữ, khoảng cách, bo góc, các thành phần (nút, nhãn, bảng, form...) và bố cục từng màn hình.
- `design/design-tokens.json`: cùng các giá trị đó dưới dạng dữ liệu, dùng để đưa vào code CSS.
- `design/design-a11y.md`: kiểm tra độ tương phản màu; không dùng cặp màu nào không đạt AA.
- `design/prototype-flow.html`: bản bấm thử (mở bằng trình duyệt) cho thấy **luồng đi giữa các màn hình** và cách từng chức năng hoạt động. Màu sắc trong bản này chỉ là tạm; khi khác với `design.md` thì theo `design.md`.
