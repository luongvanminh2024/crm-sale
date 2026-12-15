// Cấu hình chung cho bộ test. Thường không cần sửa file này.
// Muốn thử trên máy mình (thay vì trang thật trên Vercel), đặt biến BASE_URL, ví dụ:
//   $env:BASE_URL="http://127.0.0.1:8080"; npx playwright test
import { defineConfig, devices } from '@playwright/test';
import { DIA_CHI_APP } from './tro-giup/cau-hinh';


export default defineConfig({
  // Các file test nằm trong thư mục cac-test/
  testDir: './cac-test',

  // Chạy lần lượt từng test một (không chạy song song),
  // vì các test dùng chung một kho dữ liệu Supabase và để dễ theo dõi khi xem.
  workers: 1,
  fullyParallel: false,

  // Mỗi test được tối đa 90 giây; mỗi lần "chờ thấy chữ trên màn hình" tối đa 15 giây.
  timeout: 90_000,
  expect: { timeout: 15_000 },

  // Trên GitHub (CI) nếu một test hỏng thì thử lại 1 lần, để loại trừ lỗi mạng chập chờn.
  retries: process.env.CI ? 1 : 0,

  // Báo cáo: in danh sách ra màn hình + tạo trang báo cáo HTML trong thư mục bao-cao/
  reporter: [['list'], ['html', { outputFolder: 'bao-cao', open: 'never' }]],
  outputDir: 'ket-qua-tam',

  use: {
    baseURL: DIA_CHI_APP,
    locale: 'vi-VN',
    timezoneId: 'Asia/Ho_Chi_Minh',
    // Khi test hỏng: giữ ảnh chụp màn hình, video và "trace" (bản ghi từng bước) để xem lại.
    screenshot: 'only-on-failure',
    video: 'retain-on-failure',
    trace: 'retain-on-failure',
  },

  projects: [
    // Bước 1: đăng nhập sẵn 4 tài khoản thử và dọn dữ liệu thử còn sót từ lần trước.
    { name: 'chuan-bi', testMatch: /00-chuan-bi\.setup\.ts/, teardown: 'don-dep' },
    // Bước cuối: xóa dữ liệu thử đã tạo, mở khóa tài khoản nếu lỡ còn bị khóa.
    { name: 'don-dep', testMatch: /99-don-dep\.teardown\.ts/ },
    // Các test chính, chạy trên Chrome màn hình máy tính.
    {
      name: 'kiem-thu',
      testMatch: /.*\.spec\.ts/,
      dependencies: ['chuan-bi'],
      use: {
        ...devices['Desktop Chrome'],
        viewport: { width: 1366, height: 800 },
        // Trên máy anh Minh: dùng Google Chrome đã cài sẵn trên máy, vì bản Chrome do Playwright
        // tải về không mở được cửa sổ trên Windows này (lỗi "side-by-side configuration").
        // Trên GitHub (CI): dùng trình duyệt Chromium của Playwright như bình thường.
        channel: process.env.CI ? undefined : 'chrome',
      },
    },
  ],
});
