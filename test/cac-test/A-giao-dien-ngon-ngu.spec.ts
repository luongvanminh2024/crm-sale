// NHÓM A: KHUNG APP VÀ ĐỔI NGÔN NGỮ (test-plan.md mục 5.A; plan.md bước 1 và 12)
import { test, expect } from '@playwright/test';
import * as fs from 'fs';
import * as path from 'path';
import { moAppBang, moAppChuaDangNhap, vao } from '../tro-giup/thao-tac';

test.describe('A. Khung app, đổi ngôn ngữ', () => {
  test('A1 · Mở app lần đầu: trang đăng nhập hiện bằng tiếng Việt', async ({ browser }) => {
    // Cách làm: mở app khi chưa đăng nhập.
    // Kết quả đúng: thấy tiêu đề "Đăng nhập", ô Email, ô Mật khẩu, nút "Quên mật khẩu?".
    const page = await moAppChuaDangNhap(browser);
    await expect(page.getByRole('heading', { name: 'Đăng nhập' })).toBeVisible();
    await expect(page.getByLabel('Email')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Quên mật khẩu?' })).toBeVisible();
  });

  test('A2 · Bấm EN ở trang đăng nhập: chữ đổi sang tiếng Anh', async ({ browser }) => {
    // Cách làm: ở trang đăng nhập, bấm nút EN.
    // Kết quả đúng: tiêu đề đổi thành "Sign in", ô "Mật khẩu" thành "Password".
    const page = await moAppChuaDangNhap(browser);
    await page.getByRole('button', { name: 'EN', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Sign in' })).toBeVisible();
    await expect(page.getByLabel('Password')).toBeVisible();
  });

  test('A3 · Chọn EN rồi tải lại trang: app vẫn nhớ tiếng Anh', async ({ browser }) => {
    // Cách làm: Lan đăng nhập, bấm EN, rồi bấm F5 (tải lại trang).
    // Kết quả đúng: sau khi tải lại, menu vẫn là tiếng Anh ("Customers").
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    await page.getByRole('button', { name: 'EN', exact: true }).click();
    await expect(page.getByRole('link', { name: 'Customers' })).toBeVisible();
    await page.reload();
    await expect(page.getByRole('link', { name: 'Customers' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Khách hàng' })).toHaveCount(0);
  });

  test('A4a · File tiếng Anh có đủ mọi câu chữ của file tiếng Việt', async () => {
    // Cách làm: so 2 file locales/vi.json và locales/en.json.
    // Kết quả đúng: câu nào có trong file tiếng Việt thì cũng có trong file tiếng Anh, và không để trống.
    const goc = path.resolve(__dirname, '..', '..', 'locales');
    const vi = JSON.parse(fs.readFileSync(path.join(goc, 'vi.json'), 'utf8'));
    const en = JSON.parse(fs.readFileSync(path.join(goc, 'en.json'), 'utf8'));
    const thieu = Object.keys(vi).filter((k) => !en[k] || String(en[k]).trim() === '');
    expect(thieu, 'Các câu còn thiếu bản tiếng Anh').toEqual([]);
  });

  test('A4b · Chọn EN: các màn hình admin không còn chữ tiếng Việt của app', async ({ browser }) => {
    // Cách làm: admin chọn EN, đi qua từng màn hình.
    // Kết quả đúng: tiêu đề, menu, nút, nhãn ô nhập, tiêu đề cột đều là tiếng Anh.
    // (Tên khách, tên nhân viên, ghi chú là DỮ LIỆU nên vẫn tiếng Việt, test này bỏ qua chúng.)
    const page = await moAppBang(browser, 'admin', '/tong-quan');
    await page.getByRole('button', { name: 'EN', exact: true }).click();
    const coDauTiengViet = /[àáạảãâầấậẩẫăằắặẳẵèéẹẻẽêềếệểễìíịỉĩòóọỏõôồốộổỗơờớợởỡùúụủũưừứựửữỳýỵỷỹđ]/i;
    const manHinh = ['/tong-quan', '/khach-hang', '/them-khach', '/deal', '/nhan-vien', '/chuyen-khach', '/import-excel'];
    for (const duong of manHinh) {
      await test.step(`Màn hình ${duong}`, async () => {
        await vao(page, duong);
        const chu = await page
          .locator('nav, h1, h2, th, button, label:not(.check-row), .metric-label, .hint')
          .allInnerTexts();
        const conTiengViet = chu.map((t) => t.trim()).filter((t) => coDauTiengViet.test(t));
        expect(conTiengViet, `Chữ tiếng Việt còn sót ở ${duong}`).toEqual([]);
      });
    }
  });

  test('A5 · Khung trang trên máy tính: menu trái, tên người dùng, VI/EN, Đăng xuất', async ({ browser }) => {
    // Cách làm: Lan đăng nhập trên màn hình máy tính.
    // Kết quả đúng: menu bên trái có Trang chủ, Khách hàng, Deal; có tên "Lan"; có nút VI/EN và "Đăng xuất".
    const page = await moAppBang(browser, 'lan', '/trang-chu');
    const menu = page.locator('nav');
    await expect(menu.getByRole('link', { name: 'Trang chủ' })).toBeVisible();
    await expect(menu.getByRole('link', { name: 'Khách hàng' })).toBeVisible();
    await expect(menu.getByRole('link', { name: 'Deal', exact: true })).toBeVisible();
    await expect(page.locator('.side-user-name')).toHaveText('Lan');
    await expect(page.getByRole('button', { name: 'VI', exact: true })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Đăng xuất' })).toBeVisible();
  });

  test('A6 · Gõ địa chỉ không có: hiện "Không tìm thấy trang này", không trắng trang', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/trang-chu');
    await page.goto('/abc-khong-co');
    await expect(page.getByText('Không tìm thấy trang này.')).toBeVisible();
  });

  test('A7 · Màu sắc chính đúng bản thiết kế (design.md)', async ({ browser }) => {
    // Kết quả đúng: nút chính màu xanh #0F766E chữ trắng; menu trái nền #0F2925.
    // (So sánh giao diện tổng thể bằng mắt vẫn cần người xem, xem HUONG-DAN.md.)
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const nutThem = page.getByRole('link', { name: 'Thêm khách' });
    await expect(nutThem).toHaveCSS('background-color', 'rgb(15, 118, 110)');
    await expect(nutThem).toHaveCSS('color', 'rgb(255, 255, 255)');
    await expect(page.locator('.sidebar')).toHaveCSS('background-color', 'rgb(15, 41, 37)');
  });
});
