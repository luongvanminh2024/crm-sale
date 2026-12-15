// NHÓM C: PHÂN QUYỀN, AI THẤY GÌ (test-plan.md mục 5.C; plan.md bước 3) — NHÓM QUAN TRỌNG NHẤT
// Quy tắc: nhân viên chỉ thấy khách mình phụ trách; admin thấy tất cả.
import { test, expect } from '@playwright/test';
import { KHACH_MAU } from '../tro-giup/tai-khoan';
import { goiBang, maNhanVien, timKhachTheoSdt } from '../tro-giup/supabase';
import { bang, moAppBang, ngayVN, vao } from '../tro-giup/thao-tac';

const TAT_CA_KHACH_MAU = [...KHACH_MAU.lan, ...KHACH_MAU.hung, ...KHACH_MAU.tuan];

test.describe('C. Phân quyền trên giao diện', () => {
  for (const ai of ['lan', 'hung', 'tuan'] as const) {
    test(`C1–C3 · ${ai}: danh sách khách chỉ có khách mình phụ trách`, async ({ browser }) => {
      // Kết quả đúng: thấy đủ khách mẫu của mình, KHÔNG thấy khách mẫu nào của người khác.
      const page = await moAppBang(browser, ai, '/khach-hang');
      for (const ten of KHACH_MAU[ai]) {
        await expect(bang(page).getByText(ten, { exact: true }), `Phải thấy khách "${ten}"`).toBeVisible();
      }
      for (const ten of TAT_CA_KHACH_MAU.filter((t) => !KHACH_MAU[ai].includes(t))) {
        await expect(page.getByText(ten, { exact: true }), `Không được thấy khách "${ten}"`).toHaveCount(0);
      }
    });
  }

  test('C4 · Admin: thấy đủ 10 khách mẫu', async ({ browser }) => {
    const page = await moAppBang(browser, 'admin', '/khach-hang');
    for (const ten of TAT_CA_KHACH_MAU) {
      await expect(bang(page).getByText(ten, { exact: true })).toBeVisible();
    }
  });

  test('C5 · Lan: danh sách deal chỉ có deal của khách Lan', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/deal');
    await expect(bang(page).getByText('Gói cơ bản 12 tháng', { exact: true })).toBeVisible(); // deal của Lan
    await expect(page.getByText('Báo giá 50 bộ bàn ghế')).toHaveCount(0); // deal của Hùng
    await expect(page.getByText('Hợp đồng bảo trì năm')).toHaveCount(0); // deal của Tuấn
  });

  test('C6 · Lan tìm khách của Hùng (theo tên hoặc số): không ra kết quả', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/khach-hang');
    const oTim = page.getByPlaceholder('Tìm theo tên hoặc số điện thoại');
    await oTim.fill('Minh Phát');
    await expect(page.getByText('Không tìm thấy khách nào.')).toBeVisible();
    await oTim.fill('0285551000');
    await expect(page.getByText('Không tìm thấy khách nào.')).toBeVisible();
  });

  test('C7, C8 · Lan gõ thẳng địa chỉ trang khách của Hùng: không xem, không sửa được', async ({ browser }) => {
    // Cách làm: lấy mã của khách "Công ty TNHH Minh Phát" (khách của Hùng), rồi Lan gõ thẳng
    // các địa chỉ: xem chi tiết, sửa khách, thêm deal, ghi hoạt động.
    const khach = await timKhachTheoSdt('0285551000');
    const lan = await moAppBang(browser, 'lan', '/trang-chu');
    for (const duong of ['', '/sua', '/them-deal', '/ghi-hoat-dong']) {
      await test.step(`Địa chỉ /khach-hang/${khach.id}${duong}`, async () => {
        await vao(lan, `/khach-hang/${khach.id}${duong}`);
        await expect(lan.getByText('Bạn không có quyền xem trang này.')).toBeVisible();
        await expect(lan.getByText('Công ty TNHH Minh Phát')).toHaveCount(0);
        await expect(lan.getByRole('button', { name: 'Lưu' })).toHaveCount(0);
      });
    }
  });

  test('C9 · Menu của nhân viên không có các mục của admin', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/trang-chu');
    const menu = page.locator('nav');
    for (const muc of ['Tổng quan', 'Nhân viên', 'Chuyển khách', 'Import Excel']) {
      await expect(menu.getByRole('link', { name: muc }), `Menu không được có "${muc}"`).toHaveCount(0);
    }
  });

  test('C10 · Nhân viên gõ thẳng địa chỉ trang admin: báo không có quyền', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/trang-chu');
    for (const duong of ['/tong-quan', '/nhan-vien', '/chuyen-khach', '/import-excel']) {
      await test.step(duong, async () => {
        await vao(page, duong);
        await expect(page.getByText('Bạn không có quyền xem trang này.')).toBeVisible();
      });
    }
  });

  test('C11 · Nhân viên mở khách của mình: không có nút "Xóa khách"', async ({ browser }) => {
    const khach = await timKhachTheoSdt('0905551234'); // Nguyễn Văn An, khách của Lan
    const page = await moAppBang(browser, 'lan', `/khach-hang/${khach.id}`);
    await expect(page.getByRole('heading', { name: 'Nguyễn Văn An' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Xóa khách' })).toHaveCount(0);
  });

  test('C12 · Hùng xem lịch sử chăm sóc: đúng tên người ghi, không lộ email người khác', async ({ browser }) => {
    const khach = await timKhachTheoSdt('0285551000'); // Minh Phát, khách của Hùng
    const page = await moAppBang(browser, 'hung', `/khach-hang/${khach.id}`);
    await expect(page.locator('.tl-head').first()).toContainText('Hùng');
    const toanTrang = await page.locator('body').innerText();
    for (const email of ['admin@congty.vn', 'lan@congty.vn', 'tuan@congty.vn']) {
      expect(toanTrang, `Không được hiện email ${email}`).not.toContain(email);
    }
  });
});

// C13: KIỂM TRA SÂU — gọi thẳng vào Supabase, bỏ qua giao diện.
// Giống như một người rành kỹ thuật cố tình "mò" bằng tài khoản của Lan.
// Nếu nhóm này hỏng tức là dữ liệu đang bị lộ thật sự, phải sửa ngay.
test.describe('C13. Phân quyền được khóa ở Supabase (gọi thẳng, bỏ qua giao diện)', () => {
  // Trước khi thử: admin tạo 2 khách thử, một của Lan, một của Hùng.
  // Các lần "thử phá" bên dưới nhắm vào 2 khách thử này, để nếu phân quyền có lỗi
  // thì cũng không làm hỏng dữ liệu mẫu.
  const SDT_KHACH_HUNG = '0999100002';
  const SDT_KHACH_LAN = '0999100001';
  test.beforeAll(async () => {
    const lanId = await maNhanVien('lan@congty.vn');
    const hungId = await maNhanVien('hung@congty.vn');
    await goiBang('admin', 'DELETE', `customers?phone=in.(${SDT_KHACH_LAN},${SDT_KHACH_HUNG})`);
    await goiBang('admin', 'POST', 'customers', [
      { name: 'TEST-C13-khach-cua-Lan', phone: SDT_KHACH_LAN, owner_id: lanId, note: 'gốc' },
      { name: 'TEST-C13-khach-cua-Hung', phone: SDT_KHACH_HUNG, owner_id: hungId, note: 'gốc' },
    ]);
  });

  test('C13a · Lan đọc toàn bộ bảng khách: chỉ nhận về khách của Lan', async () => {
    const lanId = await maNhanVien('lan@congty.vn');
    const r = await goiBang('lan', 'GET', 'customers?select=id,name,owner_id');
    expect(r.status).toBe(200);
    expect(r.data.length).toBeGreaterThan(0);
    const khongPhaiCuaLan = r.data.filter((c: any) => c.owner_id !== lanId).map((c: any) => c.name);
    expect(khongPhaiCuaLan, 'Lan nhận được khách của người khác').toEqual([]);
  });

  test('C13b · Lan hỏi đích danh khách của Hùng: không nhận được gì', async () => {
    const r = await goiBang('lan', 'GET', `customers?select=*&phone=eq.${SDT_KHACH_HUNG}`);
    expect(r.data).toEqual([]);
  });

  test('C13c · Lan sửa khách của Hùng: không sửa được dòng nào', async () => {
    const r = await goiBang('lan', 'PATCH', `customers?phone=eq.${SDT_KHACH_HUNG}`, { note: 'Lan sửa trộm' });
    expect(Array.isArray(r.data) ? r.data : [], 'Không dòng nào được sửa').toEqual([]);
    const sauKhiThu = await timKhachTheoSdt(SDT_KHACH_HUNG);
    expect(sauKhiThu.note).toBe('gốc');
  });

  test('C13d · Lan xóa khách (kể cả khách của mình): không xóa được, chỉ admin được xóa', async () => {
    await goiBang('lan', 'DELETE', `customers?phone=eq.${SDT_KHACH_LAN}`);
    await goiBang('lan', 'DELETE', `customers?phone=eq.${SDT_KHACH_HUNG}`);
    expect(await timKhachTheoSdt(SDT_KHACH_LAN), 'Khách của Lan phải còn').toBeTruthy();
    expect(await timKhachTheoSdt(SDT_KHACH_HUNG), 'Khách của Hùng phải còn').toBeTruthy();
  });

  test('C13e · Lan tạo khách rồi gán cho Hùng: bị từ chối', async () => {
    const hungId = await maNhanVien('hung@congty.vn');
    const r = await goiBang('lan', 'POST', 'customers', { name: 'TEST-gan-trom', phone: '0999000001', owner_id: hungId });
    expect(r.status, 'Supabase phải từ chối (mã 401 hoặc 403)').toBeGreaterThanOrEqual(400);
    expect(await timKhachTheoSdt('0999000001')).toBeUndefined();
  });

  test('C13f · Lan chuyển khách của mình sang tên Hùng: bị từ chối', async () => {
    const hungId = await maNhanVien('hung@congty.vn');
    const r = await goiBang('lan', 'PATCH', `customers?phone=eq.${SDT_KHACH_LAN}`, { owner_id: hungId });
    expect(r.status).toBeGreaterThanOrEqual(400);
    const lanId = await maNhanVien('lan@congty.vn');
    expect((await timKhachTheoSdt(SDT_KHACH_LAN)).owner_id).toBe(lanId);
  });

  test('C13g · Lan đọc deal và hoạt động: chỉ thuộc khách của Lan', async () => {
    const khachCuaLan = (await goiBang('lan', 'GET', 'customers?select=id')).data.map((c: any) => c.id);
    const deals = (await goiBang('lan', 'GET', 'deals?select=id,customer_id')).data;
    const acts = (await goiBang('lan', 'GET', 'activities?select=id,customer_id')).data;
    expect(deals.filter((d: any) => !khachCuaLan.includes(d.customer_id))).toEqual([]);
    expect(acts.filter((a: any) => !khachCuaLan.includes(a.customer_id))).toEqual([]);
  });

  test('C13h · Lan ghi hoạt động cho khách của Hùng: bị từ chối', async () => {
    const khach = await timKhachTheoSdt(SDT_KHACH_HUNG);
    const lanId = await maNhanVien('lan@congty.vn');
    const r = await goiBang('lan', 'POST', 'activities', {
      customer_id: khach.id,
      type: 't_call',
      note: 'TEST ghi trộm',
      done_on: ngayVN().iso,
      created_by: lanId,
    });
    expect(r.status).toBeGreaterThanOrEqual(400);
  });

  test('C13i · Lan ghi hoạt động mạo danh người khác: bị từ chối', async () => {
    const khach = await timKhachTheoSdt(SDT_KHACH_LAN);
    const hungId = await maNhanVien('hung@congty.vn');
    const r = await goiBang('lan', 'POST', 'activities', {
      customer_id: khach.id,
      type: 't_call',
      note: 'TEST mạo danh',
      done_on: ngayVN().iso,
      created_by: hungId,
    });
    expect(r.status).toBeGreaterThanOrEqual(400);
  });

  test('C13j · Lan chỉ xem được hồ sơ của mình, không tự nâng mình lên admin', async () => {
    const hoSo = await goiBang('lan', 'GET', 'profiles?select=email,role');
    expect(hoSo.data).toEqual([{ email: 'lan@congty.vn', role: 'staff' }]);
    await goiBang('lan', 'PATCH', 'profiles?email=eq.lan@congty.vn', { role: 'admin' });
    const sau = await goiBang('admin', 'GET', 'profiles?select=role&email=eq.lan@congty.vn');
    // Phòng khi phân quyền có lỗi: admin trả Lan về vai trò nhân viên trước khi báo kết quả.
    await goiBang('admin', 'PATCH', 'profiles?email=eq.lan@congty.vn', { role: 'staff' });
    expect(sau.data[0].role).toBe('staff');
  });

  test('C13k · Người chưa đăng nhập: không đọc được bảng nào', async () => {
    for (const bangDl of ['customers', 'deals', 'activities', 'profiles']) {
      const r = await goiBang(null, 'GET', `${bangDl}?select=*`);
      const nhanDuoc = Array.isArray(r.data) ? r.data.length : 0;
      expect(nhanDuoc, `Bảng ${bangDl} không được trả dữ liệu cho người lạ`).toBe(0);
    }
  });

  test('C13l · Nhân viên không gọi được hàm tạo dữ liệu mẫu (chỉ dành cho khóa quản trị)', async () => {
    const r = await goiBang('lan', 'POST', 'rpc/seed_sample_data', {});
    expect(r.status).toBeGreaterThanOrEqual(400);
  });
});
