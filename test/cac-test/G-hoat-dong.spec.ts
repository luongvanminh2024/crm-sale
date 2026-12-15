// NHÓM G: GHI HOẠT ĐỘNG CHĂM SÓC (test-plan.md mục 5.G; plan.md bước 8)
import { test, expect } from '@playwright/test';
import { ghiHoatDong, moAppBang, ngayVN, sdtThu, taoDeal, taoKhach, tenThu, vao } from '../tro-giup/thao-tac';

test.describe('G. Ghi hoạt động', () => {
  test('G1 · Mở form: loại chọn bằng nút bấm, mặc định "Gọi điện", ngày là hôm nay', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const khachId = await taoKhach(page, { ten: tenThu('G1'), sdt: sdtThu() });
    await page.getByRole('link', { name: 'Ghi hoạt động' }).click();
    for (const loai of ['Gọi điện', 'Nhắn tin / Zalo', 'Gặp mặt', 'Email']) {
      await expect(page.getByRole('radio', { name: loai, exact: true })).toBeVisible();
    }
    await expect(page.getByRole('radio', { name: 'Gọi điện', exact: true })).toHaveAttribute('aria-checked', 'true');
    await expect(page.getByLabel('Ngày thực hiện')).toHaveValue(ngayVN(0).iso);
    await expect(page).toHaveURL(new RegExp(`/khach-hang/${khachId}/ghi-hoat-dong$`));
  });

  test('G2, G3, G5 · Ghi hoạt động có / không gắn deal; lịch sử mới nhất ở trên', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const khachId = await taoKhach(page, { ten: tenThu('G2'), sdt: sdtThu() });
    await taoDeal(page, khachId, { ten: 'Deal thử G2' });

    await test.step('G3 · Ghi hoạt động 2 ngày trước, không gắn deal', async () => {
      await ghiHoatDong(page, khachId, { noiDung: 'Nhắn Zalo giới thiệu', loai: 'Nhắn tin / Zalo', ngayLam: -2, deal: null, henLai: null });
    });

    await test.step('G2 · Ghi hoạt động hôm nay, gắn deal, hẹn gọi lại ngày mai', async () => {
      await vao(page, `/khach-hang/${khachId}/ghi-hoat-dong`);
      await page.getByLabel('Nội dung').fill('Gọi tư vấn, khách hẹn xem báo giá');
      await page.getByLabel('Thuộc deal').selectOption({ label: 'Deal thử G2' });
      await page.getByRole('radio', { name: 'Ngày mai' }).click();
      await expect(page.getByText(`Sẽ nhắc vào ngày ${ngayVN(1).hienThi}`)).toBeVisible();
      await page.getByRole('button', { name: 'Lưu', exact: true }).click();
      await expect(page).toHaveURL(new RegExp(`/khach-hang/${khachId}$`));
    });

    await test.step('G5 · Lịch sử: hoạt động mới nhất ở trên cùng, đúng người ghi, có ngày hẹn', async () => {
      const cacDong = page.locator('.tl-item');
      await expect(cacDong).toHaveCount(2);
      await expect(cacDong.nth(0)).toContainText('Gọi tư vấn, khách hẹn xem báo giá');
      await expect(cacDong.nth(0)).toContainText('Lan');
      await expect(cacDong.nth(0)).toContainText('Deal thử G2');
      await expect(cacDong.nth(0)).toContainText(`Hẹn liên hệ lại: ${ngayVN(1).hienThi}`);
      await expect(cacDong.nth(1)).toContainText('Nhắn Zalo giới thiệu');
      await expect(cacDong.nth(1)).not.toContainText('Deal thử G2');
    });
  });

  test('G4 · Bỏ trống nội dung: báo lỗi, không lưu', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const khachId = await taoKhach(page, { ten: tenThu('G4'), sdt: sdtThu() });
    await vao(page, `/khach-hang/${khachId}/ghi-hoat-dong`);
    await page.getByRole('button', { name: 'Lưu', exact: true }).click();
    await expect(page.getByText('Hãy ghi nội dung ngắn.')).toBeVisible();
    await expect(page).toHaveURL(/ghi-hoat-dong$/);
  });

  test('G6 · Trên điện thoại: từ trang khách tới lúc lưu xong hoạt động dưới 30 giây', async ({ browser }) => {
    // Lưu ý: máy bấm nhanh hơn người nhiều. Test này chỉ đo xem APP có chậm không.
    // Việc người thật bấm dưới 30 giây vẫn cần thử bằng tay (xem HUONG-DAN.md).
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const khachId = await taoKhach(page, { ten: tenThu('G6'), sdt: sdtThu() });
    await page.setViewportSize({ width: 390, height: 844 });
    await vao(page, `/khach-hang/${khachId}`);
    const batDau = Date.now();
    await page.getByRole('link', { name: 'Ghi hoạt động' }).click();
    await page.getByLabel('Nội dung').fill('Gọi nhanh trên điện thoại');
    await page.getByRole('button', { name: 'Lưu', exact: true }).click();
    await expect(page.locator('.tl-note', { hasText: 'Gọi nhanh trên điện thoại' })).toBeVisible();
    expect(Date.now() - batDau, 'Số mili-giây').toBeLessThan(30_000);
  });
});
