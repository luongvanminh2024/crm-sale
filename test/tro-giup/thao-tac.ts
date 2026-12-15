// Các thao tác dùng lại nhiều lần trong test: mở app bằng một tài khoản,
// tạo khách thử, thêm deal, ghi hoạt động, tính ngày theo giờ Việt Nam...
import { Browser, BrowserContext, Page, expect, test } from '@playwright/test';
import { DIA_CHI_APP } from './cau-hinh';
import { Ai, TAI_KHOAN, filePhien } from './tai-khoan';

// ---------------- Mở app ----------------

/**
 * Các cửa sổ đã mở, kèm mã của test đã mở chúng.
 * Mỗi khi một test mới mở cửa sổ, các cửa sổ của test TRƯỚC được đóng lại,
 * để không bị dồn hàng chục cửa sổ (nhất là khi chạy có hiện trình duyệt, máy sẽ chậm và test hỏng oan).
 */
const cuaSoDaMo: { maTest: string; context: BrowserContext }[] = [];

async function dongCuaSoCuaTestTruoc(): Promise<void> {
  const maTest = test.info().testId;
  for (let i = cuaSoDaMo.length - 1; i >= 0; i--) {
    if (cuaSoDaMo[i].maTest !== maTest) {
      await cuaSoDaMo[i].context.close().catch(() => {});
      cuaSoDaMo.splice(i, 1);
    }
  }
}

function ghiNhoCuaSo(context: BrowserContext): void {
  cuaSoDaMo.push({ maTest: test.info().testId, context });
}

/**
 * Mở một cửa sổ trình duyệt MỚI, đã đăng nhập sẵn bằng tài khoản `ai`.
 * Giống như mỗi người dùng một máy riêng: Lan một cửa sổ, Hùng một cửa sổ.
 */
export async function moAppBang(browser: Browser, ai: Ai, duongDan = '/'): Promise<Page> {
  await dongCuaSoCuaTestTruoc();
  const context = await browser.newContext({
    baseURL: DIA_CHI_APP,
    storageState: filePhien(ai),
    locale: 'vi-VN',
    timezoneId: 'Asia/Ho_Chi_Minh',
    viewport: { width: 1366, height: 800 },
  });
  ghiNhoCuaSo(context);
  const page = await context.newPage();
  await vao(page, duongDan);
  return page;
}

/** Mở một cửa sổ trình duyệt MỚI, chưa đăng nhập ai cả. */
export async function moAppChuaDangNhap(browser: Browser): Promise<Page> {
  await dongCuaSoCuaTestTruoc();
  const context = await browser.newContext({ baseURL: DIA_CHI_APP, locale: 'vi-VN', timezoneId: 'Asia/Ho_Chi_Minh' });
  ghiNhoCuaSo(context);
  const page = await context.newPage();
  await page.goto('/');
  await expect(page.getByLabel('Mật khẩu')).toBeVisible();
  return page;
}

/** Đi tới một trang trong app (gõ địa chỉ) và chờ app tải xong dữ liệu. */
export async function vao(page: Page, duongDan: string): Promise<void> {
  await page.goto(duongDan);
  await choTaiXong(page);
}

/**
 * Chờ màn hình "Đang tải dữ liệu..." biến mất và trang đã hiện ra.
 * Trang đã hiện ra = thấy tiêu đề trang, HOẶC thấy câu "Bạn không có quyền xem trang này."
 * (trang báo không có quyền chỉ có một câu đó, không có tiêu đề).
 */
export async function choTaiXong(page: Page): Promise<void> {
  await expect(page.locator('.loading-screen')).toHaveCount(0);
  await expect(page.locator('h1').or(page.getByText('Bạn không có quyền xem trang này.')).first()).toBeVisible();
}

/** Đăng nhập bằng cách gõ email và mật khẩu vào trang đăng nhập (giống người thật). */
export async function goDangNhap(page: Page, email: string, mk: string): Promise<void> {
  await page.getByLabel('Email').fill(email);
  await page.getByLabel('Mật khẩu').fill(mk);
  await page.getByRole('button', { name: 'Đăng nhập', exact: true }).click();
}

// ---------------- Ngày tháng (giờ Việt Nam) ----------------

/**
 * Ngày theo giờ Việt Nam, cách hôm nay `lech` ngày (âm = trước đây, dương = sau này).
 * Trả về 2 dạng: `iso` để gõ vào ô chọn ngày (2026-12-15), `hienThi` như app hiện (15/12/2026).
 */
export function ngayVN(lech = 0): { iso: string; hienThi: string } {
  const d = new Date(Date.now() + 7 * 3600_000 + lech * 86400_000);
  const y = d.getUTCFullYear();
  const m = String(d.getUTCMonth() + 1).padStart(2, '0');
  const dd = String(d.getUTCDate()).padStart(2, '0');
  return { iso: `${y}-${m}-${dd}`, hienThi: `${dd}/${m}/${y}` };
}

