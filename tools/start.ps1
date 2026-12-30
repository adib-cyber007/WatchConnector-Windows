param([switch]$Check)
$ErrorActionPreference='Stop'
# Start-Process inherits PowerShell 7's module path; Windows PowerShell must load its own modules.
if($PSVersionTable.PSVersion.Major -lt 6){
    $env:PSModulePath=@((Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'WindowsPowerShell\Modules'),(Join-Path $env:ProgramFiles 'WindowsPowerShell\Modules'),(Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\Modules')) -join ';'
}
$root=Split-Path -Parent $PSScriptRoot
$bundle=Join-Path $root 'app'
if(!(Test-Path -LiteralPath $bundle)){ $bundle=Join-Path $root 'apple-watch-companion\build\windows\x64\runner\Release' }
if(![Environment]::Is64BitOperatingSystem -or $env:PROCESSOR_ARCHITECTURE -ne 'AMD64'){
    throw 'This package needs Windows x64 and 64-bit PowerShell.'
}
$files=@('apple_watch_companion.exe','watch_core_ffi.dll','watch-windows-hci.exe','flutter_windows.dll','data\app.so','data\icudtl.dat','data\flutter_assets\AssetManifest.bin','protocol\watch-windows-protocol.jar','protocol\protocol-manifest.json','jre\bin\java.exe','firmware\rtl8852bu_fw.bin')
foreach($file in $files){
    if(!(Test-Path -LiteralPath (Join-Path $bundle $file) -PathType Leaf)){throw "Missing $file. Extract the complete release ZIP or build the source."}
}
$firmware=Join-Path $bundle 'firmware\rtl8852bu_fw.bin'
if((Get-FileHash -LiteralPath $firmware -Algorithm SHA256).Hash -ne 'CAB2BE475F16080A8AC79F054F39B4BAC1F95495B04A60A65D2986B9708F50FD'){
    throw 'Unexpected firmware checksum. Extract a clean release.'
}
$manifest=Get-Content -LiteralPath (Join-Path $bundle 'protocol\protocol-manifest.json') -Raw | ConvertFrom-Json
$jars=@(Get-ChildItem -LiteralPath (Join-Path $bundle 'protocol') -Filter '*.jar' -File)
if($jars.Count -ne @($manifest.artifacts.psobject.Properties).Count){throw 'Unexpected protocol file count. Use a fresh folder.'}
foreach($jar in $jars){
    if((Get-FileHash -LiteralPath $jar.FullName).Hash -ne $manifest.artifacts.($jar.Name)){throw 'Protocol checksum mismatch. Use a fresh folder.'}
}
Write-Host 'Windows x64, runtime files, Realtek firmware and protocol checks passed.'
foreach($dll in @('VCRUNTIME140.dll','MSVCP140.dll','VCRUNTIME140_1.dll')){
    if(!(Test-Path -LiteralPath (Join-Path $env:WINDIR "System32\$dll"))){throw 'Install the Microsoft Visual C++ x64 runtime from the link in README.md.'}
}
$launcher=Join-Path $PSScriptRoot 'run_windows_companion.ps1'
$candidates=@(& $launcher -Bundle $bundle -Check)
Write-Host 'Eligible adapters (discovery does not verify pairing support):'
$candidates | Select-Object Name,Status,Service,WinUsbSignature,@{n='Hardware';e={$_.InstanceId.Split('\')[1]}} | Format-Table -AutoSize
if($Check){Write-Host 'Read-only check complete. No driver changes.';return}
if(Get-Process -Name apple_watch_companion,watch-windows-hci -ErrorAction SilentlyContinue){throw 'An existing Watch session is running. Close it normally and wait for restoration.'}
. (Join-Path $PSScriptRoot 'windows_controller.ps1')
$controller=Select-WatchController
if($controller.Service -eq 'WINUSB'){
    $record=Resolve-WatchControllerRecovery -InstanceId $controller.InstanceId -Service WINUSB -LeasesRoot (Join-Path $env:LOCALAPPDATA 'watch-companion\controller-leases')
    if(!$record.restore){throw 'WinUSB is active without a saved Bluetooth driver. See RECOVERY.md.'}
}
$pauseHolders=$controller.InstanceId -like 'USB\VID_13D3&PID_3571\*'
Write-Host 'This temporarily reserves the selected Bluetooth radio and disconnects its peripherals.'
Write-Host 'Use wired or built-in controls. Close the app normally and wait for restoration.'
if($pauseHolders){Write-Host 'Realtek 13D3:3571 will temporarily pause Bluetooth, Monect and ROG services. Close Nearby Share and Monect first.'}
if((Read-Host 'Type START to proceed, or press Enter to cancel') -ne 'START'){return}
& $launcher -InstanceId $controller.InstanceId -Bundle $bundle -PauseBluetoothHolders:$pauseHolders
