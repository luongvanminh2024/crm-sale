# Chạy app CRM Sale trên máy. Mở PowerShell trong thư mục này rồi gõ:  .\chay-app.ps1
# Khi thấy dòng "Serving at http://127.0.0.1:8080" thì mở địa chỉ đó trong trình duyệt.
# Ổ D gần đầy nên file tạm khi biên dịch được để ở ổ C.
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:CARGO_TARGET_DIR = "$env:USERPROFILE\crm-sale-build"
Set-Location $PSScriptRoot

# Lấy địa chỉ Supabase và khóa công khai (publishable) từ .env.local.
# Chỉ hai giá trị này được đưa vào app trên trình duyệt. Khóa bí mật và DATABASE_URL không bao giờ được đưa vào.
$allowed = @('SUPABASE_URL', 'SUPABASE_PUBLISHABLE_KEY')
if (Test-Path .env.local) {
    foreach ($line in Get-Content .env.local) {
        if ($line -match '^\s*([A-Z_]+)\s*=\s*(.*)\s*$' -and $allowed -contains $Matches[1]) {
            Set-Item -Path "env:$($Matches[1])" -Value $Matches[2].Trim('"')
        }
    }
}
if (-not $env:SUPABASE_URL -or -not $env:SUPABASE_PUBLISHABLE_KEY) {
    Write-Host "Thiếu SUPABASE_URL hoặc SUPABASE_PUBLISHABLE_KEY trong .env.local" -ForegroundColor Yellow
}

dx serve --platform web --port 8080 --open true