// ---------------- Dữ liệu thử ----------------

/** Một số điện thoại ngẫu nhiên dành cho khách thử (bắt đầu bằng 0999, 10 chữ số). */
export function sdtThu(): string {
  return '0999' + String(Math.floor(Math.random() * 1_000_000)).padStart(6, '0');
}

/** Tên khách thử. Luôn bắt đầu bằng "TEST-" để bước dọn dẹp tự xóa sau khi chạy. */
export function tenThu(moTa: string): string {
  return `TEST-${moTa}-${Math.floor(Math.random() * 10000)}`;
}

/**
 * Thêm một khách mới qua form "Thêm khách", trả về mã khách (số trên thanh địa chỉ).
 * `phuTrach`: chỉ admin mới chọn được người phụ trách.
 */
export async function taoKhach(
  page: Page,
  k: { ten: string; sdt: string; nguon?: string; ghiChu?: string; phuTrach?: string },
): Promise<number> {
  await vao(page, '/them-khach');
  await page.getByLabel('Tên khách hàng').fill(k.ten);
  await page.getByLabel('Số điện thoại').fill(k.sdt);
  if (k.nguon) await page.getByRole('radio', { name: k.nguon, exact: true }).click();
  if (k.ghiChu) await page.getByLabel('Ghi chú').fill(k.ghiChu);
  if (k.phuTrach) await page.getByLabel('Phụ trách').selectOption({ label: k.phuTrach });
  await page.getByRole('button', { name: 'Lưu', exact: true }).click();
  await expect(page).toHaveURL(/\/khach-hang\/\d+$/);
  await expect(page.locator('h1')).toHaveText(k.ten);
  return Number(page.url().match(/\/khach-hang\/(\d+)$/)![1]);
}

/** Thêm deal cho khách qua form "Thêm deal". */
export async function taoDeal(
  page: Page,
  khachId: number,
  d: { ten: string; giaTri?: string; giaiDoan?: string },
): Promise<void> {
  await vao(page, `/khach-hang/${khachId}/them-deal`);
  await page.getByLabel('Tên deal').fill(d.ten);
  if (d.giaiDoan) await page.getByRole('radio', { name: d.giaiDoan, exact: true }).click();
  if (d.giaTri) await page.getByLabel('Giá trị dự kiến (VNĐ)').fill(d.giaTri);
  await page.getByRole('button', { name: 'Lưu', exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/khach-hang/${khachId}$`));
  await expect(page.getByRole('link', { name: new RegExp(d.ten) })).toBeVisible();
}

/**
 * Ghi một hoạt động cho khách qua form "Ghi hoạt động".
 * - `ngayLam`: số ngày lệch so với hôm nay (ví dụ -4 = 4 ngày trước). Bỏ trống = hôm nay.
 * - `henLai`: số ngày lệch của ngày hẹn liên hệ lại; null = "Không hẹn". Bỏ trống = để mặc định.
 * - `deal`: tên deal muốn gắn; null = "Không gắn deal". Bỏ trống = để mặc định.
 */
export async function ghiHoatDong(
  page: Page,
  khachId: number,
  h: { noiDung: string; loai?: string; ngayLam?: number; henLai?: number | null; deal?: string | null },
): Promise<void> {
  await vao(page, `/khach-hang/${khachId}/ghi-hoat-dong`);
  if (h.loai) await page.getByRole('radio', { name: h.loai, exact: true }).click();
  await page.getByLabel('Nội dung').fill(h.noiDung);
  if (h.henLai === null) await page.getByRole('radio', { name: 'Không hẹn' }).click();
  else if (h.henLai !== undefined) await page.getByLabel('Hoặc chọn ngày khác').fill(ngayVN(h.henLai).iso);
  if (h.ngayLam !== undefined) await page.getByLabel('Ngày thực hiện').fill(ngayVN(h.ngayLam).iso);
  if (h.deal === null) await page.getByLabel('Thuộc deal').selectOption({ label: 'Không gắn deal' });
  else if (h.deal) await page.getByLabel('Thuộc deal').selectOption({ label: h.deal });
  await page.getByRole('button', { name: 'Lưu', exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/khach-hang/${khachId}$`));
  await expect(page.locator('.tl-note', { hasText: h.noiDung })).toBeVisible();
}

/** Bảng danh sách (khách hàng, deal...) trên màn hình máy tính. */
export function bang(page: Page) {
  return page.locator('table').first();
}

/** Tên hiện trong app của một tài khoản. */
export function tenCua(ai: Ai): string {
  return TAI_KHOAN[ai].ten;
}
