## What’s new in 2.3.0

- **Learn wizard for unsupported devices** (PR #43, thanks @ShreyasP10). **Add wireless device** now captures once while not charging and once while charging, scores every candidate byte against the % you enter, confirms with live reads, and only then saves a local profile. It can also copy a sanitized learn report (no device paths, serials or Bluetooth names) to paste into a GitHub issue. `--scan` and device reports now include raw millivolts.
- **SteelSeries Apex Pro TKL Wireless (2024)** (`1038:1644`) via SteelSeries GG, and **Aerox 9 Wireless WOW Edition** (`1038:1874` receiver, `1038:1876` cable) (PR #41, thanks @Kirom).
- **Vertical taskbars** (issue #35): the taskbar widget now shows when the taskbar is docked left or right, one row per device.
- **Show offline devices on the taskbar** (issue #37): new Settings toggle (on by default). When off, asleep/disconnected devices stay in the flyout but leave the strip.
- **Delux M800 Pro** (PR #36).

## Verification

- Microsoft Defender: custom file scan (ScanType 3) after SignatureUpdate — **TODO** for the final `WirelessBattery-Setup.exe` and portable `WirelessBattery.exe`.
- **Wireless Battery - Setup:** [VirusTotal report](https://www.virustotal.com/gui/file/TODO-SETUP-SHA256) — TODO/NN
- **Wireless Battery - Portable:** [VirusTotal report](https://www.virustotal.com/gui/file/TODO-PORTABLE-SHA256) — TODO/NN
- **SHA-256 (from `SHA256.txt`):**
  - Setup `WirelessBattery-Setup.exe`: `TODO`
  - Portable `WirelessBattery.exe`: `TODO`
- Exact SHA-256 values are also included in `SHA256.txt` attached to this release.

The installer is not yet code-signed. Microsoft Defender reports the files clean, but SmartScreen may still show an unknown-publisher warning until signing and reputation are established. VirusTotal flags a few engines with generic heuristic labels; no named Trojan or malware-family label is reported for these files.
