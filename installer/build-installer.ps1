$ErrorActionPreference = "Stop"

$projectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $projectRoot

$isccCandidates = @(
    (Get-Command "ISCC.exe" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe",
    (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe")
)

$isccPath = $isccCandidates | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $isccPath) {
    throw "Inno Setup 6 (ISCC.exe) was not found."
}

$x64Bin = Join-Path $projectRoot "target\release\VietnameseForWindow.exe"
$x64TargetBin = Join-Path $projectRoot "target\x86_64-pc-windows-msvc\release\VietnameseForWindow.exe"
if (Test-Path $x64TargetBin) {
    $x64Bin = $x64TargetBin
}

if (-not (Test-Path $x64Bin)) {
    cargo build --release
}

New-Item -ItemType Directory -Force -Path (Join-Path $projectRoot "dist") | Out-Null

$issFile = Join-Path $projectRoot "installer\vietnamese-for-window.iss"
& $isccPath "/DMyArch=x64" "/DMyBinaryPath=$x64Bin" $issFile
if ($LASTEXITCODE -ne 0) {
    throw "ISCC failed for x64 with exit code $LASTEXITCODE"
}

$x86TargetBin = Join-Path $projectRoot "target\i686-pc-windows-msvc\release\VietnameseForWindow.exe"
if (Test-Path $x86TargetBin) {
    & $isccPath "/DMyArch=x86" "/DMyBinaryPath=$x86TargetBin" $issFile
    if ($LASTEXITCODE -ne 0) {
        throw "ISCC failed for x86 with exit code $LASTEXITCODE"
    }
}
