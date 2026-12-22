param(
    [string]$Repo = "LurEyad/WIIZ",
    [string]$Tag = "",
    [string]$NotesAr = "تحسينات عامة وتحديثات المودات والأداء.",
    [string]$NotesEn = "General launcher improvements and latest mod updates.",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$PkgJson = Get-Content (Join-Path $Root "package.json") -Raw | ConvertFrom-Json
$Version = $PkgJson.version
if (-not $Tag) { $Tag = "v$Version" }

Write-Host "=== Wiiz Clean Release Builder ($Tag -> $Repo) ===" -ForegroundColor Cyan

# 1. Ensure DEFAULT_RELEASES_REPO points to $Repo
$UpdaterRs = Join-Path $Root "src-tauri\src\updater.rs"
$rsText = Get-Content $UpdaterRs -Raw -Encoding UTF8
$newRsText = [regex]::Replace(
    $rsText,
    'pub const DEFAULT_RELEASES_REPO: &str = "[^"]*";',
    "pub const DEFAULT_RELEASES_REPO: &str = `"$Repo`";"
)
if ($newRsText -ne $rsText) {
    Set-Content -Path $UpdaterRs -Value $newRsText -Encoding UTF8 -NoNewline
    Write-Host "  [OK] Configured updater repo -> $Repo" -ForegroundColor Green
}

# 2. Build portable Wiiz.exe (unless -SkipBuild)
if (-not $SkipBuild) {
    Push-Location $Root
    npx tauri build --no-bundle
    if ($LASTEXITCODE -ne 0) { Pop-Location; throw "Tauri build failed!" }
    Pop-Location
    New-Item -ItemType Directory -Force -Path (Join-Path $Root "release") | Out-Null
    Copy-Item (Join-Path $Root "src-tauri\target\release\Wiiz.exe") (Join-Path $Root "release\Wiiz.exe") -Force
}

$ExePath = Join-Path $Root "release\Wiiz.exe"
if (-not (Test-Path $ExePath)) { throw "Missing $ExePath!" }

# 3. Stage ONLY Wiiz.exe + catalog.json (clean, zero clutter!)
$Stage = Join-Path $Root "release-staging"
if (Test-Path $Stage) { Remove-Item $Stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $Stage | Out-Null

$BaseUrl = "https://github.com/$Repo/releases/download/$Tag"
$ExeFile = Get-Item $ExePath
$ExeSha = (Get-FileHash $ExePath -Algorithm SHA256).Hash.ToLowerInvariant()
Copy-Item $ExePath (Join-Path $Stage "Wiiz.exe") -Force

$Catalog = [ordered]@{
    schemaVersion = 1
    publishedAt   = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    launcher      = [ordered]@{
        version = $Version
        exeUrl  = "$BaseUrl/Wiiz.exe"
        sha256  = $ExeSha
        size    = [int64]$ExeFile.Length
        notesAr = $NotesAr
        notesEn = $NotesEn
    }
    mods          = [ordered]@{}
}

$CatalogPath = Join-Path $Stage "catalog.json"
$CatalogJson = ($Catalog | ConvertTo-Json -Depth 5) + "`n"
[System.IO.File]::WriteAllText($CatalogPath, $CatalogJson, (New-Object System.Text.UTF8Encoding($false)))

Write-Host "  [ASSET] Wiiz.exe      ($([math]::Round($ExeFile.Length / 1MB, 1)) MB)" -ForegroundColor Green
Write-Host "  [ASSET] catalog.json  (auto-update manifest)" -ForegroundColor Green
Write-Host "=== Clean Release Ready in: $Stage ===" -ForegroundColor Cyan
