// Đọc cấu hình cho bộ test: địa chỉ app, địa chỉ Supabase và mật khẩu tài khoản thử.
//
// - Trên máy anh Minh: tự đọc từ file .env.local ở thư mục gốc dự án.
// - Trên GitHub (CI): đọc từ "GitHub Secrets" (xem HUONG-DAN.md).
//
// QUAN TRỌNG: file này KHÔNG BAO GIỜ in mật khẩu hay key ra màn hình.
import * as fs from 'fs';
import * as path from 'path';

// Các tên được phép đọc từ .env.local. Khóa bí mật SUPABASE_SECRET_KEY chỉ được dùng
// trong test L2 để kiểm tra nó KHÔNG bị lộ trong app, không dùng để gọi Supabase.
const TEN_DUOC_DOC = [
  'SUPABASE_URL',
  'SUPABASE_PUBLISHABLE_KEY',
  'SUPABASE_SECRET_KEY',
  'TEST_PASSWORD_ADMIN',
  'TEST_PASSWORD_LAN',
  'TEST_PASSWORD_HUNG',
  'TEST_PASSWORD_TUAN',
];

function docEnvLocal(): Record<string, string> {
  const file = path.resolve(__dirname, '..', '..', '.env.local');
  const ketQua: Record<string, string> = {};
  if (!fs.existsSync(file)) return ketQua;
  for (const dong of fs.readFileSync(file, 'utf8').split(/\r?\n/)) {
    const m = dong.match(/^\s*([A-Z_]+)\s*=\s*(.*?)\s*$/);
    if (m && TEN_DUOC_DOC.includes(m[1])) {
      ketQua[m[1]] = m[2].replace(/\s+#.*$/, '').replace(/^["']|["']$/g, '');
    }
  }
  return ketQua;
}

const tuFile = docEnvLocal();

/** Lấy một giá trị: ưu tiên biến môi trường (GitHub), sau đó tới .env.local (máy anh Minh). */
export function lay(ten: string): string {
  return process.env[ten] || tuFile[ten] || '';
}

/** Lấy giá trị bắt buộc phải có; thiếu thì báo rõ cần khai báo ở đâu (không in giá trị). */
export function layBatBuoc(ten: string): string {
  const v = lay(ten);
  if (!v) {
    throw new Error(
      `Thiếu ${ten}. Trên máy: thêm dòng ${ten}=... vào .env.local. ` +
        `Trên GitHub: thêm vào Settings > Secrets and variables > Actions.`,
    );
  }
  return v;
}

/** Địa chỉ app cần kiểm thử. Mặc định là trang thật trên Vercel. */
export const DIA_CHI_APP = (process.env.BASE_URL || 'https://crm-sale-6cz8.vercel.app').replace(/\/$/, '');
