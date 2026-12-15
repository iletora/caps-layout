$exe = Join-Path $PSScriptRoot "caps-layout.exe"
$mutex = New-Object System.Threading.Mutex($false, "Local\CapsLayoutKeepRunning")
$acquired = $false
try {
    try { $acquired = $mutex.WaitOne(0) } catch [System.Threading.AbandonedMutexException] { $acquired = $true }
    if (!$acquired) { return }
    while ($true) {
        try {
            $running = Get-Process -Name caps-layout -ErrorAction SilentlyContinue | Where-Object Path -EQ $exe | Select-Object -First 1
            if (!$running) { $running = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru -ErrorAction Stop }
            $running.WaitForExit()
        } catch {
            Write-Verbose $_
        }
        Start-Sleep -Seconds 2
    }
} finally {
    if ($acquired) { $mutex.ReleaseMutex() }
    $mutex.Dispose()
}
