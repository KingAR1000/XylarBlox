param([Parameter(Mandatory)][string]$Folder)
if (-not (Get-MpComputerStatus).RealTimeProtectionEnabled) { throw "Windows Defender stopped watching, so this build can't be judged" }
$scanner = Join-Path $env:ProgramFiles "Windows Defender\MpCmdRun.exe"
& $scanner -Scan -ScanType 3 -File (Resolve-Path $Folder).Path -DisableRemediation
$scanFoundSomething = $LASTEXITCODE -ne 0
$detections = @(Get-MpThreatDetection)
foreach ($detection in $detections) {
    $threat = Get-MpThreat -ThreatID $detection.ThreatID
    Write-Host "Detected $($threat.ThreatName): $($detection.Resources -join ', ')"
}
if ($scanFoundSomething -or $detections.Count -gt 0) {
    Write-Host "::error::Windows Defender objects to this build"
    exit 1
}
Write-Host "ok: Windows Defender has nothing against this build"
