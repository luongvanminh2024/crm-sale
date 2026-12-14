# Chạy app CRM Sale trên máy. Mở PowerShell trong thư mục này rồi gõ:  .\chay-app.ps1
# Khi thấy dòng "Serving at http://127.0.0.1:8080" thì mở địa chỉ đó trong trình duyệt.
# Ổ D gần đầy nên file tạm khi biên dịch được để ở ổ C.
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$env:CARGO_TARGET_DIR = "$env:USERPROFILE\crm-sale-build"
Set-Location $PSScriptRoot
dx serve --platform web --port 8080 --open true
