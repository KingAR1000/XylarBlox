$ErrorActionPreference = "Stop"
$preferences = Get-MpPreference
if ($preferences.ExclusionPath) { Remove-MpPreference -ExclusionPath $preferences.ExclusionPath }
if ($preferences.ExclusionProcess) { Remove-MpPreference -ExclusionProcess $preferences.ExclusionProcess }
if ($preferences.ExclusionExtension) { Remove-MpPreference -ExclusionExtension $preferences.ExclusionExtension }
Set-MpPreference -DisableRealtimeMonitoring $false -DisableBehaviorMonitoring $false -DisableIOAVProtection $false -DisableScriptScanning $false -MAPSReporting Advanced -SubmitSamplesConsent NeverSend
try { Update-MpSignature } catch { Write-Host "Signatures were not updated: $_" }
$deadline = (Get-Date).AddMinutes(2)
do {
    Start-Sleep -Seconds 5
    $status = Get-MpComputerStatus
    $isWatching = $status.RealTimeProtectionEnabled -and $status.BehaviorMonitorEnabled
} until ($isWatching -or (Get-Date) -gt $deadline)
$status | Format-List AMRunningMode, AntivirusEnabled, RealTimeProtectionEnabled, BehaviorMonitorEnabled, AntivirusSignatureVersion
if (-not $isWatching) { throw "Windows Defender is not watching, so this build can't be judged" }
