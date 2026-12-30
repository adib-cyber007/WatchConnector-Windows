# Watch Connector for Windows

Pair a compatible Apple Watch with a Windows x64 PC over Bluetooth, then reconnect from the same Windows account. This experimental community build is for personal, noncommercial testing. It is independent of Apple.

**[Download the Windows ZIP](https://github.com/adib-cyber007/WatchConnector-Windows/releases/latest/download/WatchConnector-Windows-v1.0.0-x64.zip)** · [Release and SHA-256](https://github.com/adib-cyber007/WatchConnector-Windows/releases/latest) · [Setup and test report](SETUP.md) · [Bluetooth recovery](RECOVERY.md) · [Build from source](BUILD.md)

If a friend sent you the release ZIP, you already have the app. GitHub's green **Code → Download ZIP** gives you source code only.

## Before you start

- Use an x64 Windows PC with administrator access, internet for activation and a compatible USB Bluetooth radio. A built-in laptop radio can use USB internally. The Watch itself connects wirelessly.
- Have a built-in keyboard and trackpad or wired input ready. **Bluetooth devices on the selected radio will disconnect** during a session. Do not attempt this on a PC that relies on a Bluetooth medical or accessibility device.
- Use your own Watch in its initial pairing screen. If already paired, read [Before changing an existing pair](SETUP.md#before-changing-an-existing-pair) first. Unpairing can erase data. The Windows app cannot remove Activation Lock.
- The reference system used an Apple Watch SE (2nd generation), watchOS 26.6.1 and Realtek RTL8852B. Other combinations may fail. No Android phone or iPhone is required for this Windows experiment on an already eligible Watch.

## First connection

1. Download the release ZIP and verify it against the release's SHA256SUMS.txt. Extract the **entire** ZIP into a new local folder. Keep the app and tools folders together.
2. Run **1 - Check PC.cmd**. It checks the bundled files, Microsoft WinUSB signature, and eligible radios without changing drivers. If it reports missing runtime files, see [Recovery](RECOVERY.md).
3. Close Bluetooth utilities and save work. Run **2 - Start Watch Connector.cmd** as your normal user. Choose your radio if prompted, type **START**, then approve the expected Windows PowerShell administrator prompt. Leave the console open.
4. In **My Watch → All Watches**, select the same adapter. Choose **Find a Watch**, select your Watch and enter the six digits shown on its display. Choose **Send code**.
5. Let activation and synchronization complete. Choose **Finish setup** only when the actual watch face is visible. If it still shows setup, use **Continue setup** or **My watch still shows setup** as appropriate.
6. Choose **Connect** if needed. Verify the correct model and a live battery reading. Disconnect, close the app and wait for restoration before closing the console. Reopen with the same launcher and check that your saved Watch reconnects.

The launcher requests elevation only for temporary Bluetooth driver management. The portable build is unsigned. Verify the source and checksum, and stop if a prompt is unexpected. Do not disable Windows security. See [SETUP.md](SETUP.md) for the full walkthrough and [RECOVERY.md](RECOVERY.md) if Bluetooth does not return.

## Limits

This release focuses on Windows pairing and reconnect. It does not provide Apple Account or App Store sign-in, Bark, Android mirroring, independent hotspot notifications or watch-face artwork. It does not replace all iPhone functions. Do not rely on it for emergency or medical use. Pairing data stays with the Windows user who created it. Never share the contents of `%LOCALAPPDATA%\watch-companion`.

## Credit

Based on [LordixDemon/apple_watch_connector](https://github.com/LordixDemon/apple_watch_connector/tree/0fe72baf3747be9831a9a5b3cba6e5d0e7ddd376). This is a Windows-focused distribution with additional Realtek support, launch checks and recovery guidance. [PolyForm Noncommercial 1.0.0](LICENSE) and [third-party notices](NOTICE.md) apply.

Required Notice: Copyright (c) 2025-2026 LordixDemon (https://github.com/LordixDemon/apple_watch_connector)
