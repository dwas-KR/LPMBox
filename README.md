# LPMBox
[![Releases](https://img.shields.io/badge/version-4.1.3-blue)](https://github.com/dwas-KR/LPMBox/releases) [![License: GPLv3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE) [![Sponsor on GitHub](https://img.shields.io/badge/Sponsor-GitHub-EA4AAA?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/dwas-KR) [![Donate on Ko-fi](https://img.shields.io/badge/Donate-Ko--fi-FF5E5B?logo=kofi&logoColor=white)](https://ko-fi.com/dwas_kr) [![Join YouTube Membership](https://img.shields.io/badge/Join-YouTube%20Membership-FF0000?logo=youtube&logoColor=white)](https://www.youtube.com/channel/UCe3U-W3fIYyIi4SZGK4zI8Q/join) 

**LPMBox** is an open-source Windows utility for firmware and device-management workflows on selected **Lenovo MediaTek tablets**.

🌐 Languages & LPMBOX Error List and Solutions

- English (en) / 한국어 (ko) / Русский (ru)
- 日本語 (jp) / 繁體中文 (CN/TW) / Tiếng Việt (vi)
- Ελληνικά (el) / हिन्दी (hi) / ქართული (ka)
- Nederlands (nl) / العربية (ar) / Español (es)

[Download releases](https://github.com/dwas-KR/LPMBox/releases) · [Report an issue](https://github.com/dwas-KR/LPMBox/issues) · [Video guide](https://youtu.be/M3hUF-AVJbM)

## Features

- **ROM installation:** PRC (China) ↔ ROW (Global) firmware workflows; a clean installation erases user data.
- **ROW updates:** Firmware update workflows for supported device and version combinations.
- **Flashing safeguards:** Model, firmware, LK-image integrity and partition/slot checks.
- **Device tools:** ADB, Fastboot, MediaTek PreLoader and SP Flash Tool integration.
- **Desktop UI:** Multiple languages, operation history, logs and settings.

## Device families

| PRC (China) | ROW (Global) | Family |
| --- | --- | --- |
| TB375FC | TB373FU | Xiaoxin Pad Pro 2025 |
| TB335FC | TB336FU | Xiaoxin Pad 2025 |

> **Compatibility is version-specific.** Listing a device does not guarantee that every ROM, region conversion or LK patch is supported. The application may block unverified configurations.

## Getting started

1. Download the Windows ZIP from the [latest LPMBOX release](https://github.com/dwas-KR/LPMBox/releases/latest) and extract it.
2. Enable USB debugging on your tablet.
   - Open **Settings**, scroll to the bottom of the left sidebar, and select **About tablet** (or **Device information**).
   - Scroll down on the right and quickly tap **Software version** 10 times. A message such as **You're already a developer** confirms that Developer options are enabled.
   - Select **General settings** in the left sidebar. Scroll down on the right, open **Developer options**, and turn on **USB debugging**.
3. Install and open [Lenovo Software Fix](https://support.lenovo.com/us/en/downloads/ds101291), then download the official firmware. Search for `TB373FU` if your tablet is a `TB375FC`, or `TB336FU` if it's a `TB335FC`.
4. When Software Fix displays `Resource is unzipping...`, force it to close.
5. Extract the firmware archive downloaded by Software Fix. If prompted, choose to overwrite the existing files.
6. Launch LPMBOX.
7. Connect the tablet to your PC and return to the tablet's home screen. When the USB debugging prompt appears, check **Always allow from this computer** and tap **Allow**.
8. Select **ROM Installation** in the LPMBOX sidebar.
9. Select the `image` folder inside the extracted firmware folder.
10. Click **Next** to start **PRC ↔ ROW Installation**, then select the country code for the country where you live.
11. **Leave the PC, tablet, and USB cable undisturbed until the installation finishes.**
12. Once LPMBOX reports that the installation was successful, your tablet is ready to use.

> **Warning:** Firmware flashing can erase data, prevent a device from booting or affect warranty coverage. Back up important data first. Do not disconnect the device during an active operation.

## Build from source

**Requirements:** Windows 10/11 (x64), Rust (see [rust-toolchain.toml](rust-toolchain.toml)), Visual Studio C++ Build Tools and the Windows SDK.

```powershell
cargo build --release --locked -p lpmbox-gui
```

Output: `target/release/lpmbox.exe`

## Help

Setup and troubleshooting guides: [한국어](https://dwas.tistory.com/19) · [English](https://dwas.tistory.com/20) · [日本語](https://dwas.tistory.com/23) · [Русский](https://dwas.tistory.com/25) · [繁體中文](https://dwas.tistory.com/27)

## License
[![GPLv3](https://www.gnu.org/graphics/gplv3-127x51.png)](https://www.gnu.org/licenses/gpl-3.0)

LPMBox's original source code is licensed under the **[GNU General Public License v3.0 (GPL-3.0-only)](LICENSE)**.

Third-party code and assets retain their original licenses. See [Third-party licenses and notices](THIRD_PARTY_LICENSES/README.md) for attribution and historical license information. The project's GPLv3 declaration does not override third-party rights or grant permission to redistribute firmware-derived LK images and manufacturer imagery.

## Credits

Developed and maintained by **[돠스 (dwas)](https://www.youtube.com/@dwas_KR)**. LPMBox is independent of LTBox and Lenovo; the acknowledgments below do not imply affiliation or endorsement.

Thanks to the following projects and contributors for sharing research, tools, information and technical guidance that helped shape LPMBox.

- **[LTBox](https://github.com/miner7222/LTBox)**
- **[TB375FC-LK-patch](https://github.com/ifg/TB375FC-LK-patch)**
- **[hitin911](https://xdaforums.com/m/hitin911.12861404/)**
- **[mistq](https://cafe.naver.com/f-e/cafes/27738104/articles/705314?boardtype=L&menuid=611&referrerAllArticles=false)**
- **[Le_Maxime](https://4pda.to/forum/index.php?showuser=2610359)**
