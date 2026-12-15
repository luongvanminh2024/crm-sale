// NHÓM I: TRANG ADMIN — TỔNG QUAN, NHÂN VIÊN, CHUYỂN KHÁCH (test-plan.md mục 5.I; plan.md bước 10)
//
// Các con số trên trang Tổng quan được so với dữ liệu thật trong Supabase (không so với con số
// cố định), nên test đúng vào bất kỳ ngày nào, kể cả khi đội đã nhập thêm khách.
import { test, expect, Page } from '@playwright/test';
import { goiBang, luiNgayTaoDeal, timKhachTheoSdt } from '../tro-giup/supabase';
import { bang, ghiHoatDong, moAppBang, ngayVN, sdtThu, taoDeal, taoKhach, tenThu, vao } from '../tro-giup/thao-tac';

const GIAI_DOAN: Record<string, string> = {
  s1: 'Mới liên hệ',
  s2: 'Đã tư vấn / gửi báo giá',
  s3: 'Đang thương lượng',
  s4: 'Chốt thành công',
  s5: 'Thất bại',
};

/** Viết số tiền giống app: 85.000.000 ₫ */
const tien = (v: number) => `${v.toLocaleString('de-DE')} ₫`;

/** Dòng kết quả tháng của một nhân viên trên trang Tổng quan. */
const dongKetQua = (page: Page, ten: string) =>
  page.locator('section', { hasText: 'Kết quả từng nhân viên tháng này' }).locator('tbody tr', { hasText: ten });

