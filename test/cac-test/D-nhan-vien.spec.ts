// NHÓM D: ADMIN QUẢN LÝ NHÂN VIÊN (test-plan.md mục 5.D; plan.md bước 5)
import { test, expect, Page } from '@playwright/test';
import { KHACH_MAU, matKhau, TAI_KHOAN } from '../tro-giup/tai-khoan';
import { goiBang, maNhanVien, moKhoa } from '../tro-giup/supabase';
import { goDangNhap, moAppBang, moAppChuaDangNhap, vao } from '../tro-giup/thao-tac';

/** Dòng của một nhân viên trong bảng Nhân viên. */
const dongCua = (page: Page, ten: string) => page.locator('tbody tr', { has: page.getByText(ten, { exact: true }) });

test.describe('D. Admin quản lý nhân viên', () => {
  test('D1 · Danh sách nhân viên: đủ 4 người, đúng vai trò, đang làm, đúng số khách', async ({ browser }) => {
    const page = await moAppBang(browser, 'admin', '/nhan-vien');
    for (const ai of ['admin', 'lan', 'hung', 'tuan'] as const) {
      await test.step(TAI_KHOAN[ai].ten, async () => {
        const dong = dongCua(page, TAI_KHOAN[ai].ten);
        await expect(dong).toContainText(TAI_KHOAN[ai].email);
        await expect(dong).toContainText(ai === 'admin' ? 'Admin' : 'Nhân viên');
        await expect(dong).toContainText('Đang làm');
        // Số khách trên màn hình phải khớp với số khách thật trong dữ liệu.
        // Admin không phụ trách khách nên ô "Số khách" của admin để trống: không kiểm tra dòng admin.
        if (ai === 'admin') return;
        const id = await maNhanVien(TAI_KHOAN[ai].email);
        const soKhach = (await goiBang('admin', 'GET', `customers?select=id&owner_id=eq.${id}`)).data.length;
        await expect(dong.locator('td.num').first()).toHaveText(String(soKhach));
      });
    }
  });

  test('D2 · Bấm vào tên Lan: thấy các khách Lan phụ trách', async ({ browser }) => {
    const page = await moAppBang(browser, 'admin', '/nhan-vien');
    await page.getByRole('link', { name: 'Lan', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Khách do Lan phụ trách' })).toBeVisible();
    for (const ten of KHACH_MAU.lan) await expect(page.getByText(ten, { exact: true })).toBeVisible();
    await expect(page.getByText('Công ty TNHH Minh Phát')).toHaveCount(0);
  });

  // CHƯA LÀM ĐƯỢC: app chưa có chức năng tạo tài khoản (cần Edge Function trên Supabase, xem test-plan.md mục 6).
  // Khi chức năng này làm xong, đổi "test.fixme" thành "test" để bật lại.
  test.fixme('D3 · Admin tạo tài khoản mới, người đó đăng nhập được', async () => {});

  test('D4 · Tạo tài khoản với thông tin sai: báo lỗi ngay dưới ô nhập', async ({ browser }) => {
    const page = await moAppBang(browser, 'admin', '/nhan-vien');
    const nutTao = page.getByRole('button', { name: 'Tạo tài khoản' });
    await test.step('Bỏ trống họ tên và email', async () => {
      await nutTao.click();
      await expect(page.getByText('Hãy nhập họ tên.')).toBeVisible();
      await expect(page.getByText('Email chưa đúng.')).toBeVisible();
    });
    await test.step('Email sai dạng', async () => {
      await page.getByLabel('Họ tên').fill('Người Thử');
      await page.locator('#ue').fill('khong-phai-email');
      await expect(page.getByText('Email chưa đúng.')).toBeVisible();
    });
    await test.step('Email đã có tài khoản (lan@congty.vn)', async () => {
      await page.locator('#ue').fill('lan@congty.vn');
      await expect(page.getByText('Email này đã có tài khoản.')).toBeVisible();
    });
  });

  test('D5–D8 · Khóa tài khoản Tuấn rồi mở khóa lại', async ({ browser }) => {
    // Cửa sổ của Tuấn mở sẵn từ trước khi bị khóa (dùng cho D6).
    const tuanDangMo = await moAppBang(browser, 'tuan', '/khach-hang');
    const admin = await moAppBang(browser, 'admin', '/nhan-vien');
    try {
      await test.step('Admin bấm "Khóa" ở dòng Tuấn → trạng thái thành "Đã khóa"', async () => {
        await dongCua(admin, 'Tuấn').getByRole('button', { name: 'Khóa' }).click();
        await expect(dongCua(admin, 'Tuấn')).toContainText('Đã khóa');
      });

      await test.step('D5 · Tuấn đăng nhập: không vào được, báo tài khoản bị khóa', async () => {
        const page = await moAppChuaDangNhap(browser);
        await goDangNhap(page, TAI_KHOAN.tuan.email, matKhau('tuan'));
        await expect(page.getByRole('alert')).toContainText('đã bị khóa');
        await expect(page).not.toHaveURL(/trang-chu/);
        await page.context().close();
      });

      await test.step('D6 · Cửa sổ Tuấn đang mở, bấm F5: không còn thấy dữ liệu khách', async () => {
        await tuanDangMo.reload();
        await expect(tuanDangMo.getByLabel('Mật khẩu')).toBeVisible();
        await expect(tuanDangMo.getByText('Công ty CP Sao Việt')).toHaveCount(0);
      });

      await test.step('D8 · Trang Chuyển khách: Tuấn không có trong danh sách người nhận', async () => {
        await vao(admin, '/chuyen-khach');
        await admin.getByLabel('Từ nhân viên').selectOption({ label: 'Lan' });
        await expect(admin.getByLabel('Sang nhân viên').locator('option', { hasText: 'Tuấn' })).toHaveCount(0);
      });

      await test.step('D7 · Admin mở khóa, Tuấn đăng nhập lại được và thấy đủ khách', async () => {
        await vao(admin, '/nhan-vien');
        await dongCua(admin, 'Tuấn').getByRole('button', { name: 'Mở khóa' }).click();
        await expect(dongCua(admin, 'Tuấn')).toContainText('Đang làm');
        const page = await moAppChuaDangNhap(browser);
        await goDangNhap(page, TAI_KHOAN.tuan.email, matKhau('tuan'));
        await expect(page).toHaveURL(/\/trang-chu$/);
        await page.getByRole('link', { name: 'Khách hàng' }).click();
        for (const ten of KHACH_MAU.tuan) await expect(page.getByText(ten, { exact: true }).first()).toBeVisible();
      });
    } finally {
      // Dù test có hỏng giữa chừng, luôn mở khóa lại Tuấn để không ảnh hưởng test khác.
      await moKhoa(TAI_KHOAN.tuan.email);
    }
  });
});
