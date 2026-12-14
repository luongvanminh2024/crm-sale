---
version: anydesign-1
name: CRM Sale
source: crm-plan/doc/plan.md (thiết kế mới, chưa có giao diện thật)
captured_at: 2026-12-14
description: |
  Công cụ làm việc hằng ngày cho đội sale 3–10 người: mở ra là thấy ngay hôm nay phải gọi ai,
  ai đã trễ hẹn và deal nào đang nằm im. Nền sáng, một màu chính xanh mòng két, thanh menu tối;
  màu đỏ và cam chỉ dùng để báo việc gấp, không dùng để trang trí.
colors:
  primary: "#0F766E"
  primary-hover: "#115E59"
  primary-soft: "#E6F4F2"
  primary-soft-text: "#0F5F58"
  sidebar: "#0F2925"
  sidebar-active: "#1E4A44"
  sidebar-text: "#C9DAD7"
  brand-mark: "#2DD4BF"
  background: "#F6F7F9"
  surface: "#FFFFFF"
  surface-subtle: "#F9FAFB"
  text-primary: "#17202A"
  text-muted: "#5A6472"
  border: "#E3E6EA"
  border-control: "#D0D5DD"
  danger: "#B42318"
  danger-soft: "#FDECEA"
  danger-tint: "#FFF6F5"
  stale: "#9A4A06"
  stale-soft: "#FEF3E2"
  stale-border: "#F5C98B"
  success: "#166534"
  success-soft: "#E7F6EC"
  stage-new-bg: "#F2F4F7"
  stage-new-text: "#475467"
  stage-quoted-bg: "#EAF1FF"
  stage-quoted-text: "#1D4ED8"
  stage-negotiating-bg: "#F3EEFF"
  stage-negotiating-text: "#5B21B6"
typography:
  page-title: { fontFamily: "Be Vietnam Pro, system-ui, sans-serif", fontSize: 24px, fontWeight: 700, lineHeight: 1.25 }
  card-title: { fontFamily: "Be Vietnam Pro, system-ui, sans-serif", fontSize: 16px, fontWeight: 700, lineHeight: 1.3 }
  body: { fontFamily: "Be Vietnam Pro, system-ui, sans-serif", fontSize: 14px, fontWeight: 400, lineHeight: 1.5 }
  body-mobile-input: { fontFamily: "Be Vietnam Pro, system-ui, sans-serif", fontSize: 16px, fontWeight: 400, lineHeight: 1.45 }
  secondary: { fontFamily: "Be Vietnam Pro, system-ui, sans-serif", fontSize: 13px, fontWeight: 400, lineHeight: 1.45 }
  label: { fontFamily: "Be Vietnam Pro, system-ui, sans-serif", fontSize: 12px, fontWeight: 600, lineHeight: 1.5 }
  metric: { fontFamily: "Be Vietnam Pro, system-ui, sans-serif", fontSize: 28px, fontWeight: 700, lineHeight: 1.2 }
spacing:
  base: 4px
  scale: [4, 8, 12, 16, 20, 24, 32, 48]
rounded:
  control: 8px
  card: 12px
  mobile-cta: 12px
  pill: 999px
components:
  button-primary: { backgroundColor: "{colors.primary}", textColor: "{colors.surface}", rounded: "{rounded.control}", padding: 0 16px, height: 40px }
  button-secondary: { backgroundColor: "{colors.surface}", textColor: "{colors.text-primary}", borderColor: "{colors.border-control}", rounded: "{rounded.control}", padding: 0 16px, height: 40px }
  input: { backgroundColor: "{colors.surface}", textColor: "{colors.text-primary}", borderColor: "{colors.border-control}", rounded: "{rounded.control}", padding: 0 14px, height: 48px }
  card: { backgroundColor: "{colors.surface}", borderColor: "{colors.border}", rounded: "{rounded.card}" }
  chip: { rounded: "{rounded.pill}", padding: 2px 8px, typography: "{typography.label}" }
  sidebar-nav: { backgroundColor: "{colors.sidebar}", textColor: "{colors.sidebar-text}", activeBackground: "{colors.sidebar-active}", height: 44px }
---

# Design Analysis: CRM Sale

