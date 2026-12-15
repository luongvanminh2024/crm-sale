// Gọi thẳng vào Supabase (không qua giao diện). Dùng cho 3 việc:
//   1. Đăng nhập sẵn các tài khoản thử ở bước chuẩn bị.
//   2. Kiểm tra sâu phân quyền (test C13): thử "lách" giao diện để lấy dữ liệu của người khác.
//   3. Dọn dữ liệu thử sau khi chạy xong.
// Chỉ dùng key công khai (publishable), giống hệt app trên trình duyệt. Không dùng khóa bí mật.
import * as fs from 'fs';
import { layBatBuoc } from './cau-hinh';
import { Ai, TAI_KHOAN, filePhien, matKhau } from './tai-khoan';

export const supabaseUrl = () => layBatBuoc('SUPABASE_URL').replace(/\/$/, '');
const khoaCongKhai = () => layBatBuoc('SUPABASE_PUBLISHABLE_KEY');

/** Phiên đăng nhập, cùng dạng app lưu trong trình duyệt (mục "crm-session"). */
export type Phien = { access_token: string; refresh_token: string; expires_at: number };

/** Đăng nhập bằng email + mật khẩu, trả về phiên. */
export async function dangNhapApi(email: string, mk: string): Promise<{ status: number; phien?: Phien }> {
  const res = await fetch(`${supabaseUrl()}/auth/v1/token?grant_type=password`, {
    method: 'POST',
    headers: { apikey: khoaCongKhai(), 'Content-Type': 'application/json' },
    body: JSON.stringify({ email, password: mk }),
  });
  if (!res.ok) return { status: res.status };
  const j = await res.json();
  return {
    status: res.status,
    phien: { access_token: j.access_token, refresh_token: j.refresh_token, expires_at: Date.now() / 1000 + j.expires_in },
  };
}

export async function dangNhapTaiKhoan(ai: Ai): Promise<Phien> {
  const r = await dangNhapApi(TAI_KHOAN[ai].email, matKhau(ai));
  if (!r.phien) throw new Error(`Không đăng nhập được ${TAI_KHOAN[ai].email} (mã ${r.status}). Kiểm tra mật khẩu.`);
  return r.phien;
}

/** Lấy mã truy cập của một tài khoản từ phiên đã lưu ở bước chuẩn bị. */
export function maTruyCap(ai: Ai): string {
  const s = JSON.parse(fs.readFileSync(filePhien(ai), 'utf8'));
  const phien = JSON.parse(s.origins[0].localStorage.find((x: any) => x.name === 'crm-session').value);
  return phien.access_token;
}

/**
 * Gọi bảng dữ liệu của Supabase. `ai` = tài khoản đang gọi, hoặc null = người chưa đăng nhập.
 * Trả về mã kết quả (200, 401, 403...) và dữ liệu.
 */
export async function goiBang(
  ai: Ai | null,
  method: 'GET' | 'POST' | 'PATCH' | 'DELETE',
  duongDan: string,
  body?: unknown,
): Promise<{ status: number; data: any }> {
  const headers: Record<string, string> = {
    apikey: khoaCongKhai(),
    'Content-Type': 'application/json',
    Prefer: 'return=representation',
  };
  if (ai) headers.Authorization = `Bearer ${maTruyCap(ai)}`;
  const res = await fetch(`${supabaseUrl()}/rest/v1/${duongDan}`, {
    method,
    headers,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const text = await res.text();
  let data: any = text;
  try {
    data = text ? JSON.parse(text) : null;
  } catch {
    /* không phải JSON */
  }
  return { status: res.status, data };
}

/** Mã nhân viên (id trong bảng profiles) theo email. Gọi bằng quyền admin. */
export async function maNhanVien(email: string): Promise<number> {
  const r = await goiBang('admin', 'GET', `profiles?select=id&email=eq.${encodeURIComponent(email)}`);
  return r.data[0].id;
}

/** Tìm khách theo số điện thoại (bằng quyền admin). */
export async function timKhachTheoSdt(sdt: string): Promise<any | undefined> {
  const r = await goiBang('admin', 'GET', `customers?select=*&phone=eq.${sdt}`);
  return r.data[0];
}

/** Số điện thoại của các dòng "hợp lệ" trong file Excel ví dụ (test J4 nhập vào, cần xóa sau). */
export const SDT_FILE_VI_DU = ['0905555401', '0285551402', '0255555406'];

/** Xóa mọi khách thử: tên bắt đầu bằng "TEST-" và các khách do test import tạo ra. */
export async function donDuLieuThu(): Promise<void> {
  await goiBang('admin', 'DELETE', 'customers?name=like.TEST-*');
  await goiBang('admin', 'DELETE', `customers?phone=in.(${SDT_FILE_VI_DU.join(',')})`);
}

/** Mở khóa lại tài khoản (phòng khi test khóa tài khoản bị dừng giữa chừng). */
export async function moKhoa(email: string): Promise<void> {
  await goiBang('admin', 'PATCH', `profiles?email=eq.${encodeURIComponent(email)}`, { active: true });
}

/**
 * Giả lập "deal này được tạo từ N ngày trước" (bằng quyền admin).
 * Lý do: muốn thấy deal "nằm im" thì deal phải cũ hơn 3 ngày, mà test không thể chờ 4 ngày thật.
 * Áp dụng cho mọi deal của một khách thử.
 */
export async function luiNgayTaoDeal(khachId: number, soNgayTruoc: number): Promise<void> {
  const d = new Date(Date.now() - soNgayTruoc * 86400_000);
  d.setUTCHours(5, 0, 0, 0); // 12 giờ trưa giờ Việt Nam, để ngày không bị lệch
  const r = await goiBang('admin', 'PATCH', `deals?customer_id=eq.${khachId}`, { created_at: d.toISOString() });
  if (r.status >= 300) throw new Error(`Không đổi được ngày tạo deal (mã ${r.status})`);
}
