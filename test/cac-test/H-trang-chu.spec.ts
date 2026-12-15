// NHÓM H: TRANG CHỦ NHÂN VIÊN — VIỆC HÔM NAY, TRỄ HẸN, DEAL NẰM IM (test-plan.md mục 5.H; plan.md bước 9)
//
// Test này TỰ TẠO dữ liệu riêng (khách "TEST-..."), nên chạy vào ngày nào cũng ra cùng kết quả,
// không phụ thuộc "ngày N" của dữ liệu mẫu.
//
// Quy tắc cần kiểm tra:
//  - "Việc hôm nay": khách có ngày hẹn liên hệ lại là hôm nay, hoặc đã qua (trễ hẹn, tô đỏ).
//    Chỉ tính hoạt động MỚI NHẤT của mỗi khách.
//  - "Deal nằm im": deal chưa chốt / chưa thất bại, và HƠN 3 ngày không có hoạt động.
import { test, expect, Page } from '@playwright/test';
import { luiNgayTaoDeal } from '../tro-giup/supabase';
import { ghiHoatDong, moAppBang, sdtThu, taoDeal, taoKhach, tenThu, vao } from '../tro-giup/thao-tac';

/** Dòng "việc cần làm" của một khách trên Trang chủ. */
const viecCua = (page: Page, tenKhach: string) => page.locator('.task', { hasText: tenKhach });
/** Thẻ "deal nằm im" của một deal trên Trang chủ. */
const dealNamIm = (page: Page, tenDeal: string) => page.locator('.warn-card', { hasText: tenDeal });

test.describe('H. Trang chủ nhân viên', () => {
  test('H1, H4–H9 · Việc hôm nay, trễ hẹn và deal nằm im thay đổi đúng theo hoạt động', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/trang-chu');
    const tenKhach = tenThu('H');
    const khachId = await taoKhach(page, { ten: tenKhach, sdt: sdtThu() });
    const tenDeal = 'Deal thử H nằm im';
    await taoDeal(page, khachId, { ten: tenDeal, giaiDoan: 'Đã tư vấn / gửi báo giá' });
    await luiNgayTaoDeal(khachId, 10); // giả lập deal đã tạo từ 10 ngày trước

    await test.step('H1, H7 · Hoạt động 4 ngày trước, hẹn gọi lại hôm qua → trễ hẹn 1 ngày (tô đỏ), deal nằm im 4 ngày', async () => {
      await ghiHoatDong(page, khachId, { noiDung: 'Gọi lần 1', ngayLam: -4, henLai: -1, deal: tenDeal });
      await vao(page, '/trang-chu');
      await expect(viecCua(page, tenKhach)).toContainText('Trễ 1 ngày');
      await expect(viecCua(page, tenKhach)).toHaveClass(/overdue/);
      await expect(viecCua(page, tenKhach).locator('.chip-overdue')).toHaveCSS('color', 'rgb(180, 35, 24)'); // màu đỏ #B42318
      await expect(dealNamIm(page, tenDeal)).toContainText('Nằm im 4 ngày');
    });

    await test.step('H5, H6 · Hoạt động 3 ngày trước, hẹn hôm nay → hiện "Hôm nay" (không đỏ); đúng 3 ngày thì CHƯA tính nằm im', async () => {
      await ghiHoatDong(page, khachId, { noiDung: 'Gọi lần 2', ngayLam: -3, henLai: 0, deal: tenDeal });
      await vao(page, '/trang-chu');
      await expect(viecCua(page, tenKhach)).toContainText('Hôm nay');
      await expect(viecCua(page, tenKhach)).not.toHaveClass(/overdue/);
      await expect(dealNamIm(page, tenDeal)).toHaveCount(0);
    });

    await test.step('H4, H8 · Hoạt động hôm nay, hẹn 7 ngày nữa → khách biến khỏi "việc hôm nay", deal hết nằm im', async () => {
      await ghiHoatDong(page, khachId, { noiDung: 'Gọi lần 3', ngayLam: 0, henLai: 7, deal: tenDeal });
      await vao(page, '/trang-chu');
      await expect(viecCua(page, tenKhach)).toHaveCount(0);
      await expect(dealNamIm(page, tenDeal)).toHaveCount(0);
    });
  });

  test('H9 · Deal đang nằm im mà chuyển sang "Thất bại" thì không còn trong danh sách nằm im', async ({ browser }) => {
    const page = await moAppBang(browser, 'lan', '/trang-chu');
    const khachId = await taoKhach(page, { ten: tenThu('H9'), sdt: sdtThu() });
    const tenDeal = 'Deal thử H9';
    await taoDeal(page, khachId, { ten: tenDeal });
    await luiNgayTaoDeal(khachId, 6);
    await vao(page, '/trang-chu');
    await expect(dealNamIm(page, tenDeal)).toContainText('Nằm im 6 ngày');

    await vao(page, `/khach-hang/${khachId}`);
    await page.getByRole('link', { name: new RegExp(tenDeal) }).click();
    await page.getByRole('radio', { name: 'Thất bại', exact: true }).click();
    await page.getByRole('button', { name: 'Lưu', exact: true }).click();
    // Chờ lưu xong: app quay về trang khách và deal hiện giai đoạn "Thất bại".
    await expect(page).toHaveURL(new RegExp(`/khach-hang/${khachId}$`));
    await expect(page.getByRole('link', { name: new RegExp(tenDeal) })).toContainText('Thất bại');
    await vao(page, '/trang-chu');
    await expect(dealNamIm(page, tenDeal)).toHaveCount(0);
  });

  test('H2, H3 · Mỗi người chỉ thấy việc và deal nằm im của mình', async ({ browser }) => {
    // Lan có một khách trễ hẹn và một deal nằm im; Hùng và Tuấn không được thấy chúng.
    const lan = await moAppBang(browser, 'lan', '/trang-chu');
    const tenKhach = tenThu('H2');
    const khachId = await taoKhach(lan, { ten: tenKhach, sdt: sdtThu() });
    await taoDeal(lan, khachId, { ten: 'Deal thử H2 của Lan' });
    await luiNgayTaoDeal(khachId, 8);
    await ghiHoatDong(lan, khachId, { noiDung: 'Gọi', ngayLam: -5, henLai: -2 });
    await vao(lan, '/trang-chu');
    await expect(viecCua(lan, tenKhach)).toBeVisible();

    for (const ai of ['hung', 'tuan'] as const) {
      await test.step(`Trang chủ của ${ai}`, async () => {
        const page = await moAppBang(browser, ai, '/trang-chu');
        await expect(page.getByText(tenKhach)).toHaveCount(0);
        await expect(page.getByText('Deal thử H2 của Lan')).toHaveCount(0);
      });
    }
  });

  // H10 (đổi ngày lúc nửa đêm giờ Việt Nam) cần thử bằng tay, xem HUONG-DAN.md.
});
