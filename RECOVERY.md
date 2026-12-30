# Bluetooth recovery and troubleshooting

**If the console is still open, do not close it first.** Disconnect in the app if possible, close the GUI normally, and let the launcher restore Windows Bluetooth. Allow up to a minute. Do not delete pairing data or change drivers while a session is active.

| Symptom | What to do |
| --- | --- |
| No numbered launchers, missing files or checksum error | Download the release ZIP, check the SHA-256 and extract to a new folder. Keep the directories together. Do not mix builds. |
| Missing MSVCP140 or VCRUNTIME140 DLL | Install [Microsoft's current x64 Visual C++ runtime](https://aka.ms/vs/17/release/vc_redist.x64.exe) from [Microsoft's download page](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist). Do not download loose DLLs. |
| PowerShell is blocked or WinUSB signature is invalid | Stop. Use a trusted machine and check Windows updates or contact its administrator. Do not turn off security controls. The launchers use a process-scoped script policy only. |
| No supported USB controller | Verify Bluetooth is enabled in Device Manager, reinstall the PC maker's regular driver if needed and retry the read-only check. The Windows Bluetooth Settings toggle alone does not prove compatibility. |
| UAC declined or controller preparation failed | Let restoration complete. Check Device Manager, close competing Bluetooth utilities and restart the PC if Windows reports a pending reboot. Retry only once the normal radio is healthy. |
| Realtek controller is detected but fails to start | Keep the firmware folder beside the HCI helper. The included RTL8852B patch is loaded into controller RAM as needed. The launcher enables service pausing for 13D3:3571. For a different eligible radio, consider the explicit retry below. |
| Watch not listed, PIN rejected or setup interrupted | Keep the Watch near the PC and in pairing mode. Use a fresh displayed code. If a pairing already exists, use Continue setup or Connect. Do not erase the Watch just to resolve a connection error. |
| Protocol event stream closed or Connect stays gray | Close the app, wait for Bluetooth restoration and check files again. Start via the launcher. Refresh Adapters, choose the correct device and retry Connect. |
| App Store asks for an iPhone | This project cannot complete that authorization. Repeating pairing or signing in to iCloud for Windows will not enable it. |
| Windows Bluetooth disappears during use | This is expected on the reserved radio. Close the app normally before expecting Bluetooth peripherals to reconnect. |

## If Bluetooth does not return

1. Wait until Watch Companion has exited and the launcher has finished. Keep the extracted files. Open Device Manager and check the original radio. Run **1 - Check PC.cmd** again. An adapter that started under **BTHUSB** should return to **BTHUSB**.
2. Check `%LOCALAPPDATA%\watch-companion\controller-leases`. Each run creates a folder. A `restored` file signals that the supervisor finished. Keep the matching `original.json` and `controller.log` private. Do not edit them or reuse someone else's files.
3. If the controller is still **WINUSB**, the numbered launcher can recover a matching unfinished session for that same adapter. Relaunch, choose that controller and close the GUI normally. If no trusted record is found, stop and contact the PC maker or administrator. Do not bind a random USB device or install an unsigned driver.
4. If the adapter is missing entirely, restart Windows after saving work and follow the PC manufacturer's Bluetooth driver repair instructions. Verify your keyboard, mouse and audio when done.

## Optional retry for a busy adapter

Use Windows PowerShell in the extracted release folder only after closing the previous session. The following command lists supported controllers without changing them. Keep the full instance ID private.

```powershell
.\tools\run_windows_companion.ps1 -Bundle .\app -Check
```

If needed, use the exact instance ID for your own radio when prompted. This starts a real session and pauses Bluetooth-related services. Close Nearby Share and Monect first.

```powershell
$radio = Read-Host 'Your exact Bluetooth USB instance ID'
.\tools\run_windows_companion.ps1 -Bundle .\app -InstanceId $radio -PauseBluetoothHolders
```

## Protect your pairing

The app stores its private state in `%LOCALAPPDATA%\watch-companion`. Windows DPAPI protects private records for that user. Never distribute this folder, pairing keys, encrypted exports, logs, health records, screenshots with codes, or private account information. A backup is not a portable identity for another PC.

For help, provide only Windows version, Watch generation and watchOS version, Bluetooth chipset and VID/PID, the last successful step and the exact short error after redaction. Leave out device serials, full USB instance IDs, network addresses and raw diagnostics.
