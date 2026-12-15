// NHÓM B: ĐĂNG NHẬP, ĐĂNG XUẤT, QUÊN MẬT KHẨU (test-plan.md mục 5.B; plan.md bước 4)
// Các test ở đây gõ email và mật khẩu thật vào trang đăng nhập, giống người dùng.
import { test, expect } from '@playwright/test';
import { matKhau, TAI_KHOAN } from '../tro-giup/tai-khoan';
import { goDangNhap, moAppChuaDangNhap } from '../tro-giup/thao-tac';

const LOI_SAI_MAT_KHAU = 'Email hoặc mật khẩu không đúng.';

test.describe('B. Đăng nhập, đăng xuất, quên mật khẩu', () => {
  test('B1 · Admin đăng nhập đúng: vào trang Tổng quan', async ({ browser }) => {
    const page = await moAppChuaDangNhap(browser);
    await goDangNhap(page, TAI_KHOAN.admin.email, matKhau('admin'));
    await expect(page).toHaveURL(/\/tong-quan$/);
    await expect(page.getByRole('heading', { name: 'Tổng quan cả đội' })).toBeVisible();
  });

  test('B2, B3 · Nhân viên đăng nhập đúng: vào Trang chủ, đúng tên mình', async ({ browser }) => {
    // Thử lần lượt Lan, Hùng, Tuấn. Mỗi người: vào /trang-chu và thấy "Chào <tên>".
    for (const ai of ['lan', 'hung', 'tuan'] as const) {
      await test.step(`Đăng nhập ${TAI_KHOAN[ai].email}`, async () => {
        const page = await moAppChuaDangNhap(browser);
        await goDangNhap(page, TAI_KHOAN[ai].email, matKhau(ai));
        await expect(page).toHaveURL(/\/trang-chu$/);
        await expect(page.getByRole('heading', { name: `Chào ${TAI_KHOAN[ai].ten}` })).toBeVisible();
        await page.context().close();
      });
    }
  });

  test('B4 · Nhập sai mật khẩu: báo lỗi, không vào được', async ({ browser }) => {
    const page = await moAppChuaDangNhap(browser);
    await goDangNhap(page, TAI_KHOAN.lan.email, 'mat-khau-sai-123');
    await expect(page.getByRole('alert')).toHaveText(LOI_SAI_MAT_KHAU);
    await expect(page).not.toHaveURL(/trang-chu/);
  });

  test('B5 · Email không có trong hệ thống: báo lỗi giống hệt B4', async ({ browser }) => {
    // Báo lỗi giống nhau để người lạ không đoán được email nào có tài khoản.
    const page = await moAppChuaDangNhap(browser);
    await goDangNhap(page, 'khong-ton-tai@congty.vn', 'abc12345');
    await expect(page.getByRole('alert')).toHaveText(LOI_SAI_MAT_KHAU);
  });

  test('B6 · Để trống email hoặc mật khẩu: báo lỗi, không gửi đi', async ({ browser }) => {
    const page = await moAppChuaDangNhap(browser);
    let daGuiDangNhap = false;
    page.on('request', (r) => {
      if (r.url().includes('/auth/v1/token')) daGuiDangNhap = true;
    });
    await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
    await expect(page.getByRole('alert')).toBeVisible();
    await page.getByLabel('Email').fill(TAI_KHOAN.lan.email);
    await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
    await expect(page.getByRole('alert')).toBeVisible();
    expect(daGuiDangNhap, 'App không được gửi yêu cầu đăng nhập khi còn ô trống').toBe(false);
  });

  test('B7 · Đăng nhập rồi tải lại trang: vẫn còn đăng nhập', async ({ browser }) => {
    const page = await moAppChuaDangNhap(browser);
    await goDangNhap(page, TAI_KHOAN.hung.email, matKhau('hung'));
    await expect(page).toHaveURL(/\/trang-chu$/);
    await page.reload();
    await expect(page.getByRole('heading', { name: 'Chào Hùng' })).toBeVisible();
  });

  test('B8 · Đăng xuất rồi bấm Back: quay về trang đăng nhập, không thấy dữ liệu cũ', async ({ browser }) => {
    const page = await moAppChuaDangNhap(browser);
    await goDangNhap(page, TAI_KHOAN.hung.email, matKhau('hung'));
    await expect(page).toHaveURL(/\/trang-chu$/);
    await page.getByRole('link', { name: 'Khách hàng' }).click();
    // Tên khách hiện 2 lần trong mã trang (bảng cho máy tính + thẻ cho điện thoại), nên chỉ xem trong bảng.
    await expect(page.locator('table').getByText('Công ty TNHH Minh Phát')).toBeVisible();
    await page.getByRole('button', { name: 'Đăng xuất' }).click();
    await expect(page.getByLabel('Mật khẩu')).toBeVisible();
    await page.goBack();
    await expect(page.getByLabel('Mật khẩu')).toBeVisible();
    await expect(page.getByText('Công ty TNHH Minh Phát')).toHaveCount(0);
  });

  test('B9 · Bấm "Quên mật khẩu?" khi chưa nhập email: nhắc nhập email', async ({ browser }) => {
    const page = await moAppChuaDangNhap(browser);
    await page.getByRole('button', { name: 'Quên mật khẩu?' }).click();
    await expect(page.getByRole('alert')).toHaveText('Nhập email ở ô phía trên trước, rồi bấm lại.');
  });

  test('B10 · Nhập email rồi bấm "Quên mật khẩu?": báo đã gửi email', async ({ browser }) => {
    // Lưu ý: test này CHẶN không cho thư thật được gửi đi (các email @congty.vn là email giả,
    // gửi nhiều thư tới email giả có thể làm Supabase hạn chế dự án). Test chỉ kiểm tra app
    // gọi đúng chức năng gửi thư và hiện đúng thông báo.
    const page = await moAppChuaDangNhap(browser);
    let daGoiGuiThu = false;
    await page.route('**/auth/v1/recover', async (route) => {
      daGoiGuiThu = true;
      await route.fulfill({ status: 200, contentType: 'application/json', body: '{}' });
    });
    await page.getByLabel('Email').fill(TAI_KHOAN.lan.email);
    await page.getByRole('button', { name: 'Quên mật khẩu?' }).click();
    await expect(page.getByRole('status')).toHaveText('Nếu email này có tài khoản, thư đặt lại mật khẩu đã được gửi.');
    expect(daGoiGuiThu).toBe(true);
  });

  test('B11 · Mất mạng khi đăng nhập: báo lỗi mạng dễ hiểu, không trắng trang', async ({ browser }) => {
    const page = await moAppChuaDangNhap(browser);
    await page.context().setOffline(true);
    await goDangNhap(page, TAI_KHOAN.lan.email, 'bat-ky');
    await expect(page.getByRole('alert')).toHaveText('Không kết nối được tới máy chủ. Kiểm tra mạng rồi thử lại.');
    await page.context().setOffline(false);
  });
});
