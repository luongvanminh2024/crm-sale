// 4 tài khoản thử (tạo bằng script supabase/tao-tai-khoan-va-du-lieu-mau.ps1).
// Mật khẩu KHÔNG ghi ở đây: được đọc từ .env.local hoặc GitHub Secrets.
import * as path from 'path';
import { layBatBuoc } from './cau-hinh';

export type Ai = 'admin' | 'lan' | 'hung' | 'tuan';

export const TAI_KHOAN: Record<Ai, { email: string; ten: string; bienMatKhau: string }> = {
  admin: { email: 'admin@congty.vn', ten: 'Minh', bienMatKhau: 'TEST_PASSWORD_ADMIN' },
  lan: { email: 'lan@congty.vn', ten: 'Lan', bienMatKhau: 'TEST_PASSWORD_LAN' },
  hung: { email: 'hung@congty.vn', ten: 'Hùng', bienMatKhau: 'TEST_PASSWORD_HUNG' },
  tuan: { email: 'tuan@congty.vn', ten: 'Tuấn', bienMatKhau: 'TEST_PASSWORD_TUAN' },
};

export function matKhau(ai: Ai): string {
  return layBatBuoc(TAI_KHOAN[ai].bienMatKhau);
}

/** File lưu phiên đăng nhập sẵn của từng người (tạo ở bước chuẩn bị, không đưa lên Git). */
export function filePhien(ai: Ai): string {
  return path.resolve(__dirname, '..', '.phien', `${ai}.json`);
}

/**
 * Khách hàng mẫu của từng nhân viên (theo dữ liệu mẫu, xem test-plan.md mục 3.3).
 * Dùng để kiểm tra "ai thấy khách nào".
 */
export const KHACH_MAU: Record<'lan' | 'hung' | 'tuan', string[]> = {
  lan: ['Nguyễn Văn An', 'Trần Thị Bích', 'Cửa hàng Hoa Mai', 'Nhà hàng Bếp Quê'],
  hung: ['Công ty TNHH Minh Phát', 'Lê Quốc Bảo', 'Đỗ Minh Khang'],
  tuan: ['Công ty CP Sao Việt', 'Phạm Thu Hà', 'Võ Hoàng Yến'],
};
