# Tạo tài khoản thử (1 admin, 3 nhân viên) và thêm dữ liệu mẫu vào Supabase.
# Chạy SAU khi đã tạo bảng. Chạy từ thư mục gốc dự án:
#   powershell -ExecutionPolicy Bypass -File supabase\tao-tai-khoan-va-du-lieu-mau.ps1
#
# Đọc SUPABASE_URL và SUPABASE_SECRET_KEY từ .env.local. Không in key hay mật khẩu ra màn hình.
# Mật khẩu tài khoản thử được ghi thêm vào cuối .env.local (file này không lên Git).

$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$envFile = Join-Path (Get-Location) ".env.local"
if (-not (Test-Path $envFile)) { throw "Không thấy .env.local. Hãy chạy lệnh từ thư mục gốc dự án." }

$cfg = @{}
foreach ($line in [System.IO.File]::ReadAllLines($envFile)) {
  $l = $line.Trim()
  if ($l -eq "" -or $l.StartsWith("#") -or -not $l.Contains("=")) { continue }
  $i = $l.IndexOf("=")
  $v = $l.Substring($i + 1).Trim()
  $hash = $v.IndexOf(" #"); if ($hash -ge 0) { $v = $v.Substring(0, $hash).Trim() }
  $cfg[$l.Substring(0, $i).Trim()] = $v.Trim('"').Trim("'")
}
$url = $cfg["SUPABASE_URL"].TrimEnd("/")
$secret = $cfg["SUPABASE_SECRET_KEY"]
if (-not $url -or -not $secret) { throw "Thiếu SUPABASE_URL hoặc SUPABASE_SECRET_KEY trong .env.local" }
$headers = @{ "apikey" = $secret; "Authorization" = "Bearer $secret" }

function Invoke-Api($method, $path, $body) {
  [byte[]]$json = if ($null -ne $body) { [System.Text.Encoding]::UTF8.GetBytes(($body | ConvertTo-Json -Compress -Depth 5)) } else { $null }
  try {
    return Invoke-RestMethod -Method $method -Uri "$url$path" -Headers $headers -ContentType "application/json; charset=utf-8" -Body $json -UserAgent "crm-setup-script"
  } catch {
    $msg = $_.ErrorDetails.Message
    if (-not $msg -and $_.Exception.Response) {
      try { $msg = (New-Object System.IO.StreamReader($_.Exception.Response.GetResponseStream())).ReadToEnd() } catch {}
    }
    if (-not $msg) { $msg = $_.Exception.Message }
    throw ("Lỗi khi gọi $path : " + $msg.Replace($secret, "<key>"))
  }
}

function New-Password {
  $chars = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789".ToCharArray()
  $bytes = New-Object byte[] 16
  [System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
  return -join ($bytes | ForEach-Object { $chars[$_ % $chars.Length] })
}

$accounts = @(
  @{ key = "ADMIN"; name = "Minh"; email = "admin@congty.vn"; role = "admin" },
  @{ key = "LAN";   name = "Lan";  email = "lan@congty.vn";   role = "staff" },
  @{ key = "HUNG";  name = "Hùng"; email = "hung@congty.vn";  role = "staff" },
  @{ key = "TUAN";  name = "Tuấn"; email = "tuan@congty.vn";  role = "staff" }
)

$existing = Invoke-Api "GET" "/rest/v1/profiles?select=email" $null
$users = (Invoke-Api "GET" "/auth/v1/admin/users?per_page=1000" $null).users
$newLines = @()

foreach ($a in $accounts) {
  if ($existing | Where-Object { $_.email -eq $a.email }) {
    Write-Host "• Tài khoản $($a.email) đã có, giữ nguyên"
    continue
  }
  $pw = New-Password
  $body = @{ email = $a.email; password = $pw; email_confirm = $true; user_metadata = @{ full_name = $a.name } }
  $old = $users | Where-Object { $_.email -eq $a.email } | Select-Object -First 1
  if ($old) { $u = Invoke-Api "PUT" "/auth/v1/admin/users/$($old.id)" $body }
  else { $u = Invoke-Api "POST" "/auth/v1/admin/users" $body }
  Invoke-Api "POST" "/rest/v1/profiles" @{ user_id = $u.id; full_name = $a.name; email = $a.email; role = $a.role } | Out-Null
  $newLines += "TEST_PASSWORD_$($a.key)=$pw"
  Write-Host "✓ Đã tạo tài khoản $($a.email) ($($a.role))"
}

if ($newLines.Count -gt 0) {
  $text = "`n# Mật khẩu tài khoản thử (tạo tự động, chỉ nằm trên máy này)`n" + ($newLines -join "`n") + "`n"
  [System.IO.File]::AppendAllText($envFile, $text, (New-Object System.Text.UTF8Encoding $false))
  Write-Host "✓ Đã ghi mật khẩu tài khoản thử vào .env.local"
}

$r = Invoke-Api "POST" "/rest/v1/rpc/seed_sample_data" @{}
if ($r -eq "skipped") { Write-Host "• Đã có dữ liệu khách hàng, không thêm dữ liệu mẫu nữa" }
else { Write-Host "✓ Đã thêm dữ liệu mẫu" }
Write-Host "✓ Xong"
