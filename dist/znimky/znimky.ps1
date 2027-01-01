# Знімки гри на цьому комп'ютері: бере завдання з zavdannia.txt, запускає гру й складає знімки в теку znimky.
# Працює з окремою копією гри (hra) і окремою текою даних (dani): твоя гра й збереження лишаються недоторканими.
param([string]$Builds = (Join-Path $PSScriptRoot "../Builds"), [string]$Exe = "PopilIPrysiaha.exe", [switch]$Once, [switch]$NoUpdate)
$ErrorActionPreference = "Stop"
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
$here = $PSScriptRoot
$hra = Join-Path $here "hra"
$dani = Join-Path $here "dani"
$out = Join-Path $here "znimky"
$job = Join-Path $here "zavdannia.txt"
$done = Join-Path $here "hotovo.txt"
foreach ($d in $dani, $out) { New-Item -ItemType Directory -Force $d | Out-Null }
try {
    if (-not (Test-Path (Join-Path $hra $Exe))) {
        Write-Host "Роблю окрему копію гри для знімків (один раз, близько 1 ГБ)."
        New-Item -ItemType Directory -Force $hra | Out-Null
        Get-ChildItem $Builds | Where-Object { $_.Extension -ne ".zip" -and $_.Name -ne "mods" } | Copy-Item -Destination $hra -Recurse -Force
    }
    if (-not $NoUpdate) {
        powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $hra "onovyty.ps1") -Quiet
    }
} catch {
    Write-Host "Не вийшло підготувати копію гри: $_"
    if (-not $Once) { Read-Host "Натисни Enter, щоб закрити" | Out-Null }
    exit 1
}
Write-Host ""
Write-Host "Готово. Чекаю завдань від Claude. Вікно можна згорнути. Щоб зупинити, просто закрий його."
while ($true) {
    if (-not (Test-Path $job)) {
        if ($Once) { break }
        Start-Sleep -Seconds 1
        continue
    }
    Start-Sleep -Milliseconds 300
    $lines = @(Get-Content $job -Encoding UTF8 | Where-Object { $_.Trim() })
    Move-Item $job (Join-Path $here "ostannie.txt") -Force
    Remove-Item $done -ErrorAction SilentlyContinue
    Get-ChildItem $out -File | Remove-Item -Force
    # нова версія коду й таблиць, яку ще не випущено
    $new = Join-Path $here "nove"
    if (Test-Path $new) { Copy-Item (Join-Path $new "*") $hra -Recurse -Force; Remove-Item $new -Recurse -Force }
    $log = @()
    $n = 0
    foreach ($l in $lines) {
        # рядок: ЗМІННА=значення … назва. Нічого, крім назв перевірок гри, сценарій не виконує
        $w = @($l.Trim() -split "\s+")
        $name = $w[-1]
        $vars = @($w | Select-Object -SkipLast 1)
        if ($name -notmatch "^[a-z0-9_,]+$" -or @($vars | Where-Object { $_ -notmatch "^(LOOK|RES|SAFE|TEXT|HUES|Q|V|WORLD|ARMY|ARENA)=[A-Za-z0-9_,.x-]*$" }).Count) { $log += "ПРОПУЩЕНО: $l"; continue }
        $n++
        Write-Host "$(Get-Date -Format HH:mm:ss)  $l"
        $i = New-Object Diagnostics.ProcessStartInfo
        $i.FileName = Join-Path $hra $Exe
        $i.WorkingDirectory = $hra
        $i.UseShellExecute = $false
        $res = "1280x800"
        foreach ($v in $vars) { $k, $x = $v -split "=", 2; if ($k -eq "RES") { $res = $x } else { $i.EnvironmentVariables[$k] = $x } }
        $i.EnvironmentVariables["APPDATA"] = $dani
        $i.EnvironmentVariables["LOCALAPPDATA"] = $dani
        $i.EnvironmentVariables["XDG_DATA_HOME"] = $dani
        $i.EnvironmentVariables["SHOTS"] = $here
        $i.Arguments = "--audio-driver Dummy --windowed --resolution $res --log-file `"$out/log$n.txt`" -- --check=$name"
        $t = [Diagnostics.Stopwatch]::StartNew()
        $p = [Diagnostics.Process]::Start($i)
        if (-not $p.WaitForExit(300000)) { $p.Kill(); $log += "ЗУПИНЕНО через 5 хв: $l" }
        else { $log += "$l : код $($p.ExitCode), $([int]$t.Elapsed.TotalSeconds) с" }
        Get-ChildItem $here -File | Where-Object { $_.Extension -in ".jpg", ".png" } | Move-Item -Destination $out -Force
    }
    $log | Set-Content $done -Encoding UTF8
    $log | ForEach-Object { Write-Host "   $_" }
}
