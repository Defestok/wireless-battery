## What’s new in 2.2.3

2.2.2 was never published; everything prepared for it is included here.

- **Widget and games** (issue #42). The widget could disappear from a second monitor while a game had the focus. It now keeps its place when Windows does not answer where the clock is, and comes back to the front if something covers it.
- **Vertical taskbar support** (issue #35). When the taskbar is docked on the left or right edge, each device gets its own row, stacked just above the clock.
- **Show offline devices on the taskbar** (issue #37). A new Settings option, on by default. Turn it off to keep asleep or disconnected (gray) devices only in the device list.
- **Better “Add wireless device”.** The guided setup now compares two captures, by @ShreyasP10 in #43. It also no longer mistakes a report’s ID for a battery level (issue #44); profiles saved with that mistake are ignored.
- **New devices.** Delux M800 Pro on its 2.4 GHz receiver (@Avik3-hub, #36), SteelSeries Apex Pro TKL Wireless 2024 and Aerox 9 Wireless WOW Edition (@Kirom, #41).

**Updating:** use **Check for updates** in 2.2.1 as usual, or run the new Setup. Settings are kept.

## Verification

- Microsoft Defender: custom file scan (ScanType 3) after SignatureUpdate — **no threats found** in the final Setup, app or portable ZIP.
- **Wireless Battery - Setup:** [VirusTotal report](https://www.virustotal.com/gui/file/76bc95f2d16bef0afaa44783bf4bdc4c31412fda6d2115d08b41fa7028bba8e7) — 4/69 on 2026-12-22, including the machine-learning label `Trojan:Win32/Wacatac.B!ml` from Microsoft’s engine, which we consider a false positive; see the link for the current result
- **Wireless Battery - Portable:** [VirusTotal report](https://www.virustotal.com/gui/file/2bcd418593ad84d63d2cb20224473b8b52f326329ffc18bfb734e099d9134e9b) — 2/69, Microsoft clean
- **SHA-256 (from `SHA256.txt`):**
  - Setup `WirelessBattery-Setup.exe`: `76bc95f2d16bef0afaa44783bf4bdc4c31412fda6d2115d08b41fa7028bba8e7`
  - Portable `WirelessBattery.exe`: `2bcd418593ad84d63d2cb20224473b8b52f326329ffc18bfb734e099d9134e9b`

The installer is not code-signed, so SmartScreen may show an unknown-publisher warning.
