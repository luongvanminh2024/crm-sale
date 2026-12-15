// NHÓM K: ĐIỆN THOẠI VÀ MÀN HÌNH NHỎ (test-plan.md mục 5.K)
// Test giả lập màn hình điện thoại (390 x 844 điểm, cỡ iPhone 13) ngay trong Chrome.
// Thử trên điện thoại thật (Safari iPhone, Chrome Android) vẫn nên làm bằng tay, xem HUONG-DAN.md.
import { test, expect, Page } from '@playwright/test';
import { moAppBang, sdtThu, taoKhach, tenThu, vao } from '../tro-giup/thao-tac';

const DOC = { width: 390, height: 844 };
const NGANG = { width: 844, height: 390 };

/** Trang có bị tràn sang ngang (phải kéo ngang cả trang) không. */
async function biTranNgang(page: Page): Promise<boolean> {
  return page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth + 1);
}

test.describe('K. Điện thoại', () => {
  test('K1 · Màn hình dọc: menu thu thành nút ☰, bấm mở ra, chọn mục thì tự đóng', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/trang-chu');
    await page.setViewportSize(DOC);
    const nutMenu = page.getByRole('button', { name: 'Mở menu' });
    await expect(nutMenu).toBeVisible();
    await expect(nutMenu).toHaveAttribute('aria-expanded', 'false');
    await nutMenu.click();
    await expect(nutMenu).toHaveAttribute('aria-expanded', 'true');
    await page.locator('nav').getByRole('link', { name: 'Khách hàng' }).click();
    await expect(page).toHaveURL(/\/khach-hang$/);
    await expect(nutMenu).toHaveAttribute('aria-expanded', 'false');
  });

  test('K2 · Xoay ngang và dọc: không phải kéo ngang cả trang', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/trang-chu');
    for (const [tenHuong, coMan] of [['dọc', DOC], ['ngang', NGANG]] as const) {
      for (const duong of ['/trang-chu', '/khach-hang', '/deal']) {
        await test.step(`Màn hình ${tenHuong}, trang ${duong}`, async () => {
          await page.setViewportSize(coMan);
          await vao(page, duong);
          expect(await biTranNgang(page)).toBe(false);
        });
      }
    }
  });

  test('K3 · Admin xem danh sách khách và Tổng quan trên điện thoại: đọc được, không tràn', async ({ browser }) => {
    const page = await moAppBang(browser, 'admin', '/khach-hang');
    await page.setViewportSize(DOC);
    await vao(page, '/khach-hang');
    // Trên điện thoại, danh sách khách hiện dạng thẻ thay vì bảng.
    await expect(page.locator('.m-card', { hasText: 'Nguyễn Văn An' })).toBeVisible();
    expect(await biTranNgang(page)).toBe(false);
    await vao(page, '/tong-quan');
    expect(await biTranNgang(page)).toBe(false);
  });

  test('K4 · Ghi hoạt động trên điện thoại: nút đủ to để bấm bằng ngón tay (cao ít nhất 44 điểm, theo design.md)', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const khachId = await taoKhach(page, { ten: tenThu('K4'), sdt: sdtThu() });
    await page.setViewportSize(DOC);
    await vao(page, `/khach-hang/${khachId}/ghi-hoat-dong`);
    for (const nut of [
      page.getByRole('radio', { name: 'Gọi điện', exact: true }),
      page.getByRole('radio', { name: 'Ngày mai' }),
      page.getByRole('button', { name: 'Lưu', exact: true }),
    ]) {
      const khung = await nut.boundingBox();
      expect(khung!.height, 'Chiều cao nút (điểm ảnh)').toBeGreaterThanOrEqual(44);
    }
    await expect(page.getByRole('button', { name: 'Lưu', exact: true })).toBeInViewport();
  });
});
