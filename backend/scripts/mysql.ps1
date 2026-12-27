# Menjalankan MySQL portabel tanpa admin, Docker, atau service Windows.
#   powershell -ExecutionPolicy Bypass -File scripts/mysql.ps1          menyalakan
#   powershell -ExecutionPolicy Bypass -File scripts/mysql.ps1 stop     mematikan
# Sudah punya MySQL 8 sendiri? Lewati skrip ini dan isi DATABASE_URL di .env.
param([ValidateSet('start', 'stop')][string]$Action = 'start')

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$version = '8.4.10'
$root = Join-Path $env:LOCALAPPDATA 'connected-data'
$server = Join-Path $root 'mysql'
$data = Join-Path $root 'data'
$envFile = Join-Path $PSScriptRoot '..\.env'
$rootFile = Join-Path $root 'root-password.txt'

function Test-Port {
    $client = New-Object Net.Sockets.TcpClient
    try { $client.Connect('127.0.0.1', 3306); $true } catch { $false } finally { $client.Dispose() }
}

function New-Password {
    $bytes = New-Object byte[] 24
    $random = [Security.Cryptography.RandomNumberGenerator]::Create()
    $random.GetBytes($bytes)
    $random.Dispose()
    -join ($bytes | ForEach-Object { $_.ToString('x2') })
}

if ($Action -eq 'stop') {
    if (-not (Test-Path $rootFile)) { throw 'MySQL dari skrip ini belum pernah dipasang.' }
    $env:MYSQL_PWD = Get-Content $rootFile
    & (Join-Path $server 'bin\mysqladmin.exe') --host=127.0.0.1 --user=root shutdown
    $env:MYSQL_PWD = $null
    if ($LASTEXITCODE -ne 0) { throw 'MySQL tidak bisa dimatikan.' }
    Write-Output 'MySQL dimatikan.'
    return
}

if (Test-Port) {
    Write-Output 'Sudah ada MySQL yang jalan di port 3306.'
    return
}

if (-not (Test-Path (Join-Path $server 'bin\mysqld.exe'))) {
    Write-Output "Mengunduh MySQL $version (sekitar 250 MB)..."
    New-Item -ItemType Directory -Force $root | Out-Null
    $zip = Join-Path $root 'mysql.zip'
    Invoke-WebRequest "https://cdn.mysql.com/Downloads/MySQL-8.4/mysql-$version-winx64.zip" -OutFile $zip -UseBasicParsing
    Expand-Archive $zip $root
    Remove-Item $zip
    $exe = Join-Path $root "mysql-$version-winx64\bin\mysqld.exe"
    if ((Get-AuthenticodeSignature $exe).Status -ne 'Valid') { throw 'Tanda tangan file MySQL tidak valid.' }
    Rename-Item (Join-Path $root "mysql-$version-winx64") 'mysql'
}

$arguments = "--no-defaults --basedir=`"$server`" --datadir=`"$data`" --port=3306 --bind-address=127.0.0.1 --mysqlx=OFF"
$setup = $null
if (-not (Test-Path $data)) {
    if (Test-Path $envFile) { throw 'File .env sudah ada, tapi data MySQL belum. Pindahkan .env dulu supaya tidak tertimpa.' }
    Write-Output 'Menyiapkan database pertama kali...'
    & (Join-Path $server 'bin\mysqld.exe') --no-defaults "--basedir=$server" "--datadir=$data" --initialize-insecure
    if ($LASTEXITCODE -ne 0) { throw 'Gagal menyiapkan folder data MySQL.' }

    $rootPassword = New-Password
    $appPassword = New-Password
    $setup = Join-Path $root 'setup.sql'
    @(
        "ALTER USER 'root'@'localhost' IDENTIFIED BY '$rootPassword';",
        'CREATE DATABASE connected_data CHARACTER SET utf8mb4;',
        "CREATE USER 'connected_data'@'localhost' IDENTIFIED BY '$appPassword';",
        "GRANT ALL ON connected_data.* TO 'connected_data'@'localhost';"
    ) | Set-Content $setup -Encoding Ascii
    Set-Content $rootFile $rootPassword -Encoding Ascii
    Set-Content $envFile "DATABASE_URL=mysql://connected_data:$appPassword@127.0.0.1:3306/connected_data" -Encoding Ascii
    $arguments += " --init-file=`"$setup`""
}

Start-Process (Join-Path $server 'bin\mysqld.exe') $arguments -WindowStyle Hidden
for ($i = 0; $i -lt 60 -and -not (Test-Port); $i++) { Start-Sleep -Milliseconds 500 }
if ($setup) { Remove-Item $setup }
if (-not (Test-Port)) { throw "MySQL tidak menyala. Cek file .err di $data." }
Write-Output 'MySQL siap di 127.0.0.1:3306.'
