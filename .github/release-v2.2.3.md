## What’s new in 2.2.3

2.2.2 was never published; everything prepared for it is included here.

- **Widget and games** (issue #42). The widget could disappear from a second monitor while a game had the focus. It now keeps its place when Windows does not answer where the clock is, and comes back to the front if something covers it.
- **Vertical taskbar support** (issue #35). When the taskbar is docked on the left or right edge, each device gets its own row, stacked just above the clock.
- **Show offline devices on the taskbar** (issue #37). A new Settings option, on by default. Turn it off to keep asleep or disconnected (gray) devices only in the device list.
- **Better “Add wireless device”.** The guided setup now compares two captures, by @ShreyasP10 in #43. It also no longer mistakes a report’s ID for a battery level (issue #44); profiles saved with that mistake are ignored.
- **New devices.** Delux M800 Pro on its 2.4 GHz receiver (@Avik3-hub, #36), SteelSeries Apex Pro TKL Wireless 2024 and Aerox 9 Wireless WOW Edition (@Kirom, #41).
- **New setup.** The installer is rewritten in Rust and replaces Inno Setup. It is smaller, needs no administrator rights, takes over an existing installation and brings the previous version back if an update fails.

**Updating:** use **Check for updates** in 2.2.1 as usual, or run the new Setup. Settings are kept.

## Verification

- Microsoft Defender: custom file scan (ScanType 3) after SignatureUpdate — **no threats found** in the final Setup, app or portable ZIP.
- **Wireless Battery - Setup:** [VirusTotal report](https://www.virustotal.com/gui/file/5a61411115bd59b683a14fd70ab0d3c22e62dc8c38dce9fec2a9eeb4393fa234) — 1/70, Microsoft clean
- **Wireless Battery - Portable:** [VirusTotal report](https://www.virustotal.com/gui/file/44ac707724b5b5d853edd6f51cd19ff919ac180ee107911b4d6b4732e44a960a) — 2/69, Microsoft clean
- **SHA-256 (from `SHA256.txt`):**
  - Setup `WirelessBattery-Setup.exe`: `5a61411115bd59b683a14fd70ab0d3c22e62dc8c38dce9fec2a9eeb4393fa234`
  - Portable `WirelessBattery.exe`: `44ac707724b5b5d853edd6f51cd19ff919ac180ee107911b4d6b4732e44a960a`

The installer is not code-signed, so SmartScreen may show an unknown-publisher warning.