test.describe('I. Trang admin', () => {
  test('I1 · Số deal và tổng tiền mỗi giai đoạn khớp với dữ liệu', async ({ browser }) => {
    const page = await moAppBang(browser, 'admin', '/tong-quan');
    const deals = (await goiBang('admin', 'GET', 'deals?select=stage,value')).data as { stage: string; value: number }[];
    const khung = page.locator('section', { hasText: 'Deal theo giai đoạn' });
    for (const [ma, ten] of Object.entries(GIAI_DOAN)) {
      await test.step(ten, async () => {
        const cua = deals.filter((d) => d.stage === ma);
        const dong = khung.locator('.bar-row', { hasText: ten });
        await expect(dong).toContainText(`${cua.length} deal`);
        await expect(dong).toContainText(tien(cua.reduce((s, d) => s + d.value, 0)));
      });
    }
  });

  test('I2 · "Deal nằm im của cả đội" có deal nằm im của nhân viên, kèm tên nhân viên', async ({ browser }) => {
    // Lan tạo một deal, giả lập đã tạo 7 ngày trước, không có hoạt động → nằm im 7 ngày.
    const lan = await moAppBang(browser, 'lan', '/khach-hang');
    const khachId = await taoKhach(lan, { ten: tenThu('I2'), sdt: sdtThu() });
    await taoDeal(lan, khachId, { ten: 'Deal thử I2 nằm im' });
    await luiNgayTaoDeal(khachId, 7);

    const admin = await moAppBang(browser, 'admin', '/tong-quan');
    const the = admin.locator('.warn-card', { hasText: 'Deal thử I2 nằm im' });
    await expect(the).toContainText('Lan');
    await expect(the).toContainText('Nằm im 7 ngày');
  });

  test('I3, I4 · Kết quả tháng: chốt thêm một deal thì tiền chốt của nhân viên tăng đúng', async ({ browser }) => {
    const admin = await moAppBang(browser, 'admin', '/tong-quan');
    const truoc = await dongKetQua(admin, 'Hùng').locator('td.num').allInnerTexts();
    const soDealTruoc = Number(truoc[0]);
    const tienTruoc = Number(truoc[1].replace(/\D/g, ''));

    const hung = await moAppBang(browser, 'hung', '/khach-hang');
    const khachId = await taoKhach(hung, { ten: tenThu('I4'), sdt: sdtThu() });
    await taoDeal(hung, khachId, { ten: 'Deal thử I4', giaTri: '7000000', giaiDoan: 'Chốt thành công' });

    await vao(admin, '/tong-quan');
    await expect(dongKetQua(admin, 'Hùng').locator('td.num').nth(0)).toHaveText(String(soDealTruoc + 1));
    await expect(dongKetQua(admin, 'Hùng').locator('td.num').nth(1)).toHaveText(tien(tienTruoc + 7_000_000));
  });

  test('I5, I6 · Chuyển 1 khách từ Tuấn sang Hùng: Tuấn hết thấy, Hùng thấy kèm deal và lịch sử', async ({ browser }) => {
    const admin = await moAppBang(browser, 'admin', '/khach-hang');
    const ten = tenThu('I5');
    const sdt = sdtThu();
    const khachId = await taoKhach(admin, { ten, sdt, phuTrach: 'Tuấn' });
    await taoDeal(admin, khachId, { ten: 'Deal thử I5' });
    await ghiHoatDong(admin, khachId, { noiDung: 'Lịch sử cũ của khách I5' });

    await test.step('I5 · Admin chọn "Từ: Tuấn", "Sang: Hùng", tích khách, bấm Chuyển', async () => {
      await vao(admin, '/chuyen-khach');
      await admin.getByLabel('Từ nhân viên').selectOption({ label: 'Tuấn' });
      await admin.getByLabel('Sang nhân viên').selectOption({ label: 'Hùng' });
      await admin.getByLabel(ten).check();
      await admin.getByRole('button', { name: 'Chuyển 1 khách' }).click();
      await expect(admin.getByText('Đã chuyển 1 khách sang Hùng.')).toBeVisible();
    });

    await test.step('I6 · Tuấn không còn thấy khách này', async () => {
      const tuan = await moAppBang(browser, 'tuan', '/khach-hang');
      await expect(tuan.getByText(ten)).toHaveCount(0);
    });

    await test.step('I6 · Hùng thấy khách, kèm deal và lịch sử cũ', async () => {
      const hung = await moAppBang(browser, 'hung', `/khach-hang/${khachId}`);
      await expect(hung.getByRole('heading', { name: ten })).toBeVisible();
      await expect(hung.getByText('Phụ trách: Hùng')).toBeVisible();
      await expect(hung.getByRole('link', { name: /Deal thử I5/ })).toBeVisible();
      await expect(hung.getByText('Lịch sử cũ của khách I5')).toBeVisible();
    });
  });

  test('I7, I8 · Chuyển nhiều khách cùng lúc; chưa chọn khách thì nút Chuyển bị khóa', async ({ browser }) => {
    const admin = await moAppBang(browser, 'admin', '/khach-hang');
    const ten1 = tenThu('I7a');
    const ten2 = tenThu('I7b');
    const sdt1 = sdtThu();
    const sdt2 = sdtThu();
    await taoKhach(admin, { ten: ten1, sdt: sdt1, phuTrach: 'Lan' });
    await taoKhach(admin, { ten: ten2, sdt: sdt2, phuTrach: 'Lan' });

    await vao(admin, '/chuyen-khach');
    await admin.getByLabel('Từ nhân viên').selectOption({ label: 'Lan' });
    await admin.getByLabel('Sang nhân viên').selectOption({ label: 'Tuấn' });

    await test.step('I8 · Chưa chọn khách nào: nút "Chuyển 0 khách" bị khóa', async () => {
      await expect(admin.getByRole('button', { name: 'Chuyển 0 khách' })).toBeDisabled();
    });

    await test.step('I7 · Chọn 2 khách, bấm Chuyển: cả 2 sang Tuấn', async () => {
      await admin.getByLabel(ten1).check();
      await admin.getByLabel(ten2).check();
      await admin.getByRole('button', { name: 'Chuyển 2 khách' }).click();
      await expect(admin.getByText('Đã chuyển 2 khách sang Tuấn.')).toBeVisible();
      const tuan = await moAppBang(browser, 'tuan', '/khach-hang');
      await expect(bang(tuan).getByText(ten1)).toBeVisible();
      await expect(bang(tuan).getByText(ten2)).toBeVisible();
      const c1 = await timKhachTheoSdt(sdt1);
      const c2 = await timKhachTheoSdt(sdt2);
      expect(c1.owner_id).toBe(c2.owner_id);
    });
  });

  test('I · Kiểm tra ngày trên trang Tổng quan là hôm nay (giờ Việt Nam)', async ({ browser }) => {
    const page = await moAppBang(browser, 'admin', '/tong-quan');
    await expect(page.getByText(`Số liệu tính đến hôm nay, ${ngayVN(0).hienThi}.`)).toBeVisible();
  });
});
