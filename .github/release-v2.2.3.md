## What’s new in 2.2.3

2.2.2 was never published; everything prepared for it is included here.

- **Widget and games** (issue #42). The widget could disappear from a second monitor while a game had the focus. It now keeps its place when Windows does not answer where the clock is, and comes back to the front if something covers it.
- **Vertical taskbar support** (issue #35). When the taskbar is docked on the left or right edge, each device gets its own row, stacked just above the clock.
- **Show offline devices on the taskbar** (issue #37). A new Settings option, on by default. Turn it off to keep asleep or disconnected (gray) devices only in the device list.
- **Safer updates.** The app no longer downloads or starts an installer by itself. **Check for updates** opens the official download page on GitHub in your browser.
- **Better “Add wireless device”.** The guided setup now compares two captures, by @ShreyasP10 in #43. It also no longer mistakes a report’s ID for a battery level (issue #44); profiles saved with that mistake are ignored.
- **New devices.** Delux M800 Pro on its 2.4 GHz receiver (@Avik3-hub, #36), SteelSeries Apex Pro TKL Wireless 2024 and Aerox 9 Wireless WOW Edition (@Kirom, #41).

**Updating:** use **Check for updates** in 2.2.1 as usual, or run the new Setup. Settings are kept.

## Verification

- Microsoft Defender: DEFENDER_RESULT
- **Wireless Battery - Setup:** [VirusTotal report](https://www.virustotal.com/gui/file/SETUP_SHA) — SETUP_VT
- **Wireless Battery - Portable:** [VirusTotal report](https://www.virustotal.com/gui/file/PORTABLE_SHA) — PORTABLE_VT
- **SHA-256 (from `SHA256.txt`):**
  - Setup `WirelessBattery-Setup.exe`: `SETUP_SHA`
  - Portable `WirelessBattery.exe`: `PORTABLE_SHA`

The installer is not code-signed, so SmartScreen may show an unknown-publisher warning.
