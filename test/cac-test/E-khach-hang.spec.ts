// NHÓM E: KHÁCH HÀNG (test-plan.md mục 5.E; plan.md bước 6)
// Các khách thử tạo ra ở đây đều có tên bắt đầu bằng "TEST-" và được tự xóa sau khi chạy xong.
import { test, expect } from '@playwright/test';
import { goiBang, timKhachTheoSdt } from '../tro-giup/supabase';
import { bang, ghiHoatDong, moAppBang, sdtThu, taoDeal, taoKhach, tenThu, vao } from '../tro-giup/thao-tac';

const SDT_NGUYEN_VAN_AN = '0905551234'; // khách mẫu của Lan

test.describe('E. Khách hàng', () => {
  test('E1 · Tìm theo một phần tên, chữ thường: "bích" ra Trần Thị Bích', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    await page.getByPlaceholder('Tìm theo tên hoặc số điện thoại').fill('bích');
    await expect(bang(page).getByText('Trần Thị Bích')).toBeVisible();
    await expect(bang(page).getByText('Nguyễn Văn An')).toHaveCount(0);
  });

  test('E2 · Tìm theo một phần số điện thoại: "5551777" ra Cửa hàng Hoa Mai', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    await page.getByPlaceholder('Tìm theo tên hoặc số điện thoại').fill('5551777');
    await expect(bang(page).getByText('Cửa hàng Hoa Mai')).toBeVisible();
    await expect(bang(page).locator('tbody tr')).toHaveCount(1);
  });

  test('E3 · Lọc nguồn "Facebook": chỉ còn khách đến từ Facebook', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    await page.getByLabel('Nguồn khách').selectOption({ label: 'Facebook' });
    await expect(bang(page).getByText('Nguyễn Văn An')).toBeVisible();
    await expect(bang(page).getByText('Nhà hàng Bếp Quê')).toBeVisible();
    await expect(bang(page).getByText('Trần Thị Bích')).toHaveCount(0);
  });

  test('E4, E5 · Lan thêm khách mới: khách thuộc về Lan, Hùng không thấy', async ({ browser }) => {
    const lan = await moAppBang(browser, 'lan', '/khach-hang');
    const ten = tenThu('E4');
    const sdt = sdtThu();
    await test.step('E4 · Lan thêm khách, đủ thông tin', async () => {
      await taoKhach(lan, { ten, sdt, nguon: 'Website', ghiChu: 'Khách thử của test E4' });
      await expect(lan.getByText('Phụ trách: Lan')).toBeVisible();
      await expect(lan.getByText('Đã lưu.')).toBeVisible();
    });
    await test.step('E5 · Hùng tìm theo tên và số: không thấy', async () => {
      const hung = await moAppBang(browser, 'hung', '/khach-hang');
      const oTim = hung.getByPlaceholder('Tìm theo tên hoặc số điện thoại');
      await oTim.fill(ten);
      await expect(hung.getByText('Không tìm thấy khách nào.')).toBeVisible();
      await oTim.fill(sdt);
      await expect(hung.getByText('Không tìm thấy khách nào.')).toBeVisible();
    });
  });

  test('E6 · Hùng nhập số đã có của khách Lan: không cho lưu, chỉ báo tên người phụ trách', async ({ browser }) => {
    // Kết quả đúng: báo "khách này đang do Lan phụ trách", nút Lưu bị khóa,
    // và Hùng KHÔNG thấy tên hay thông tin nào khác của khách đó.
    const page = await moAppBang(browser, 'hung', '/them-khach');
    await page.getByLabel('Tên khách hàng').fill(tenThu('E6'));
    await page.getByLabel('Số điện thoại').fill(SDT_NGUYEN_VAN_AN);
    await page.getByRole('button', { name: 'Lưu', exact: true }).click();
    await expect(page.getByRole('alert')).toHaveText(
      'Số này đã có trong hệ thống: khách này đang do Lan phụ trách. Hãy liên hệ admin.',
    );
    await expect(page.getByRole('button', { name: 'Lưu', exact: true })).toBeDisabled();
    await expect(page.getByText('Nguyễn Văn An')).toHaveCount(0);
    await expect(page).toHaveURL(/\/them-khach$/);
  });

  test('E7 · Gõ cùng số đó theo kiểu khác (có cách, dấu chấm, +84): vẫn bị chặn', async ({ browser }) => {
    const page = await moAppBang(browser, 'hung', '/them-khach');
    for (const kieuGo of ['0905 551 234', '090.555.1234', '+84905551234', '+84 905 551 234']) {
      await test.step(`Gõ "${kieuGo}"`, async () => {
        await vao(page, '/them-khach');
        await page.getByLabel('Tên khách hàng').fill(tenThu('E7'));
        await page.getByLabel('Số điện thoại').fill(kieuGo);
        await page.getByRole('button', { name: 'Lưu', exact: true }).click();
        await expect(page.getByRole('alert')).toContainText('đang do Lan phụ trách');
        await expect(page).toHaveURL(/\/them-khach$/);
      });
    }
  });

  test('E8 · Lan nhập trùng số với khách của chính mình: báo trùng ngay khi gõ', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/them-khach');
    await page.getByLabel('Số điện thoại').fill(SDT_NGUYEN_VAN_AN);
    await expect(page.getByRole('alert')).toContainText('Nguyễn Văn An');
    await expect(page.getByRole('button', { name: 'Lưu', exact: true })).toBeDisabled();
  });

  test('E9, E10, E13 · Sửa khách của mình', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const id = await taoKhach(page, { ten: tenThu('E9'), sdt: sdtThu() });
    await test.step('E9 · Giữ nguyên số điện thoại, đổi địa chỉ: lưu được', async () => {
      await vao(page, `/khach-hang/${id}/sua`);
      await page.getByLabel('Địa chỉ').fill('99 Đường Thử, Q1');
      await page.getByRole('button', { name: 'Lưu', exact: true }).click();
      await expect(page).toHaveURL(new RegExp(`/khach-hang/${id}$`));
      await expect(page.getByText('99 Đường Thử, Q1')).toBeVisible();
    });
    await test.step('E10 · Đổi số thành số của khách khác (Hoa Mai): bị chặn', async () => {
      await vao(page, `/khach-hang/${id}/sua`);
      await page.getByLabel('Số điện thoại').fill('0935551777');
      await expect(page.getByRole('alert')).toContainText('Cửa hàng Hoa Mai');
      await expect(page.getByRole('button', { name: 'Lưu', exact: true })).toBeDisabled();
    });
    await test.step('E13 · Sửa ghi chú: ghi chú mới hiện ra', async () => {
      await vao(page, `/khach-hang/${id}/sua`);
      await page.getByLabel('Ghi chú').fill('Ghi chú mới của test E13');
      await page.getByRole('button', { name: 'Lưu', exact: true }).click();
      await expect(page.getByText('Ghi chú mới của test E13')).toBeVisible();
    });
  });

  test('E11 · Bỏ trống tên hoặc số điện thoại: báo lỗi đúng ô, không lưu', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/them-khach');
    await page.getByRole('button', { name: 'Lưu', exact: true }).click();
    await expect(page.getByText('Hãy nhập tên khách hàng.')).toBeVisible();
    await expect(page.getByText('Hãy nhập số điện thoại.')).toBeVisible();
    await expect(page).toHaveURL(/\/them-khach$/);
  });

  test('E12 · Số điện thoại quá ngắn hoặc toàn chữ: báo lỗi, không lưu', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/them-khach');
    await page.getByLabel('Tên khách hàng').fill(tenThu('E12'));
    await page.getByLabel('Số điện thoại').fill('12345');
    await page.getByRole('button', { name: 'Lưu', exact: true }).click();
    await expect(page.getByText('Số điện thoại phải có từ 8 đến 12 chữ số.')).toBeVisible();
    await page.getByLabel('Số điện thoại').fill('abcdefgh');
    await expect(page.getByText(/Hãy nhập số điện thoại|phải có từ 8 đến 12 chữ số/)).toBeVisible();
    await expect(page).toHaveURL(/\/them-khach$/);
  });

  test('E14, E15 · Admin thêm khách cho Hùng, rồi sửa được', async ({ browser }) => {
    const admin = await moAppBang(browser, 'admin', '/khach-hang');
    const ten = tenThu('E14');
    const sdt = sdtThu();
    const id = await taoKhach(admin, { ten, sdt, phuTrach: 'Hùng' });
    await expect(admin.getByText('Phụ trách: Hùng')).toBeVisible();

    await test.step('Hùng thấy khách này, Lan không thấy', async () => {
      const hung = await moAppBang(browser, 'hung', '/khach-hang');
      await expect(bang(hung).getByText(ten)).toBeVisible();
      const lan = await moAppBang(browser, 'lan', '/khach-hang');
      await expect(lan.getByText(ten)).toHaveCount(0);
    });

    await test.step('E15 · Admin sửa khách của nhân viên: lưu được', async () => {
      await vao(admin, `/khach-hang/${id}/sua`);
      await admin.getByLabel('Ghi chú').fill('Admin sửa');
      await admin.getByRole('button', { name: 'Lưu', exact: true }).click();
      await expect(admin.getByText('Admin sửa')).toBeVisible();
    });
  });

  test('E16, E17 · Admin xóa khách: bấm Hủy thì còn, bấm Xóa thì mất cả deal và hoạt động', async ({ browser }) => {
    // Chỉ xóa khách thử do chính test này tạo, không đụng tới khách mẫu.
    const admin = await moAppBang(browser, 'admin', '/khach-hang');
    const sdt = sdtThu();
    const id = await taoKhach(admin, { ten: tenThu('E16'), sdt, phuTrach: 'Lan' });
    await taoDeal(admin, id, { ten: 'Deal của khách sắp xóa', giaTri: '1000000' });
    await ghiHoatDong(admin, id, { noiDung: 'Hoạt động của khách sắp xóa' });

    await test.step('E16 · Bấm "Xóa khách" rồi bấm "Hủy": khách vẫn còn', async () => {
      await admin.getByRole('button', { name: 'Xóa khách' }).click();
      await expect(admin.getByRole('alertdialog')).toContainText('Không thể hoàn tác');
      await admin.getByRole('alertdialog').getByRole('button', { name: 'Hủy' }).click();
      await expect(admin.getByRole('alertdialog')).toHaveCount(0);
      expect(await timKhachTheoSdt(sdt)).toBeTruthy();
    });

    await test.step('E17 · Bấm "Xóa khách" rồi xác nhận: khách biến mất', async () => {
      await admin.getByRole('button', { name: 'Xóa khách' }).click();
      await admin.getByRole('alertdialog').getByRole('button', { name: 'Xóa khách' }).click();
      await expect(admin).toHaveURL(/\/khach-hang$/);
      await expect(admin.getByText('Đã xóa.')).toBeVisible();
      expect(await timKhachTheoSdt(sdt)).toBeUndefined();
      expect((await goiBang('admin', 'GET', `deals?customer_id=eq.${id}`)).data, 'Deal phải bị xóa theo').toEqual([]);
      expect((await goiBang('admin', 'GET', `activities?customer_id=eq.${id}`)).data, 'Hoạt động phải bị xóa theo').toEqual([]);
      await vao(admin, `/khach-hang/${id}`);
      await expect(admin.getByText('Bạn không có quyền xem trang này.')).toBeVisible();
    });
  });
});
