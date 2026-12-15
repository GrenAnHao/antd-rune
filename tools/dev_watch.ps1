param(
    [string]$Component = "spin",
    [string]$Demo = "",
    [string]$OfficialDemo = "",
    [switch]$Dark,
    [switch]$Compact,
    [switch]$Knobs,
    [switch]$KnobsOpen,
    [switch]$NoWeb,
    [int]$WebPort = 4173,
    [string]$Size = ""
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $RepoRoot

function Get-CargoTargetDir {
    $metaJson = cargo metadata --no-deps --format-version 1 2>$null
    if ($LASTEXITCODE -eq 0 -and $metaJson) {
        $meta = $metaJson | ConvertFrom-Json
        if ($meta.target_directory) {
            return $meta.target_directory
        }
    }
    if ($env:CARGO_TARGET_DIR) {
        return $env:CARGO_TARGET_DIR
    }
    return (Join-Path $RepoRoot "target")
}

function Test-LocalPortOpen {
    param([int]$Port)
    $client = New-Object System.Net.Sockets.TcpClient
    try {
        $iar = $client.BeginConnect("127.0.0.1", $Port, $null, $null)
        $ok = $iar.AsyncWaitHandle.WaitOne(150, $false)
        if ($ok -and $client.Connected) {
            $client.EndConnect($iar) | Out-Null
            return $true
        }
        return $false
    } catch {
        return $false
    } finally {
        $client.Dispose()
    }
}

function Stop-OwnedProcess {
    param([System.Diagnostics.Process]$Proc)
    if ($null -ne $Proc) {
        try {
            if (-not $Proc.HasExited) {
                $Proc.Kill()
                $Proc.WaitForExit(2000) | Out-Null
            }
        } catch {
        }
    }
}

$runeProc = $null
$webProc = $null
$watchers = @()
$subs = @()

try {
    $targetDir = Get-CargoTargetDir
    $srcExe = Join-Path $targetDir "test-quick\antd-gallery.exe"
    $shadowDir = Join-Path $targetDir "test-quick\dev-live"
    New-Item -ItemType Directory -Force -Path $shadowDir | Out-Null

    if ([string]::IsNullOrWhiteSpace($OfficialDemo)) {
        if ($Component -eq "spin") {
            $OfficialDemo = "spin/nested"
        } else {
            $OfficialDemo = "$Component/basic"
        }
    }

    if (-not $NoWeb) {
        if (-not (Test-LocalPortOpen -Port $WebPort)) {
            $distDir = Join-Path $RepoRoot "tools\parity\web\dist"
            if (-not (Test-Path $distDir)) {
                throw "Prebuilt web harness not found at $distDir"
            }
            $webArgs = @("run", "--project", "tools/parity", "python", "-m", "http.server", "$WebPort", "--bind", "127.0.0.1", "--directory", $distDir)
            $webProc = Start-Process -FilePath "uv" -ArgumentList $webArgs -WorkingDirectory $RepoRoot -WindowStyle Hidden -PassThru
            $deadline = (Get-Date).AddSeconds(6)
            while ((Get-Date) -lt $deadline -and -not (Test-LocalPortOpen -Port $WebPort)) {
                Start-Sleep -Milliseconds 100
            }
        }
        $webUrl = "http://127.0.0.1:$WebPort/?demo=$OfficialDemo"
        if ($Dark) { $webUrl = "$webUrl&theme=dark" }
        if ($Compact) { $webUrl = "$webUrl&compact=1" }
        Write-Host "[dev-watch] Official antd@6.7.3 Web harness ready -> $webUrl" -ForegroundColor Cyan
    }

    $script:gen = 0
    $buildArgs = @("build", "--profile", "test-quick", "--bin", "antd-gallery")
    if ($Knobs -or $KnobsOpen) {
        $buildArgs += @("--features", "dev-knobs")
    }

    function Invoke-BuildAndRestart {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        Write-Host "[dev-watch] Building antd-gallery (profile=test-quick)..." -ForegroundColor Yellow
        & cargo @buildArgs
        $rc = $LASTEXITCODE
        $sw.Stop()
        if ($rc -ne 0) {
            Write-Host "[dev-watch] Build FAILED ($($sw.Elapsed.TotalSeconds.ToString('0.0'))s) — keeping previous live window open." -ForegroundColor Red
            return
        }
        if (-not (Test-Path $srcExe)) {
            Write-Host "[dev-watch] Missing binary: $srcExe" -ForegroundColor Red
            return
        }

        $script:gen++
        $shadowExe = Join-Path $shadowDir ("antd-gallery-$($script:gen).exe")
        Copy-Item -Path $srcExe -Destination $shadowExe -Force

        $appArgs = @()
        if (-not [string]::IsNullOrWhiteSpace($Demo)) {
            $effSize = if ([string]::IsNullOrWhiteSpace($Size)) { "760x600" } else { $Size }
            $appArgs += @("--scene", "isolate", "--size", $effSize, "--", "--demo", $Demo)
        } else {
            if (-not [string]::IsNullOrWhiteSpace($Size)) {
                $appArgs += @("--size", $Size)
            }
            $appArgs += @("--", "--component", $Component)
        }
        if ($Dark) { $appArgs += "--dark" }
        if ($Compact) { $appArgs += "--compact" }
        if ($KnobsOpen) { $appArgs += "--knobs" }

        $prev = $script:runeProc
        $script:runeProc = Start-Process -FilePath $shadowExe -ArgumentList $appArgs -WorkingDirectory $RepoRoot -PassThru
        Start-Sleep -Milliseconds 250
        Stop-OwnedProcess -Proc $prev

        Get-ChildItem -Path $shadowDir -Filter "antd-gallery-*.exe" -ErrorAction SilentlyContinue | Where-Object {
            $_.FullName -ne $shadowExe
        } | ForEach-Object {
            Remove-Item $_.FullName -Force -ErrorAction SilentlyContinue
        }

        $knobsHint = if ($Knobs -or $KnobsOpen) { " | Knobs: Ctrl+Alt+Shift+K" } else { "" }
        Write-Host "[dev-watch] Relaunched gen=$($script:gen) pid=$($script:runeProc.Id) in $($sw.Elapsed.TotalSeconds.ToString('0.0'))s$knobsHint" -ForegroundColor Green
    }

    Invoke-BuildAndRestart

    $sync = [hashtable]::Synchronized(@{
        Dirty = $false
        LastChange = Get-Date
    })
    $watchPaths = @()
    $crateSrcDirs = Get-ChildItem -Path (Join-Path $RepoRoot "crates") -Directory -ErrorAction SilentlyContinue |
        ForEach-Object { Join-Path $_.FullName "src" } |
        Where-Object { Test-Path $_ }
    if ($crateSrcDirs) {
        $watchPaths += $crateSrcDirs
    }
    $watchPaths += (Join-Path $RepoRoot "examples\antd-gallery\src")
    foreach ($wp in $watchPaths) {
        if (-not (Test-Path $wp)) { continue }
        $fsw = New-Object System.IO.FileSystemWatcher
        $fsw.Path = $wp
        $fsw.Filter = "*.rs"
        $fsw.IncludeSubdirectories = $true
        $fsw.NotifyFilter = [System.IO.NotifyFilters]::LastWrite -bor [System.IO.NotifyFilters]::FileName
        $fsw.EnableRaisingEvents = $true
        $watchers += $fsw
        foreach ($evName in @("Changed", "Created", "Renamed", "Deleted")) {
            $subs += Register-ObjectEvent -InputObject $fsw -EventName $evName -MessageData $sync -Action {
                $Event.MessageData.Dirty = $true
                $Event.MessageData.LastChange = Get-Date
            }
        }
    }

    Write-Host "[dev-watch] Watching crates\*\src & examples\antd-gallery\src (*.rs). Save any file to reload; Ctrl+C to stop." -ForegroundColor Cyan
    while ($true) {
        Start-Sleep -Milliseconds 150
        if ($sync.Dirty) {
            $idleMs = ((Get-Date) - $sync.LastChange).TotalMilliseconds
            if ($idleMs -ge 350) {
                $sync.Dirty = $false
                Invoke-BuildAndRestart
            }
        }
    }
} finally {
    foreach ($sub in $subs) {
        try { Unregister-Event -SubscriptionId $sub.Id -ErrorAction SilentlyContinue } catch {}
    }
    foreach ($w in $watchers) {
        try { $w.Dispose() } catch {}
    }
    Stop-OwnedProcess -Proc $runeProc
    Stop-OwnedProcess -Proc $webProc
    Pop-Location
}
