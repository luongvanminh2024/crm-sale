// NHÓM J: IMPORT KHÁCH TỪ EXCEL (test-plan.md mục 5.J; plan.md bước 11)
//
// Hiện app CHƯA đọc file Excel thật: chọn file nào cũng hiện 6 dòng ví dụ có sẵn (test-plan.md mục 6).
// Vì vậy các test dưới đây dùng nút "Dùng file ví dụ". Các test cần file thật được đánh dấu
// "test.fixme" (chưa làm được); khi app làm xong phần đọc file, đổi "test.fixme" thành "test".
//
// File ví dụ có 6 dòng (dòng 1 là tiêu đề nên dữ liệu bắt đầu từ dòng 2):
//   Dòng 2: Vũ Thị Mai (Lan)                → hợp lệ
//   Dòng 3: Công ty TNHH Đại Lộc (Hùng)     → hợp lệ, số "+84 28 555 1402" được đổi thành 0285551402
//   Dòng 4: (không có tên)                  → lỗi: thiếu tên
//   Dòng 5: trùng số với Nguyễn Văn An      → lỗi: trùng số điện thoại
//   Dòng 6: email khoa@congty.vn            → lỗi: email nhân viên không tồn tại
//   Dòng 7: Trường Mầm Non Ánh Dương (Tuấn) → hợp lệ
import { test, expect } from '@playwright/test';
import { donDuLieuThu, timKhachTheoSdt } from '../tro-giup/supabase';
import { bang, moAppBang, vao } from '../tro-giup/thao-tac';

test.describe('J. Import khách từ Excel', () => {
  // Xóa 3 khách của file ví dụ (nếu lần trước còn sót) để test bắt đầu từ trạng thái sạch.
  test.beforeAll(async () => {
    await donDuLieuThu();
  });

  test.fixme('J1 · Bấm "Tải file mẫu": tải về file .xlsx đúng mẫu', async () => {});
  test.fixme('J2 · Chọn file Excel thật: bảng xem trước hiện đúng nội dung file', async () => {});
  test.fixme('J7 · File có 2 dòng trùng số với nhau: dòng sau báo "trùng trong file"', async () => {});
  test.fixme('J8 · File có nguồn khách lạ (ví dụ "TikTok"): nhập được, nguồn thành "Khác"', async () => {});
  test.fixme('J9 · File sai định dạng hoặc rỗng: báo lỗi dễ hiểu, không nhập gì', async () => {});

  test('J3–J6 · Xem trước, nhập dòng hợp lệ, bỏ qua dòng lỗi, nhập lại thì báo trùng', async ({ browser }) => {
    const admin = await moAppBang(browser, 'admin', '/import-excel');

    await test.step('J3 · Bấm "Dùng file ví dụ": 3 dòng hợp lệ, 3 dòng lỗi, báo đúng lý do', async () => {
      // exact: true = đúng nguyên câu, để không nhầm với nút "Nhập 3 dòng hợp lệ".
      await admin.getByRole('button', { name: 'Dùng file ví dụ' }).click();
      await expect(admin.getByText('3 dòng hợp lệ', { exact: true })).toBeVisible();
      await expect(admin.getByText('3 dòng lỗi (sẽ bỏ qua)', { exact: true })).toBeVisible();
      // Dòng trong bảng xem trước có số thứ tự `so` ở cột đầu tiên.
      const dong = (so: number) =>
        admin.locator('tbody tr', { has: admin.locator('td:first-child', { hasText: new RegExp(`^${so}$`) }) });
      await expect(dong(2)).toContainText('Hợp lệ');
      await expect(dong(3)).toContainText('Hợp lệ');
      await expect(dong(4)).toContainText('Thiếu tên khách hàng');
      await expect(dong(5)).toContainText('Trùng số điện thoại với khách đã có');
      await expect(dong(6)).toContainText('Email nhân viên không tồn tại');
      await expect(dong(7)).toContainText('Hợp lệ');
    });

    await test.step('J4 · Bấm "Nhập 3 dòng hợp lệ": báo đã nhập 3, bỏ qua dòng 4, 5, 6 kèm lý do', async () => {
      await admin.getByRole('button', { name: 'Nhập 3 dòng hợp lệ' }).click();
      await expect(admin.getByText('Đã nhập 3 khách hàng.').first()).toBeVisible();
      await expect(admin.getByText('Đã bỏ qua 3 dòng lỗi:')).toBeVisible();
      await expect(admin.getByText('Dòng 4: Thiếu tên khách hàng')).toBeVisible();
      await expect(admin.getByText('Dòng 5: Trùng số điện thoại với khách đã có')).toBeVisible();
      await expect(admin.getByText('Dòng 6: Email nhân viên không tồn tại')).toBeVisible();
    });

    await test.step('J5 · Khách mới về đúng người phụ trách, số điện thoại được chuẩn hóa', async () => {
      const lan = await moAppBang(browser, 'lan', '/khach-hang');
      await expect(bang(lan).getByText('Vũ Thị Mai')).toBeVisible();
      const hung = await moAppBang(browser, 'hung', '/khach-hang');
      await expect(bang(hung).getByText('Công ty TNHH Đại Lộc')).toBeVisible();
      await expect(bang(hung).getByText('0285551402')).toBeVisible();
      const tuan = await moAppBang(browser, 'tuan', '/khach-hang');
      await expect(bang(tuan).getByText('Trường Mầm Non Ánh Dương')).toBeVisible();
      // Các dòng lỗi không được nhập vào.
      expect(await timKhachTheoSdt('0965555405'), 'Dòng 6 (email nhân viên sai) không được nhập').toBeUndefined();
    });

    await test.step('J6 · Nhập lại đúng file đó: không nhập thêm gì, 3 dòng trước giờ báo trùng', async () => {
      await vao(admin, '/import-excel');
      await admin.getByRole('button', { name: 'Dùng file ví dụ' }).click();
      await expect(admin.getByText('0 dòng hợp lệ', { exact: true })).toBeVisible();
      await expect(admin.getByText('6 dòng lỗi (sẽ bỏ qua)', { exact: true })).toBeVisible();
      await expect(admin.getByRole('button', { name: 'Nhập 0 dòng hợp lệ' })).toBeDisabled();
    });
  });

  test('J · Nhân viên không vào được trang Import', async ({ browser }) => {
    const page = await moAppBang(browser, 'hung', '/import-excel');
    await expect(page.getByText('Bạn không có quyền xem trang này.')).toBeVisible();
  });
});
