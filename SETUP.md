# Windows pairing and test report

Release v1.0.0 · Windows x64 · 30 December 2026

## Before changing an existing pair

If the Watch is already connected to this PC, use the same Windows account and **Connect**. There is no need to erase it, re-enter the code, or share a pairing file. This build uses the same state directory as the original Windows companion. Keep a private backup before changing versions. Only one saved pairing is supported by this desktop backend.

If the Watch belongs to an existing iPhone setup, pause. The app cannot import that relationship. Back up the data you need and follow [Apple's unpairing instructions](https://support.apple.com/en-us/108372) only if you intend to erase it. Erasing directly on the Watch can leave Activation Lock enabled. If the Watch asks for an owner's Apple Account, stop and have that owner resolve it with Apple. Do not put credentials into this test build, a support post or a shared file. [Apple's setup guide](https://support.apple.com/en-us/109015) explains the official workflow.

## Prepare the computer

1. Use Windows 11 x64 with permission to manage the Bluetooth controller. This is the recommended environment. Support for every Windows version, chipset or managed PC is unverified. No USB cable to the Watch, Android app, ADB, paid developer account or Apple developer certificate is needed.
2. Save the release ZIP and SHA256SUMS.txt in the same folder. Open PowerShell there and run the two read-only commands below. Compare the full 64-character hash with the value supplied by the sender or on the trusted release page. A checksum detects changes. It does not identify an unknown publisher.

```powershell
Get-FileHash -Algorithm SHA256 .\WatchConnector-Windows-v1.0.0-x64.zip
Get-Content .\SHA256SUMS.txt
```

3. Use **Extract All**. Avoid running inside a ZIP, an existing installation or a network share. A short local path such as `C:\WatchConnector` works. Open the folder that contains the numbered launchers. No Flutter, Java SDK, Python or Rust installation is required for the prebuilt package.
4. Run **1 - Check PC.cmd**. An eligible controller is connected by USB and exposes the Bluetooth USB class. Look for **OK**, **BTHUSB** and a **Valid** WinUSB signature. These checks cannot guarantee a working radio. A pre-existing **WINUSB** binding requires attention before first use. See [RECOVERY.md](RECOVERY.md).
5. Close Nearby Share, Monect and other Bluetooth utilities normally. Move any essential audio, keyboard or mouse off the selected Bluetooth adapter. The launcher may pause Bluetooth services, Monect and ROG Live Service on the reference adapter. Other Bluetooth radios can also be affected by a service pause.

## Pair for the first time

1. Charge the Watch and keep it awake near the computer. At the Watch setup screen, choose language and region if offered. Enter manual pairing using the information button if needed. Do not add it in Windows Bluetooth Settings.
2. Run **2 - Start Watch Connector.cmd** as your regular user. Select the desired radio if more than one is listed. Pressing Enter instead of typing **START** cancels before the administrator prompt. Windows may ask for elevation for the included PowerShell controller supervisor. Do not run the whole application as administrator.
3. Leave the launcher open. It temporarily gives the selected controller to the included helper through Microsoft's WinUSB driver. The normal Windows Bluetooth icon may disappear. Starting the EXE directly skips the controller setup.
4. Open **All Watches** on the **My Watch** screen. If needed, select **Refresh Adapters** and the matching USB radio. Choose **Find a Watch**, then the correct nearby Watch. Depending on the screen you may see **Pair Apple Watch**. Use the code from the physical Watch only when requested. Choose **Send code**. Do not send the PIN to anyone.
5. Keep the PC online and awake through Bluetooth bonding, activation and synchronization. A six-digit PIN or Bluetooth link alone is not evidence of a completed setup. Stop if the app requires owner credentials. Preserve any saved pairing and consult the recovery guide if interrupted.
6. If the normal face appears on the Watch and **Finish setup** is offered, choose it and confirm. Setup disconnects by design. If the Watch still shows setup, use **Continue setup** or **My watch still shows setup → Resume synchronization**. Do not force confirmation or repeatedly erase the Watch.
7. Choose **Connect** if necessary. Verify **Connected** under the right model and a battery reading that matches the Watch. A stale cached card alone is inconclusive.

## Disconnect and verify reconnect

Select **Disconnect**, wait for the session to stop, close the GUI normally, and keep the console open until the supervisor finishes. Check that Windows Bluetooth works again. Reopen the numbered launcher under the same Windows account. The saved pair should resume automatically or through **All Watches → Connect**. Confirm live telemetry again. If a verification fails, record the stage and follow [RECOVERY.md](RECOVERY.md).

## Evidence and limitations

| Check | Result |
| --- | --- |
| Original development setup | The owner paired and activated an SE 2, 40 mm (Watch6,12) on watchOS 26.6.1 build 23U95 using Windows. Later saved-pair connections and normal Bluetooth restoration were observed. |
| Reference adapter | Realtek RTL8852B, USB VID 13D3 and PID 3571, bundled firmware and temporary service pause. The helper also includes handling for 0BDA:4853 and 0BDA:B00E. These were not tested in this release run. |
| Separate Windows edition | Built from a clean source selection. The read-only check found the reference radio and validated the runtime files. Controller selection and recovery behavior were tested with fixtures. |
| Automated checks | 10 Python packaging tests, 45 Rust library tests and 23 Flutter desktop tests passed. The Flutter test harness reported a missing path-provider plugin during a cache read. The tests still passed. |
| Not verified | Fresh pairing with this exact portable ZIP, a second computer, different radios, every Watch feature, or Apple account services. There was no new reset or pairing of the owner's Watch for packaging. |

The experimental Android and Apple Account work is excluded. A previous phone-only test authenticated the Watch but did not deliver Android notifications. This package is for Windows sessions. Do not update watchOS solely to test compatibility.
