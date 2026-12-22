## What’s new in 2.2.2

- **Vertical taskbar support** (issue #35). When the taskbar is docked on the left or right edge, the widget now shows each device in its own row (icon above the percentage), stacked just above the clock. Clicking it opens the device menu beside the taskbar.
- **Show offline devices on the taskbar** (issue #37). A new Settings option. It is on by default, so nothing changes unless you turn it off. When it is off, asleep or disconnected (gray) devices disappear from the taskbar but stay in the device list.
- **Delux M800 Pro** on its 2.4 GHz receiver (`248A:5B2F`). Contributed by @Avik3-hub in #36.

## Verification

- Microsoft Defender: custom file scan (ScanType 3) after SignatureUpdate — **no threats found** in the final `WirelessBattery-Setup.exe` or portable `WirelessBattery.exe`.
- **Wireless Battery - Setup:** [VirusTotal report](https://www.virustotal.com/gui/file/SETUP_SHA) — SETUP_VT
- **Wireless Battery - Portable:** [VirusTotal report](https://www.virustotal.com/gui/file/PORTABLE_SHA) — PORTABLE_VT
- **SHA-256 (from `SHA256.txt`):**
  - Setup `WirelessBattery-Setup.exe`: `SETUP_SHA`
  - Portable `WirelessBattery.exe`: `PORTABLE_SHA`
- Exact SHA-256 values are also included in `SHA256.txt` attached to this release.

The installer is not yet code-signed. Microsoft Defender reports the files clean, but SmartScreen may still show an unknown-publisher warning until signing and reputation are established. VirusTotal flags a few engines with generic heuristic labels; no named Trojan or malware-family label is reported for these files.
