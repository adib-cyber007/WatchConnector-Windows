# Build and verify the Windows edition

End users should use the release ZIP. This source snapshot intentionally targets Windows x64. The Linux-named host and transport libraries contain shared code used on Windows.

## Tools

- Windows x64, Git and Visual Studio with Desktop development with C++, MSVC x64, CMake and a Windows SDK. Run `flutter doctor -v` to check the Windows toolchain.
- Flutter stable (reference 3.47.4), Python 3 (available as `python`), stable Rust with the MSVC target (reference 1.99.1), and a full JDK with javac, jar and jlink (reference Temurin 21). Set JAVA_HOME to that JDK. The included Gradle 9.3.1 wrapper uses the two portable Java modules only.
- Allow disk space and internet access on first build for Flutter, Cargo and Gradle dependencies. No Apple developer account, Android SDK or phone is required to compile this edition.

## From the repository root in PowerShell

```powershell
rustup target add x86_64-pc-windows-msvc
Push-Location apple-watch-companion
flutter pub get --enforce-lockfile
Pop-Location
python tools/build.py windows
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools\start.ps1 -Check
```

Output is in `apple-watch-companion\build\windows\x64\runner\Release`. CMake stages the DLL, USB broker, portable protocol JARs, Java image and firmware. Run the numbered launchers from the repository root. For packaging, build from a neutral path and avoid embedding local profile paths in binaries. For a distributable build, use a separate public-dependency cache under a neutral path as well. The vendored libusb C compiler can embed its source path even when Rust path remapping is enabled. Set the following before building on a clean machine.

```powershell
$env:CARGO_HOME = "C:\src\WatchCargoCache"
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE\.cargo=registry --remap-path-prefix=$env:USERPROFILE\.rustup=toolchain"
```

## Tests without switching Bluetooth

```powershell
python -B tools/test_windows_build.py
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools\test_windows_controller.ps1
cargo test --locked -p watch-core-ffi -p watch-transport-linux --lib
Push-Location apple-watch-companion
flutter test --no-pub --no-test-assets test/desktop_connection_test.dart
Pop-Location
```

## Release

Run `python tools/package_windows.py` after a successful build. It packages only runtime artifacts, notices, release documentation and launcher files into `build\dist`. Keep the source archive separate. Test a new extraction in a folder with spaces with both numbered launchers, cancel before the driver switch for a dry run, and compare the release checksum before distributing. The bootstrap command uses a per-process execution policy. No persistent execution-policy change is needed.
