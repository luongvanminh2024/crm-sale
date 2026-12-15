// BƯỚC DỌN DẸP (chạy sau cùng, kể cả khi có test hỏng)
// Xóa mọi khách thử ("TEST-...") cùng deal và hoạt động của chúng,
// xóa 3 khách do test import tạo ra, và mở khóa tài khoản Tuấn nếu lỡ còn bị khóa.
// Dữ liệu mẫu (10 khách) được giữ nguyên.
import { test as teardown } from '@playwright/test';
import { donDuLieuThu, moKhoa } from '../tro-giup/supabase';

teardown('Dọn dẹp: xóa dữ liệu thử, mở khóa tài khoản', async () => {
  await moKhoa('tuan@congty.vn');
  await donDuLieuThu();
});
