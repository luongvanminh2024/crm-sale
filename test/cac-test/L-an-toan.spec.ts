// NHÓM L: AN TOÀN KEY VÀ MẬT KHẨU (test-plan.md mục 5.L)
// Kiểm tra: khóa bí mật của Supabase và mật khẩu không bị lộ ra ngoài
// (không nằm trong Git, không nằm trong app trên trình duyệt, không in ra màn hình).
import { test, expect } from '@playwright/test';
import { execSync } from 'child_process';
import * as fs from 'fs';
import * as path from 'path';
import { DIA_CHI_APP, lay } from '../tro-giup/cau-hinh';
import { Ai, matKhau, TAI_KHOAN } from '../tro-giup/tai-khoan';
import { goDangNhap, moAppChuaDangNhap } from '../tro-giup/thao-tac';

// Khóa bí mật mới của Supabase luôn bắt đầu bằng chữ này (viết tách ra để chính file test không chứa nó).
const DAU_KHOA_BI_MAT = 'sb_' + 'secret_';

/** Các giá trị bí mật cần đảm bảo không bị lộ (chỉ có trên máy anh Minh; trên GitHub thì chỉ có mật khẩu). */
function cacGiaTriBiMat(): string[] {
  const ds = [lay('SUPABASE_SECRET_KEY')];
  for (const ai of ['admin', 'lan', 'hung', 'tuan'] as Ai[]) ds.push(lay(TAI_KHOAN[ai].bienMatKhau));
  return ds.filter((v) => v && v.length >= 8);
}

test.describe('L. An toàn key và mật khẩu', () => {
  test('L1 · Kho code trên Git không chứa file .env.local, key bí mật hay mật khẩu', async () => {
    const goc = path.resolve(__dirname, '..', '..');
    const cacFile = execSync('git ls-files', { cwd: goc, encoding: 'utf8' }).split('\n').filter(Boolean);

    await test.step('Không có file .env hay .env.local nào được đưa lên Git', async () => {
      expect(cacFile.filter((f) => /(^|\/)\.env(\.|$)/.test(f))).toEqual([]);
    });

    await test.step('Không file nào chứa khóa bí mật hay mật khẩu tài khoản thử', async () => {
      const biMat = cacGiaTriBiMat();
      const fileLo: string[] = [];
      for (const f of cacFile) {
        const duong = path.join(goc, f);
        if (!fs.existsSync(duong) || fs.statSync(duong).size > 5_000_000) continue;
        const noiDung = fs.readFileSync(duong, 'utf8');
        if (noiDung.includes(DAU_KHOA_BI_MAT) || biMat.some((v) => noiDung.includes(v))) fileLo.push(f);
      }
      expect(fileLo, 'Các file đang chứa bí mật').toEqual([]);
    });
  });

  test('L2 · App trên trình duyệt không chứa khóa bí mật của Supabase', async ({ request }) => {
    // Tải trang chủ và mọi file code (.js, .wasm) mà trình duyệt sẽ tải, rồi tìm khóa bí mật trong đó.
    const trangChu = await (await request.get(`${DIA_CHI_APP}/`)).text();
    const diaChi = new Set<string>();
    for (const m of trangChu.matchAll(/(?:src|href)="([^"]+\.(?:js|wasm))"/g)) diaChi.add(new URL(m[1], DIA_CHI_APP + '/').href);
    for (const js of [...diaChi].filter((u) => u.endsWith('.js'))) {
      const noiDung = await (await request.get(js)).text();
      for (const m of noiDung.matchAll(/["'`]([^"'`\s]+\.wasm)["'`]/g)) diaChi.add(new URL(m[1], js).href);
    }
    expect(diaChi.size, 'Phải tìm thấy file code của app').toBeGreaterThan(0);

    const biMat = cacGiaTriBiMat();
    for (const u of diaChi) {
      await test.step(`Kiểm tra ${new URL(u).pathname}`, async () => {
        const noiDung = (await (await request.get(u)).body()).toString('latin1');
        expect(noiDung.includes(DAU_KHOA_BI_MAT), 'Có khóa bí mật Supabase trong app').toBe(false);
        expect(noiDung.includes('service_role'), 'Có chữ service_role trong app').toBe(false);
        for (const v of biMat) expect(noiDung.includes(v), 'Có giá trị bí mật trong app').toBe(false);
      });
    }
  });

  test('L3 · Đăng nhập và dùng app: không in mật khẩu hay mã đăng nhập ra Console', async ({ browser }) => {
    const page = await moAppChuaDangNhap(browser);
    const dongConsole: string[] = [];
    page.on('console', (m) => dongConsole.push(m.text()));
    await goDangNhap(page, TAI_KHOAN.lan.email, matKhau('lan'));
    await expect(page).toHaveURL(/\/trang-chu$/);
    await page.getByRole('link', { name: 'Khách hàng' }).click();
    await page.getByRole('link', { name: 'Deal', exact: true }).click();

    const phien = await page.evaluate(() => localStorage.getItem('crm-session') || '');
    const maDangNhap = phien ? JSON.parse(phien).access_token : '';
    const toanBo = dongConsole.join('\n');
    expect(toanBo.includes(matKhau('lan')), 'Mật khẩu bị in ra Console').toBe(false);
    if (maDangNhap) expect(toanBo.includes(maDangNhap), 'Mã đăng nhập bị in ra Console').toBe(false);
  });
});