> Analysis generated with the `anydesign` skill. Date: 2026-12-14. Emphasis: design system + reconstruction (thiết kế mới từ kế hoạch)

## Source

- **Loại nguồn:** không có giao diện sẵn. Thiết kế được dựng từ `crm-plan/doc/plan.md` (13 màn hình, 4 bảng dữ liệu, phân quyền nhân viên/admin) và `crm-plan/CLAUDE.md` (song ngữ VI/EN, điện thoại + máy tính).
- **Bản vẽ:** canvas "Giao diện Web CRM đội sale" với 10 khung: 5 màn hình máy tính, 4 màn hình điện thoại, 1 bảng hệ thống thiết kế.
- **Giới hạn:** dữ liệu mẫu là giả lập để minh họa; chưa có màn hình Nhân viên chi tiết, Chuyển khách và Danh sách khách hàng riêng (xem mục 7).

## TL;DR

Một CRM "bảng việc hôm nay" chứ không phải "kho dữ liệu": trang đầu tiên luôn trả lời câu hỏi "giờ tôi gọi ai?". Mọi thứ trung tính, trừ ba màu tín hiệu có nghĩa cố định: xanh mòng két = hành động, đỏ = trễ hẹn/lỗi, cam = deal nằm im. Khi viết code bằng Dioxus, giữ đúng kỷ luật màu này là đủ để app trông nhất quán.

## 1. Visual identity

### 1.1 Surface description

- **Personality:** gọn, thực dụng, bình tĩnh, rõ ràng. ✅
- **Mood:** bàn làm việc buổi sáng đã sắp xếp sẵn; không có gì nhấp nháy trừ việc gấp. ✅
- **Stylistic references:** công cụ nội bộ kiểu Linear/Attio nhưng ít chữ tiếng Anh, chữ to hơn một chút cho người dùng điện thoại. ⚠️
- **Information density:** trung bình. Bảng 14px, hàng cao ~64px trên máy tính; trên điện thoại mỗi khách là một thẻ có nút gọi 44px. ✅
- **Implicit positioning:** phần mềm nội bộ cho người không rành kỹ thuật; ưu tiên "bấm ít, hiểu ngay". ✅

### 1.2 Brand voice / Atmosphere

Người dùng là nhân viên sale đang đứng ngoài đường với điện thoại, không phải người phân tích số liệu. Vì vậy giao diện không khoe biểu đồ: nó xếp việc theo độ gấp, đặt nút "Gọi" và "Ghi hoạt động" ngay cạnh tên khách, và để màu chỉ lên tiếng khi có chuyện cần làm. Admin có thêm số liệu, nhưng vẫn cùng giọng: con số đi kèm tên người, không đứng một mình.

### 1.3 The "ONE brand thing"

