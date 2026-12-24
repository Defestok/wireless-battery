## What’s new in 2.2.3

This update brings together everything built since 2.2.1: fixes for problems you reported, new devices, a better guided setup and a new installer. (2.2.2 was never published; its changes are all here.)

### Fixed

- **Widget disappearing while a game is active** (#42). On a second monitor the widget could vanish when a game had the focus. It now keeps its place when Windows does not answer where the clock is, and comes back to the front if the taskbar covers it. We could not reproduce this on the reporter’s exact setup, so please tell us in #42 if you still see it.
- **Wrong battery level after “Add wireless device”** (#44). The guided setup could mistake a report’s ID for the battery level. It no longer does, and profiles saved with that mistake are ignored. If your device disappears after the update, run **Add wireless device** again.

### New

- **Vertical taskbars** (#35). With the taskbar docked on the left or right edge, each device gets its own row, stacked just above the clock, with its own tooltip. Reordering by dragging on the strip works on horizontal taskbars only; the device list can always be reordered.
- **Show offline devices on the taskbar** (#37). A new option in Settings, on by default. Turn it off to keep sleeping or disconnected devices in the device list only.
- **Smarter “Add wireless device”** (@ShreyasP10, #43). The setup listens once while the device is not charging and once while it is, compares both with the level you enter, and checks the result with live readings before saving. It can also copy a learn report for a GitHub issue, without device paths, serial numbers or Bluetooth names.
- **Battery voltage in reports.** Device reports and `--scan` now include the raw millivolts for Logitech devices that provide them, which helps us correct wrong percentages.
- The new Settings option is translated into all 21 other languages. The new steps of the guided setup are in English for now.

### New devices

| Device | Connection | Notes |
|---|---|---|
| **Delux M800 Pro** | 2.4 GHz receiver (`248A:5B2F`) | Tested on hardware by @Avik3-hub (#36) |
| **SteelSeries Apex Pro TKL Wireless 2024** | 2.4 GHz, through SteelSeries GG (`1038:1644`) | Tested on hardware by @Kirom (#41) |
| **SteelSeries Aerox 9 Wireless WOW Edition** | 2.4 GHz receiver (`1038:1874`), USB cable (`1038:1876`) | Receiver tested by @Kirom (#41); cable not tested yet |

The [README](https://github.com/cngksy/wireless-battery#supported-devices) now also lists the many models that already had a reader but were never mentioned.

### New installer

- Setup is rewritten in Rust, like the app, and replaces Inno Setup.
- It needs no administrator rights and takes over your existing installation.
- If an update fails, it brings the previous version back.
- Installing, updating from 2.2.1 and uninstalling are tested automatically on Windows for every build.

### Not included yet

The devices in #34, #45 and #46, and the newer AJAZZ/EWEADN keyboard receivers in #44, are not supported yet: the reports we have contain no battery data.

**Updating:** choose **Check for updates** in the app, or run the new Setup. Your settings are kept.

Thanks to @ShreyasP10, @Kirom, @Avik3-hub and everyone who sent a report.

## Verification

- Microsoft Defender: custom file scan (ScanType 3) after SignatureUpdate — **no threats found** in the final Setup, app or portable ZIP.
- **Wireless Battery - Setup:** [VirusTotal report](https://www.virustotal.com/gui/file/5a61411115bd59b683a14fd70ab0d3c22e62dc8c38dce9fec2a9eeb4393fa234) — 1/69 on 2026-12-23, Microsoft clean
- **Wireless Battery - Portable:** [VirusTotal report](https://www.virustotal.com/gui/file/44ac707724b5b5d853edd6f51cd19ff919ac180ee107911b4d6b4732e44a960a) — 3/69 on 2026-12-24, including the machine-learning label `Trojan:Win32/Wacatac.B!ml` from Microsoft’s engine, which we consider a false positive
- **SHA-256 (from `SHA256.txt`):**
  - Setup `WirelessBattery-Setup.exe`: `5a61411115bd59b683a14fd70ab0d3c22e62dc8c38dce9fec2a9eeb4393fa234`
  - Portable `WirelessBattery.exe`: `44ac707724b5b5d853edd6f51cd19ff919ac180ee107911b4d6b4732e44a960a`

The installer is not code-signed, so SmartScreen may show an unknown-publisher warning.
