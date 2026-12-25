# Оновлення «Попіл і Присяга»: завантажує лише ті розділи гри, що змінилися.
param([string]$From = "https://github.com/Geres/new-3d-game/releases/download/latest", [switch]$Quiet)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
$dir = $PSScriptRoot
$tmp = Join-Path $dir ".new"
function Finish([string]$t, [int]$code) {
    Write-Host $t
    if (-not $Quiet) { Read-Host "Натисни Enter, щоб закрити" | Out-Null }
    exit $code
}
function Fetch([string]$n, [string]$to) {
    if (Test-Path -LiteralPath $From) { Copy-Item -LiteralPath (Join-Path $From $n) -Destination $to -Force }
    else { Invoke-WebRequest -UseBasicParsing -Uri "$From/$n" -OutFile $to }
}
try {
    # гра могла ще не встигнути закритися
    for ($i = 0; $i -lt 20 -and (Get-Process PopilIPrysiaha -ErrorAction SilentlyContinue); $i++) { Start-Sleep -Milliseconds 500 }
    if (Get-Process PopilIPrysiaha -ErrorAction SilentlyContinue) { Finish "Спершу закрий гру." 2 }
    if (Test-Path $tmp) { Remove-Item $tmp -Recurse -Force }
    New-Item -ItemType Directory $tmp | Out-Null
    Fetch "parts.json" (Join-Path $tmp "parts.json")
    $m = [IO.File]::ReadAllText((Join-Path $tmp "parts.json")) | ConvertFrom-Json
    $had = Join-Path $dir "parts.txt"
    $have = @{}
    if (Test-Path $had) { Get-Content $had | ForEach-Object { $q = $_.Trim() -split " "; if ($q.Count -eq 2) { $have[$q[0]] = $q[1] } } }
    $need = @($m.parts | Where-Object { ($_.os -eq "" -or $_.os -eq "windows") -and $have[$_.n] -ne $_.h })
    if ($need.Count -eq 0) { Remove-Item $tmp -Recurse -Force; Finish "У тебе вже остання версія: $($m.ver)." 0 }
    $total = ($need | Measure-Object -Property s -Sum).Sum
    Write-Host ("Версія {0}. Завантажую {1:N1} МБ." -f $m.ver, ($total / 1MB))
    foreach ($p in $need) {
        Write-Host "  $($p.n)"
        $f = Join-Path $tmp $p.f
        Fetch $p.f $f
        if ((Get-Item $f).Length -ne $p.s) { throw "файл $($p.f) завантажено не повністю" }
    }
    foreach ($p in $need) {
        Expand-Archive -LiteralPath (Join-Path $tmp $p.f) -DestinationPath $dir -Force
        $have[$p.n] = $p.h
        $have.GetEnumerator() | ForEach-Object { "$($_.Key) $($_.Value)" } | Set-Content $had -Encoding Ascii
    }
    Remove-Item $tmp -Recurse -Force
    Finish "Готово. Версія $($m.ver). Можна запускати гру." 0
} catch {
    Finish "Не вдалося оновити гру: $_" 1
}