- **Thứ đó:** nhãn cam "Nằm im N ngày" (`{colors.stale}` #9A4A06 trên `{colors.stale-soft}` #FEF3E2, viền #F5C98B).
- **Vì sao:** đây là lời hứa chính của kế hoạch ("biết ngay deal nào đang nằm im"), không CRM chung chung nào nhấn vào nó như vậy.
- **Kiềm chế xung quanh:** màu cam không dùng ở bất kỳ chỗ nào khác, kể cả biểu đồ hay nút.
- **Xuất hiện ở:** thẻ số liệu, danh sách deal, chi tiết khách, tổng quan admin. Không xuất hiện ở deal đã chốt hoặc thất bại.

## 2. Design System (tokens)

### 2.1 Colors

| Token | Hex | Role | Where it appears | Confidence |
|---|---|---|---|---|
| `primary` | #0F766E | Hành động chính | Nút "Ghi hoạt động", link, thanh tiến độ giai đoạn | ✅ |
| `sidebar` | #0F2925 | Khung điều hướng | Menu trái máy tính, thanh trên điện thoại | ✅ |
| `background` | #F6F7F9 | Nền trang | Sau các thẻ | ✅ |
| `surface` | #FFFFFF | Thẻ, bảng, form | Mọi khối nội dung | ✅ |
| `text-primary` | #17202A | Chữ chính | Tên khách, số tiền | ✅ |
| `text-muted` | #5A6472 | Chữ phụ | SĐT, ngày, tiêu đề cột | ✅ |
| `border` | #E3E6EA | Đường kẻ | Viền thẻ, kẻ bảng | ✅ |
| `danger` | #B42318 | Trễ hẹn, lỗi, xóa | Nhãn "Trễ 2 ngày", lỗi trùng SĐT | ✅ |
| `stale` | #9A4A06 | Deal nằm im | Nhãn "Nằm im N ngày" | ✅ |
| `success` | #166534 | Chốt, hợp lệ | Nhãn "Chốt thành công", "Hợp lệ", "Đang làm" | ✅ |
| `stage-quoted-text` | #1D4ED8 | Giai đoạn báo giá | Nhãn giai đoạn | ✅ |
| `stage-negotiating-text` | #5B21B6 | Giai đoạn thương lượng | Nhãn giai đoạn | ✅ |

Chưa có chế độ tối (dark mode); không nằm trong kế hoạch.

### 2.2 Typography

Phông **Be Vietnam Pro** ✅ (Google Fonts, vẽ riêng cho dấu tiếng Việt nên dấu không bị dính hay lệch). Dự phòng `system-ui, sans-serif`. Số tiền và ngày dùng `font-variant-numeric: tabular-nums` để cột thẳng hàng.

| Token | Size | Weight | Line-height | Use |
|---|---|---|---|---|
| `page-title` | 24px | 700 | 1.25 | Tiêu đề trang |
| `card-title` | 16px | 700 | 1.3 | Tiêu đề thẻ |
| `body` | 14px | 400 | 1.5 | Nội dung, ô bảng |
| `body-mobile-input` | 16px | 400 | 1.45 | Ô nhập trên điện thoại (16px để iPhone không tự phóng to) |
| `secondary` | 13px | 400 | 1.45 | SĐT, ngày, ghi chú |
| `label` | 12px | 600 | 1.5 | Nhãn trạng thái |
| `metric` | 28px | 700 | 1.2 | Số trên thẻ số liệu |

Trần độ đậm là 700; không dùng chữ in hoa trừ nhãn nhóm "QUẢN TRỊ" trong menu.

### 2.3 Spacing

Bước 4px; dùng 4, 8, 12, 16, 20, 24, 32, 48. Trang máy tính: lề 24/32px, khoảng giữa các khối 24px; trong thẻ: 16–20px. ✅

### 2.4 Radii

Ba tầng, không trộn: nhãn `{rounded.pill}` (999px), nút và ô nhập `{rounded.control}` (8px), thẻ `{rounded.card}` (12px). Nút chính dưới đáy màn hình điện thoại dùng `{rounded.mobile-cta}` (12px). ✅

### 2.5 Elevation system

| Level | Name | Treatment | Use |
|---|---|---|---|
| 0 | Nền | `{colors.background}` #F6F7F9 | Trang |
| 1 | Thẻ | `{colors.surface}` + viền 1px `{colors.border}` | Mọi khối nội dung |
| 2 | Tô cảnh báo | Nền nhạt (#FFF6F5 hoặc #FFF9EF) + viền màu | Thẻ trễ hẹn, deal nằm im |

Phẳng hoàn toàn, không đổ bóng: độ nổi được thể hiện bằng viền và màu nền, giúp app nhẹ trên điện thoại cũ.

### 2.6 Borders

1px `{colors.border}` cho thẻ và kẻ bảng; 1px `{colors.border-control}` (#D0D5DD) cho nút phụ và ô nhập. Ô nhập lỗi: viền 2px `{colors.danger}`. Focus: viền ngoài 3px #99D5CE.

### 2.7 Accessibility quick-check

Kết quả `check_contrast.py` (đầy đủ trong `design-a11y.md`): cả 12 cặp chữ/nền đều đạt AA. Thấp nhất là nút chính 5.47:1 và chữ phụ trên nền trang 5.6:1. Màu chữ "Chốt thành công" đã được đổi từ #15803D (4.49:1, trượt) sang #166534 (6.38:1). Vùng bấm trên điện thoại tối thiểu 44px.

## 3. Components Inventory

### 3.1 Generic components

#### button-primary
- Variants: chính (nền `{colors.primary}`), nút lớn đáy màn hình điện thoại (cao 52px, bo 12px).
- Sizes: 40px máy tính, 36px trong hàng bảng, 52px điện thoại.
- States: thường, rê chuột `{colors.primary-hover}`, đang lưu (mờ 45%), tắt khi form có lỗi.
- Padding/Radius: 0 16px / 8px.
- Confidence: ✅

#### button-secondary
- Variants: thường, nguy hiểm (chữ `{colors.danger}`, viền #F4B8B0) cho "Xóa khách".
- Sizes: 40px, 36px trong danh sách.
- States: thường, rê chuột (nền #F9FAFB).
- Padding/Radius: 0 16px / 8px.
- Confidence: ✅

#### input
- Variants: ô chữ, ô ngày, ô nhiều dòng, nhóm nút chọn (loại hoạt động, nguồn khách).
- Sizes: cao 48px, chữ 16px trên điện thoại.
- States: thường, focus (viền ngoài #99D5CE), lỗi (viền 2px đỏ + dòng báo lỗi bên dưới).
- Padding/Radius: 0 14px / 8px; nhãn 13px/600 nằm trên ô.
- Confidence: ✅

#### card
- Variants: thẻ nội dung, thẻ số liệu, thẻ cảnh báo (nền nhạt + viền màu).
- Sizes: theo nội dung.
- States: thẻ bấm được đổi con trỏ, không đổi màu.
- Padding/Radius: 16–20px / 12px.
- Confidence: ✅

#### chip
- Variants: 5 giai đoạn deal, nằm im (có viền), trễ hẹn, hôm nay, trạng thái tài khoản.
- Sizes: chữ 12px/600, cao 22px.
- States: tĩnh; ở bộ lọc dùng nút pill cao 36px thay vì chip.
- Padding/Radius: 2px 8px / 999px.
- Confidence: ✅

#### sidebar-nav
- Variants: mục nhân viên; mục quản trị có tiêu đề nhóm "QUẢN TRỊ" (chỉ admin thấy).
- Sizes: mỗi mục cao 44px, rộng 240px.
- States: thường, đang chọn (nền `{colors.sidebar-active}`, chữ trắng).
- Padding/Radius: 0 12px / 8px. Trên điện thoại thu thành nút ☰ ở thanh trên.
- Confidence: ✅

### 3.2 Signature components

- **Hàng "việc cần làm":** vạch màu 4px bên trái (đỏ = trễ, xanh = hôm nay) + tên + nhãn + SĐT/ghi chú + hai nút "Gọi" và "Ghi lại". Trễ hẹn luôn xếp lên đầu. Có ở trang chủ máy tính và điện thoại.
- **Thanh giai đoạn 4 đoạn:** 4 vạch ngang 6px, tô `{colors.primary}` đến giai đoạn hiện tại, kèm tên giai đoạn bằng chữ. Có ở chi tiết khách.
- **Form "Ghi hoạt động" một tay:** chọn loại bằng 4 nút to, ngày mặc định hôm nay, hẹn lại bằng 4 nút nhanh (Ngày mai, 3 ngày nữa, 1 tuần nữa, Không hẹn) và hiện ngày cụ thể ngay dưới. Mục tiêu dưới 30 giây.

## 4. Layout & Composition

### 4.1 Grid & containers

Máy tính: menu trái 240px + vùng nội dung tối đa 1120px (admin 1180px), căn giữa. Hai cột tỉ lệ 3:2 (việc/deal) hoặc 1:2 (thông tin khách/deal + lịch sử). Thứ bậc bằng độ đậm và màu, không bằng cỡ chữ lớn.

### 4.2 Composition patterns

- Hàng tiêu đề: tiêu đề trái, nút VI/EN và nút chính bên phải.
- Hàng thẻ số liệu 3–5 ô ngay dưới tiêu đề.
- Hai cột thẻ bên dưới; bảng nằm trong thẻ có cuộn ngang.
- Import Excel: thanh 4 bước → tệp đã chọn + tổng hợp hợp lệ/lỗi → bảng xem trước → nút "Nhập" ở cuối.

### 4.3 Responsive behavior

| Màn hình | Cách xử lý |
|---|---|
| ≥ 1024px | Menu trái cố định, hai cột |
| 600–1023px | Menu trái vẫn hiện, các cột xếp chồng |
| < 600px (điện thoại dọc) | Menu thành nút ☰; thẻ số liệu 3 ô ngang; danh sách thành thẻ; nút chính dính đáy màn hình |
| Điện thoại ngang | Như máy tính bảng nhỏ: cột xếp chồng, bảng cuộn ngang |

Vùng bấm ≥ 44px. Bảng deal có `min-width` 860px và cuộn ngang trong khung.

### 4.4 Image behavior

Không có ảnh. Biểu tượng là nét vẽ SVG 2px, 16–22px, dùng màu chữ hiện tại. Ảnh đại diện là chữ viết tắt trong hình tròn.

## 5. Reconstruction Notes

- **Stack:** Dioxus (Rust) theo kế hoạch. Đặt token vào một file CSS biến (`:root { --primary: #0F766E; ... }`) sinh từ `design-tokens.json`, mọi component chỉ dùng biến.
- **Quick wins:** (1) tạo sẵn component `Chip`, `Card`, `Button` trước bước 1; (2) hàm định dạng tiền `85.000.000 ₫` dùng chung; (3) mọi chữ trên giao diện lấy từ file ngôn ngữ, kể cả nhãn giai đoạn.
- **Chỗ khó:** tiếng Anh dài hơn tiếng Việt ~20% ở nút và nhãn, cần để chữ xuống dòng được; tính "nằm im" theo giờ Việt Nam; menu ☰ cần khóa cuộn trang khi mở.
- **Trạng thái cần thiết kế thêm:** đang tải (khung xám), danh sách trống ("Hôm nay không có hẹn nào"), lỗi mạng, xác nhận xóa.

| Layer | Confidence | Why |
|---|---|---|
| Màu, chữ, khoảng cách | ✅ | Đã chốt trong bản vẽ và kiểm tra tương phản |
| Component | ✅ | Đã vẽ đủ trạng thái chính |
| Màn hình chưa vẽ | ⚠️ | Dựa trên mẫu của các màn hình đã vẽ |

## 6. Do's and Don'ts

### Do
- Dùng `{colors.primary}` (#0F766E) cho đúng một nút chính trên mỗi màn hình.
- Đặt nhãn `{colors.stale}` (#9A4A06) cạnh mọi deal nằm im, ở mọi nơi deal xuất hiện.
- Xếp trễ hẹn lên đầu và tô nền `{colors.danger-tint}` (#FFF6F5).
- Ghi số tiền dạng `85.000.000 ₫` với `tabular-nums`, căn phải trong bảng.
- Giữ ô nhập điện thoại cao 48px, chữ 16px.

### Don't
- Không dùng đỏ hay cam để trang trí, làm biểu đồ hay làm nút chính.
- Không thêm bóng đổ; độ nổi chỉ bằng viền 1px `{colors.border}`.
- Không trộn bo góc: thẻ 12px, nút 8px, nhãn 999px.
- Không chỉ dùng màu để báo trạng thái; luôn có chữ ("Trễ 2 ngày", "Nằm im 6 ngày").
- Không viết chữ thẳng vào component; mọi chữ nằm trong file ngôn ngữ VI và EN.

## 7. Open Questions

- Đã chốt (14/12/2026): Import Excel nhập các dòng hợp lệ và bỏ qua dòng lỗi. Tên app giữ tạm "CRM Sale" (logo chữ "CS"); logo thật còn để ngỏ.
- Màn hình Danh sách khách hàng, Nhân viên (chi tiết từng người) và Chuyển khách chưa vẽ riêng; sẽ theo mẫu bảng của Danh sách deal.
- Có cần chế độ tối không? Kế hoạch chưa nhắc tới.

## 8. Companion files

- `design-tokens.json`: sinh từ frontmatter bằng `build_tokens_json.py`.
- `design-a11y.md`: bảng tương phản WCAG của 12 cặp màu.
- Bản vẽ: canvas "Giao diện Web CRM đội sale" (https://claude.ai/artifact/6BXrVZFvssXZZS7GsmsKaM).
