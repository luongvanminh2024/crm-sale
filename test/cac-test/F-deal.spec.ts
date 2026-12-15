// NHÓM F: DEAL (test-plan.md mục 5.F; plan.md bước 7)
import { test, expect } from '@playwright/test';
import { luiNgayTaoDeal } from '../tro-giup/supabase';
import { bang, ghiHoatDong, moAppBang, sdtThu, taoDeal, taoKhach, tenThu, vao } from '../tro-giup/thao-tac';

const GIAI_DOAN = ['Mới liên hệ', 'Đã tư vấn / gửi báo giá', 'Đang thương lượng', 'Chốt thành công', 'Thất bại'];

test.describe('F. Deal', () => {
  test('F1, F2, F3 · Thêm deal, giá trị đúng định dạng VNĐ, đổi qua đủ 5 giai đoạn', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const khachId = await taoKhach(page, { ten: tenThu('F1'), sdt: sdtThu() });
    const tenDeal = 'Deal thử F1';

    await test.step('F1 · Thêm deal giá trị 85000000', async () => {
      await taoDeal(page, khachId, { ten: tenDeal, giaTri: '85000000' });
    });

    await test.step('F2 · Tiếng Việt hiện "85.000.000 ₫", tiếng Anh hiện "85,000,000 ₫"', async () => {
      const deal = page.getByRole('link', { name: new RegExp(tenDeal) });
      await expect(deal).toContainText('85.000.000 ₫');
      await page.getByRole('button', { name: 'EN', exact: true }).click();
      await expect(deal).toContainText('85,000,000 ₫');
      await page.getByRole('button', { name: 'VI', exact: true }).click();
    });

    for (const gd of GIAI_DOAN) {
      await test.step(`F3 · Đổi giai đoạn sang "${gd}"`, async () => {
        await page.getByRole('link', { name: new RegExp(tenDeal) }).click();
        await page.getByRole('radio', { name: gd, exact: true }).click();
        await page.getByRole('button', { name: 'Lưu', exact: true }).click();
        await expect(page).toHaveURL(new RegExp(`/khach-hang/${khachId}$`));
        await expect(page.getByRole('link', { name: new RegExp(tenDeal) })).toContainText(gd);
      });
    }
  });

  test('F4 · Bỏ trống tên deal: báo lỗi; ô giá trị chỉ nhận chữ số', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const khachId = await taoKhach(page, { ten: tenThu('F4'), sdt: sdtThu() });
    await vao(page, `/khach-hang/${khachId}/them-deal`);
    await page.getByRole('button', { name: 'Lưu', exact: true }).click();
    await expect(page.getByText('Hãy nhập tên deal.')).toBeVisible();
    await expect(page).toHaveURL(/them-deal$/);
    // Gõ chữ và dấu trừ vào ô giá trị: app tự bỏ đi, chỉ giữ chữ số (nên không thể nhập số âm).
    await page.getByLabel('Giá trị dự kiến (VNĐ)').fill('abc-1500000');
    await expect(page.getByLabel('Giá trị dự kiến (VNĐ)')).toHaveValue('1.500.000');
  });

  test('F5, F6 · Danh sách deal: lọc theo giai đoạn, deal nằm im có nhãn cảnh báo', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const khachId = await taoKhach(page, { ten: tenThu('F5'), sdt: sdtThu() });
    await taoDeal(page, khachId, { ten: 'Deal thử F5 đang thương lượng', giaiDoan: 'Đang thương lượng' });
    // Giả lập deal đã tạo từ 10 ngày trước, rồi ghi một hoạt động cách đây 5 ngày
    // → hoạt động gần nhất là 5 ngày trước → deal "nằm im" 5 ngày.
    await luiNgayTaoDeal(khachId, 10);
    await ghiHoatDong(page, khachId, { noiDung: 'Gọi lần cuối, 5 ngày trước', ngayLam: -5, henLai: null });

    await vao(page, '/deal');
    await test.step('F6 · Deal không có hoạt động hơn 3 ngày: có nhãn "Nằm im 5 ngày"', async () => {
      const dong = bang(page).locator('tr', { hasText: 'Deal thử F5 đang thương lượng' });
      await expect(dong).toContainText('Nằm im 5 ngày');
    });
    await test.step('F5 · Bấm lọc "Đang thương lượng": chỉ còn deal ở giai đoạn đó', async () => {
      await page.getByRole('button', { name: /^Đang thương lượng/ }).click();
      await expect(bang(page).getByText('Deal thử F5 đang thương lượng')).toBeVisible();
      await expect(bang(page).getByText('Gói cơ bản 12 tháng')).toHaveCount(0); // deal mẫu ở giai đoạn khác
      const giaiDoanTrongBang = await bang(page).locator('tbody .chip:not(.chip-stale)').allInnerTexts();
      expect(new Set(giaiDoanTrongBang)).toEqual(new Set(['Đang thương lượng']));
    });
  });

  test('F7 · Admin: danh sách deal có đủ deal mẫu của cả đội', async ({ browser }) => {
    const page = await moAppBang(browser, 'admin', '/deal');
    for (const ten of ['Gói cơ bản 12 tháng', 'Báo giá 50 bộ bàn ghế', 'Hợp đồng bảo trì năm', 'Thiết kế showroom']) {
      await expect(bang(page).getByText(ten, { exact: true })).toBeVisible();
    }
  });
});
