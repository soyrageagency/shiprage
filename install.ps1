# Installs the shiprage scan engine from this repository's GitHub releases.
#   irm https://raw.githubusercontent.com/soyrageagency/shiprage/main/install.ps1 | iex
# Options (environment): $env:SHIPRAGE_VERSION = "v0.1.0"; $env:SHIPRAGE_DIR = "$env:LOCALAPPDATA\shiprage\bin"
$ErrorActionPreference = "Stop"

$repo = "soyrageagency/shiprage"
$version = if ($env:SHIPRAGE_VERSION) { $env:SHIPRAGE_VERSION } else { "latest" }
$dir = if ($env:SHIPRAGE_DIR) { $env:SHIPRAGE_DIR } else { Join-Path $env:LOCALAPPDATA "shiprage\bin" }

$arch = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "aarch64" } else { "x86_64" }
$asset = "shiprage-$arch-pc-windows-msvc.zip"
$base = if ($version -eq "latest") { "https://github.com/$repo/releases/latest/download" } else { "https://github.com/$repo/releases/download/$version" }

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("shiprage-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "Downloading $asset..."
    Invoke-WebRequest "$base/$asset" -OutFile (Join-Path $tmp $asset) -UseBasicParsing
    Invoke-WebRequest "$base/$asset.sha256" -OutFile (Join-Path $tmp "$asset.sha256") -UseBasicParsing

    $expected = ((Get-Content (Join-Path $tmp "$asset.sha256") -Raw).Trim() -split '\s+')[0].ToLower()
    $actual = (Get-FileHash (Join-Path $tmp $asset) -Algorithm SHA256).Hash.ToLower()
    if ($expected -ne $actual) { throw "Checksum mismatch for $asset. Aborting." }

    Expand-Archive (Join-Path $tmp $asset) -DestinationPath $tmp -Force
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    Copy-Item (Join-Path $tmp "shiprage.exe") (Join-Path $dir "shiprage.exe") -Force

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if (-not ($userPath -split ";" | Where-Object { $_ -eq $dir })) {
        [Environment]::SetEnvironmentVariable("Path", "$userPath;$dir", "User")
        Write-Host "Added $dir to your user PATH. Open a new terminal to use it."
    }
    & (Join-Path $dir "shiprage.exe") --version
}
finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
