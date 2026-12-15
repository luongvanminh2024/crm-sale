// BƯỚC CHUẨN BỊ (chạy trước mọi test khác)
//  1. Đăng nhập sẵn 4 tài khoản thử và lưu phiên vào thư mục .phien/
//     → các test sau mở app là đã đăng nhập, không phải gõ mật khẩu lại mỗi lần.
//     (Supabase giới hạn số lần đăng nhập trong 5 phút, nên làm sẵn một lần là an toàn nhất.)
//  2. Dọn dữ liệu thử còn sót từ lần chạy trước (khách có tên bắt đầu bằng "TEST-").
import { test as setup } from '@playwright/test';
import * as fs from 'fs';
import * as path from 'path';
import { DIA_CHI_APP } from '../tro-giup/cau-hinh';
import { Ai, filePhien } from '../tro-giup/tai-khoan';
import { dangNhapTaiKhoan, donDuLieuThu, moKhoa } from '../tro-giup/supabase';

setup('Chuẩn bị: đăng nhập sẵn 4 tài khoản thử, dọn dữ liệu thử cũ', async () => {
  const origin = new URL(DIA_CHI_APP).origin;
  for (const ai of ['admin', 'lan', 'hung', 'tuan'] as Ai[]) {
    await setup.step(`Đăng nhập sẵn tài khoản ${ai}`, async () => {
      const phien = await dangNhapTaiKhoan(ai);
      const file = filePhien(ai);
      fs.mkdirSync(path.dirname(file), { recursive: true });
      fs.writeFileSync(
        file,
        JSON.stringify({
          cookies: [],
          origins: [{ origin, localStorage: [{ name: 'crm-session', value: JSON.stringify(phien) }] }],
        }),
      );
    });
  }
  await setup.step('Dọn dữ liệu thử của lần chạy trước', async () => {
    await moKhoa('tuan@congty.vn');
    await donDuLieuThu();
  });
});
