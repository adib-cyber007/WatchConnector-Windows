# License and attribution

Required Notice: Copyright (c) 2025-2026 LordixDemon (https://github.com/LordixDemon/apple_watch_connector)

This Windows distribution is based on [upstream revision 0fe72baf3747](https://github.com/LordixDemon/apple_watch_connector/tree/0fe72baf3747be9831a9a5b3cba6e5d0e7ddd376). Upstream publishes the [PolyForm Noncommercial License 1.0.0](https://github.com/LordixDemon/apple_watch_connector/blob/main/LICENSE), copied into LICENSE. Use this distribution for personal, noncommercial testing under those terms.

This edition adds RTL8852B controller handling, a launcher that checks dependencies, service restoration changes, portable packaging and end-user instructions. The original cross-platform tree and experimental local account, Wi-Fi, Android and sideloading work are outside this Windows package. The original bridge attribution is in apple-watch-bridge/NOTICE.

- Realtek's unmodified [rtl8852bu_fw.bin](https://kernel.googlesource.com/pub/scm/linux/kernel/git/firmware/linux-firmware/+/refs/heads/main/rtl_bt/rtl8852bu_fw.bin) is distributed under the Realtek terms in firmware/LICENCE.rtlwifi_firmware.txt, under app/firmware in the release. SHA-256 is CAB2BE475F16080A8AC79F054F39B4BAC1F95495B04A60A65D2986B9708F50FD.
- Java runtime notices are in app/jre/legal. Flutter and plugin notices are in app/data/flutter_assets/NOTICES.Z. The release includes further dependency notices under licenses. Dependencies retain their respective licenses.
- Apple, Apple Watch, iPhone and watchOS are trademarks of Apple Inc. Windows is a trademark of Microsoft. No endorsement or affiliation is implied.

The vendored libusb source is available in [libusb1-sys 0.7.0](https://crates.io/crates/libusb1-sys/0.7.0). See licenses/libusb-COPYING.txt. The build can be reproduced from the source tree using Cargo.lock. The bundled Java runtime comes from [Eclipse Temurin 21](https://adoptium.net/temurin/releases/?version=21). See app/jre/release and app/jre/legal for version and terms.
