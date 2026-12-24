# Dev backlog / notes (living)

Use this while developing. Update when scanning links (OP + **all** comments) or landing fixes.  
Reply copy-paste text lives in `device-support-replies-pending.md`.  
**Release:** **v2.2.0** is latest public (single EXE; Compat retired). **Hard bar:** no Trojan labels; **≤ 5** VT detections.  
**VT note:** never pack Compat into the Inno stub (Trojan/>5). Setup + portable are main EXE + LICENSE only.  
**v2.2.0 VT:** Setup `8b46732c…` **3/68**; Portable `86d77f2a…` **1/68**; Microsoft undetected; Defender clean.

---

## Next release goal — single EXE (kill Compat)

| Goal | Detail | Status |
|------|--------|--------|
| One program | Setup + portable ship `WirelessBattery.exe` (+ license) only | **done in tree (2.2.0)** |
| No Compat process | G HUB + Cloud III `06B7` + Ultimate 2C + CompX catch-all native; `run_legacy` removed | **done in tree** |
| Rejected approach | Embed Compat bytes and extract helper to TEMP / beside EXE | **rejected** |
| Gate | Defender + VT (Setup 3/68, Portable 1/68, no Trojan) | **passed — published v2.2.0** |

---

## 2.2.3 release status 2026-12-24 — ON HOLD

- The GitHub release `v2.2.3` was published 2026-12-23 07:15 UTC **without assets or notes**. It is "latest", so the Setup download answers 404 and 2.2.1 offers no update.
- Re-analysis: app `44ac7077…` now **3/69 with Microsoft `Trojan:Win32/Wacatac.B!ml`** (2026-12-24 18:41 UTC; it was clean on 2026-12-22). Setup `5a614111…` 1/69, Microsoft clean (2026-12-23), but it holds the same app; a fresh Setup result was still queued. Fails the hard bar: do not add the files.
- Until the label is gone, mark the release as a pre-release so 2.2.1 is "latest" again.
- The label can also appear on a file that was clean before, so recheck right before publishing.

## 2.3.0 build 2026-12-23 (rejected, do not publish)

- CI run 51260724561 on `5943d0d`: 2.2.3 code with only the version number changed. Defender clean in CI. VirusTotal: app `e0049ff5…` 1/70, Microsoft clean; Setup `96b3c8c3…` 2/70 with Microsoft `Trojan:Win32/Wacatac.B!ml`. Fails the hard bar.
- 2.2.3 below holds the same code and passes, so it stays the release candidate.

## 2.2.3 with the Rust setup 2026-12-22 (candidate, on hold)

- Inno Setup is gone; `rust/installer` builds the setup and uninstaller (plain RCDATA payload). `scripts/test-setup.ps1` covers silent and guided install, update over a running app, a locked file, update from the published 2.2.1, and uninstall. Not tested: the folder picker, Windows 11, the translated dialogs.
- Built by CI run 51143750718 on `05f921d`. Setup `5a614111…` **1/70**, app `44ac7077…` **2/69**, Microsoft undetected on both (2026-12-22 19:09 UTC). Defender clean in CI. Passes the hard bar.
- Not published yet: cloud sessions cannot create releases. Tag `v2.2.3` belongs on `05f921d`.

## 2.2.3 Inno Setup candidate 2026-12-22 (superseded, do not publish)

- Built by CI run 51135253551 on `718c41e`. Setup `76bc95f2…`, app `2bcd4185…`. Defender clean in CI. VirusTotal: app 2/69, Microsoft clean; Setup 4/69 with Microsoft `Wacatac.B!ml` (2026-12-22 18:27 UTC). Recheck before publishing and update the Setup line in the notes.
- Owner decision 2026-12-22: Microsoft Defender clean is enough to publish; the VirusTotal result does not block.
- Cloud sessions cannot create GitHub releases (HTTP 403), so the owner publishes with these exact files. Tag `v2.2.3` belongs on `718c41e`.
- The Microsoft `!ml` label on the 13 December CI files (`66aa139e…`, `41cb9737…`) was gone by 14-16 December without a submission for those files.

## Issue pass 2026-12-22

- **#42** (widget vanishes on the second monitor while a game has focus): two causes hardened, **not reproduced or confirmed on the reporter's PC**. (1) `tray_probe` dropped the known tray position when a UI Automation check found nothing; a secondary taskbar has no fallback window, so the strip was hidden. The last position is now kept. (2) The strip is raised again when a taskbar sibling covers it. If it still happens, ask for a `WIRELESS_BATTERY_WIDGET_LOG` file.
- **#34** HS5 report arrived: `10D6:B011`, vendor channels `FF90:0001` and `FF82:0001`, **0 reports** in the listen capture. Protocol unknown, no reader.
- **#44** (`342D:E410/E411`), **#45** (`4C4A:4155`), **#46** (Attack Shark L80 Pro): no battery data in the issues, no reader.
- `main` is now past `b5da332` (#41 and #43 merged), and this fix comes on top. The files submitted to Microsoft are the older `b5da332` build and contain none of these.

## Antivirus status 2026-12-22

- The one-click updater was removed as an experiment and **restored** by owner decision: after the user approves, Setup is downloaded, checked against SHA-256 and installed in the background. Same-day VirusTotal results rule it out as the cause of `Wacatac.B!ml`: app **with** the updater `02fa2efc…` 2/70, Microsoft clean; app **without** it `def96781…` 3/70, Microsoft Wacatac; Setup with it `a494f0d0…` 5/70, Microsoft Wacatac. The label varies per file, not with this code.
- VirusTotal is scanned from cloud sessions through the API (environment `wireless-battery` allows the host; the owner supplies the key, never committed). CI scans with Defender and an EICAR control.
- **Microsoft closed submission `d06d7569-…`** (reply pasted by the owner 2026-12-22): "Our scanners show no positive detection, and we have no telemetry indicators for the file(s) submitted". This is about the submitted `b5da332` files only. VirusTotal Reanalyze of those two files is still needed before publishing.

## 2.2.2 release attempt 2026-12-13 — BLOCKED (golden rule)

CI run 49074184729 on `b5da332`. Local Defender clean on Setup, portable EXE and ZIP. VirusTotal: Setup `66aa139e…` **5/69**, Portable `41cb9737…` **2/69** — **Microsoft `Trojan:Win32/Wacatac.B!ml`** on both (cloud ML; 2.2.1 had Microsoft clean). Not published, no tag. Notes draft in `.github/release-v2.2.2.md` (placeholders). Next: Microsoft false-positive submission, then VT Reanalyze; publish only when Microsoft is undetected.

**Root cause (bisect, same day):** fresh VT uploads of CI builds — `2c87aaf` (exact 2.2.1 code, built 2026-12-02) `2f114a13…`, `c630cef` `fedec9f6…`, `6dc14da` `d480afde…` — are **all** `Trojan:Win32/Wacatac.B!ml` on Microsoft. Not caused by the 2.2.2 changes: Microsoft's cloud ML now flags any new unsigned build of this app (2.2.1's published hash was scanned before the model change). Metadata is complete (VERSIONINFO, manifest, icon); only missing piece is a code signature. Fix = Microsoft developer false-positive submission (needs owner's Microsoft sign-in), longer term code signing. No obfuscation/packing tricks.

**Toolchain check:** published 2.2.0/2.2.1 were built locally (MSVC Rich build 35213), CI uses 35230; same rustc `20ddd017`, same imports/sections/VERSIONINFO. A local 2.2.2 build (35213, Inno Setup from `%LOCALAPPDATA%\Programs\Inno Setup 6`) is **also** Wacatac.B!ml (portable `5e256e10…`, Setup `4420950c…`, Defender clean). So it is not CI vs local either: Microsoft's ML flags every new, unsigned, zero-reputation hash since ~Dec 2. Only real fixes: Microsoft developer FP submission, and code signing (SignPath Foundation is free for OSS; Azure Trusted Signing is paid).

**Microsoft FP submitted 2026-12-13:** https://www.microsoft.com/en-us/wdsi/submission/d06d7569-1e5d-4156-bfbb-7dce120612c0 — ZIP with the **local** build (Setup `4420950c…`, portable `5e256e10…`, both in `rust/target/release` with a verified `SHA256.txt`). Status Pending. When Microsoft clears it: VT Reanalyze both hashes → Microsoft undetected, ≤ 5 total, no Trojan → fill `.github/release-v2.2.2.md` + README → tag `v2.2.2` on `b5da332` → publish those exact files. Do not rebuild (hash would change and need a new submission).

## Scan 2026-12-13 (after 2.2.1)

GitHub open issues #34 #35 #37 #39 #40 + PR #36 read in full. Reddit links (`1y1hpy3` comments `19ttk7oxhfttx`, `19tnhan43uuo5`, `19to215v2ezls`; `1y6gu3i` comment `19t9nhfr4k290`) **not read** — reddit.com blocked for the agent in both browsers; needs a paste.

| Who | Ask | Status |
|-----|-----|--------|
| **#35** Faceless0Hero | Strip missing on a **vertical** (left/right) taskbar | **fixed local** — vertical layout (row per device above the tray, flyout opens beside the bar, no drag-reorder there). Not tested on a real vertical taskbar. Reply posted + `in review` |
| **#37** kingofean-collab | Gray (disconnected/asleep) devices clutter the strip | **fixed local** — Settings → *Show offline devices on the taskbar* (default **on** = unchanged behaviour; turn off to keep gray devices in the flyout only, 22 langs). Reply posted (TR) + `in review` |
| **#39** Matheuzn | Freewolf F75 `1A2C:8FFF` / cable `1A2C:A073`; frames `AA 55 CC 33 0E 60 03…` / `…0E 51 01…08…` | **need data** — no frame maps to the 100% shown; no reader invented. Reply posted 2026-12-13 (asks: dongle reports below 100% with Freewolf software % beside them, two different levels) + `question` |
| **#40** maracezz | Endorfy 75% on SONiX dongle `05AC:024F`, only `FFB5:0001` 8/8, no listen frames | **need data** — no `FF60` collection, so the AULA/SONiX path does not apply. Reply posted 2026-12-13 (asks: cable report with ENDORFY software %, then dongle report while typing) + `question` |
| **#34** GoblinThug | Dark Project HS5 (brand-wide ask) | **need data** — no device report. Reply posted 2026-12-13 (asks: HS5 on/off-charge reports + vendor %; ME5 Pro already supported) + `question` |
| **PR #36** Avik3-hub | Delux M800 Pro `248A:5B2F` feature 0x0C reader | **merged** 2026-12-13 (`c630cef`) after local build + full test pass; no overlap with M900 Pro `1D57:FA65`. Thank-you posted; ships next release |

---

## Forum scan 2026-12-01 (evening)

Live pass: GitHub issues #1–#22 with every comment; Reddit r/windowsapps `1y1hpy3` (nested, including collapsed); r/coolgithubprojects `1y6gu3i`; r/CodingTR `1y6gmw0`; Donanım Arşivi `1273709` and the other-app thread `1273232`.

### New since the morning audit

| Who | Ask | Status |
|-----|-----|--------|
| **#12** pikikaki777 (2026-12-01) | (1) OP1w 4k works wireless, shows **off while charging** (2) **two** PRO X 2 LIGHTSPEED rows at 79% (`046D:0AF7` receiver + G HUB) (3) UI half Windows language / half English — wants a language setting or English default | **shipped in 2.1.3** + GitHub reply posted |
| **#21** NoahBK | “It works perfectly now.” | **done** — issue closed |
| **Mrtenbelovv DM** (2026-12-01 evening) | 2.1.2: G435 appeared at **0%**, then later showed real charge; will try Keychron Link keyboard | **G435 done** (transient first-read). Keychron `3434:D030` still waiting on their keyboard report. Reply draft ready |

### Already posted, waiting on them

| Who | State |
|-----|--------|
| #18 #19 #20 #22 | Maintainer replies + **2.2.0** follow-up comments posted 2026-12-01 |
| #14 | Verify nudge already on GitHub |
| #13 | Closing thanks posted after manual-download success |
| itsadmiral, MelodicMycologist484, wasr_33, Valuable-Ad5506, Own_Attorney8697, NagiSage | 2.1.2-era replies already on Reddit |
| ServeNo3137 | PT 2.0.0 reply up; English **2.2.0** M913 nudge still needs Reddit login — see `docs/replies-2.2.0-paste-now.md` |
| lolloberga | Redmi Buds + doubled keyboard/mouse later confirmed working. Done |
| xFxem / furkangorur | No posts after the Turkish reply on `1273709` |
| NULLKOMMA_0 | No new comment. Last note: switched to Ferloom’s BatteryHub (RAM / tray icons). Transparency + icon-hover left out of scope |
| CodingTR Impressive-Cry2839 | Praise + signing wish — reply draft ready, needs Reddit login |
| Mrtenbelovv DM | **posted** 2026-12-02 in the existing Reddit chat |

`1273232` is Jon Snow’s thread for the **other** app (krisgfx). Fevell Z1 / Throne Raito / “keyboard not shown” there are not Wireless Battery reports.

---

## Process reminders

- Links: read **entire** thread (comments/replies/images/reports), not just OP.
- **Reddit:** reddit.com is blocked for Claude in every browser/fetch path — don't retry or route around it. The owner saves thread pages (Ctrl+S) into the git-ignored `reddit-inbox/` at the repo root; read those, diff against this backlog, and write paste-ready replies to `docs/reddit-replies-<date>-paste.md`.
- **Note + fix** both — notes help development; fixes ship the product.
- No experimental “any byte 1..=100 = battery” parsers.
- No fake VirusTotal hashes; no release without Defender + real VT.

---

## Full thread audit 2026-12-01

Sources this pass: all **OPEN** GH (#18–#22) full bodies; closed #13/#14/#17/#10/#9 comments; Reddit **r/windowsapps** `1y1hpy3` (OP + nested replies incl. Own_Attorney / itsadmiral / wasr_33); Donanım Arşivi forum (xFxem + furkangorur); Mrtenbelovv DM from chat.  
**Partial:** r/coolgithubprojects + r/CodingTR — live re-fetch 403/blank this pass (earlier: NULLKOMMA_0 / transparency). Confirm no new comments before release replies.

### GitHub — open (0 comments each)

| Who | Ask (quote) | Status |
|-----|-------------|--------|
| **#18** Josh-Twist | AULA F108ProV2C sticky **80%** hub closed; correct with hub.aulacn.com; dongle `0C45:FEFC`, cable `38A6:273A` | **need data** — paired hub reports; draft ready, **not posted** |
| **#19** Levandowsci | “razer barracuda 2.4g only”; `1532:0535`/`0536` | **fixed local** — reply after release |
| **#28** LudiSchaendi | Turtle Beach Atlas Air `10F5:225E` (FF13:0001 62/62), “None, doesn't find Device”; 2.2.0 report | **driver in code (`rust/src/drivers/turtlebeach_atlas.rs`), not released** — reply posted 2026-12-02 asking for on-headset report + Swarm II %. Port of HaloBattery's Atlas Air path only (SInf + GSI asks, 62-byte frames, JSON keys 240 level / 250 charging; CoAP not used for 225E). Byte strings copied from HaloBattery `providers/turtlebeach.py` (MIT), unit-tested for frame layout and JSON parsing only; **not verified on a real Atlas Air yet**. Needs reporter confirmation (level shows, connected state) before the next release. Reply to #28 after the build is out |
| **#29** dimenybence | HyperX Cloud Flight S `0951:16EA` (dongle), `16EB` (USB); battery “idk” | **fix local** — `16EA` added to the Cloud II driver (`hyperx_cloud2.rs`); merged to main via PR #31, CI green (manual run 46935086458). `16EB` not added (no 62-byte output collection). Unverified on hardware; reply after the next release |
| Reddit u/Valuable-Ad5506 (r/windowsapps, 2–3 d) | “Is there support for Vaxee mouses?” + Vaxee E1 report on 2.1.1 (`HyperX Cloud Alpha 2 Wireless 56%` line, likely misattributed) | **answered** 2026-11-30/12-01 (Vaxee not hardware-verified; report requested, E1 report answered). Waiting on 2.2.0 / follow-up |
| Reddit u/wasr_33 (r/windowsapps, 2 d) | 2.1.1: flyout closes on click (Refresh devices); Orbital V2 request | **answered** earlier (2.1.2 flyout fix; Orbital V2 report requested). Their last comment is 2.1.1 — no new reply needed |
| Reddit r/CodingTR (1 h notification) | “Geliştirdiğim uygulamayı satmayı düşünüyorum, nereden yapabilirim?” | **unverified** — not in our thread (`1y6gmw0`); looks like an unrelated r/CodingTR post. Check before replying |
| **#25** Levandowsci | Razer Barracuda X 2.4G: headset not in *Detected*, battery unknown (2.2.0 reports, not charging + charging); charging line shows `VGN Dragonfly 90%` (`3554:F505`, not the headset) | **need data** — reply posted 2026-12-02: headset on + 2.4 GHz, fresh report, Synapse %, clarify Dragonfly. No promise of next-update fix; protocol on `0536` not verified on this unit |
| **#20** sqwi-ty | G435 LIGHTSPEED `046d:0acb` | **fixed local** — reply after release |
| **#21** NoahBK | ATK F1 PRO dual rows (`373B:101B` + mouse) | **fixed local** — reply after release |
| **#22** theuz14 | Baseus AeQur GH02 `10D6:4802` | **need data** — draft ready, **not posted** |

### GitHub — closed (recent)

| Who | Ask (quote) | Status |
|-----|-------------|--------|
| **#13** vuongbrian59-wq | In-app update error → manual GH DL; headphones OK | SHA **fixed local**; optional thanks **not posted** |
| **#14** Piro771 | Aerox “shows **90%**, but actually **85%**” | Fix in 2.1.0+; **verify nudge not posted** |
| **#17** sush1trxsh | Nova4 + MageGee → “Everything is working perfectly” | **already replied** — done |
| **#10** mozgdeepblue-Maximus | Attack Shark + K230 works | **already replied** — done |
| **#9** theoxygenn | “and charge icon pls”; Fuxi-H3 `040B:0897` | charge/Fuxi **skipped gap** if still wanted |

### Reddit r/windowsapps (`…/comments/1y1hpy3/`)

| Who | Ask (quote) | Status |
|-----|-------------|--------|
| lolloberga | monitor 2 only | **already replied** (1.4.13 Show on display) |
| **itsadmiral** | HyperX OK; “detecting **multiple mouse**” (PRO X 2 / SUPERSTRIKE / SUPERLIGHT 2 @ ~87%); Exit/Task Manager via maintainer recall + redesign | multi-mouse + Exit **fixed local**; replies after release |
| NagiSage | 1.5 lost devices; then Trojan → uninstalled | **skipped gap** — no AV/VT follow-up |
| **Own_Attorney8697** | H510 PRO + **King Ultra** (dock); report Detected (none) `040B:0897` / `320F:226F` / `320F:5000` | **need fix/blocked**; King Ultra under-tracked; POST NOW unfinished |
| **ServeNo3137** | same H510 + **M913** dongle | **verify** path; draft **not posted** *(not Orbital)* |
| Representative_Fan87 | Model O 2 PRO `258A:2035` | **already replied** — wait |
| Zealousideal_Pear964 | DeathAdder V3 Hyperspeed | **already replied** — wait |
| Valuable-Ad5506 | Vaxee E1 4K + Keychron K8 Pro report | **need data** follow-up **not posted** |
| MelodicMycologist484 | strip white on light Windows → want black | auto contrast **fixed local** — after release |
| **wasr_33** | Refresh closes flyout; **Orbital V2** `1915:080B`; QK80 in HID | Refresh **fixed local**; Orbital blocked; QK80 **skipped**; draft **not posted** |

### Reddit DM / forum

| Who | Ask | Status |
|-----|-----|--------|
| Mrtenbelovv | G435 + Keychron Link `3434:D030` | G435 fixed local; Link limited; **DM not replied** |
| Forum xFxem | Defender; G930 dongle; tray %; Claws BT | **already replied** TR — wait |
| Forum furkangorur | Basilisk X / MX Keys | **already replied** TR — wait |

### PREVIOUSLY SKIPPED

1. **#18 / #22** POST NOW drafts never posted on GitHub  
2. **#14** Aerox verify nudge on 2.1.1 never posted  
3. **Valuable-Ad5506** E1+Keychron follow-up never posted after report  
4. **wasr_33** mislabeled as ServeNo3137; Orbital/Refresh reply never posted  
5. **Own_Attorney King Ultra** under-named (only H510 tracked)  
6. **ServeNo3137 M913** verify reply never posted  
7. **NagiSage Trojan/AV** — no reassurance after uninstall  
8. **Mrtenbelovv DM** never answered  
9. **#13** optional thanks never posted  
10. **QK80 MK2** in wasr_33 report never inventoried  
11. **coolgithub / CodingTR** live re-scan blocked this pass  
12. Exit public text thin — mainly multi-mouse on itsadmiral; Exit from maintainer + redesign  

---

## Local WIP (unreleased 2.1.2) — done in tree

| Item | Notes |
|------|--------|
| Light mode (flyout/chart/toast) | Settings → Light mode; mint chrome → bold black on light |
| Auto strip contrast | Dark taskbar → white glyphs; light → black |
| Flyout/header brand icon | `WirelessBattery.ico` via `app_icon::draw` (not mint bolt) |
| EXE/tray/installer icon | Same ico resource |
| Footer overlap | Width from footer_need; clip labels |
| Refresh keep-open | `Action::Refresh` in keep_open |
| Settings → Exit | Quits app (tray+strips); no Task Manager |
| Chart light mode | Dark series/% text; Day/Week/Month vertically centered |
| SHA256 updater | Accepts hash-first and file-first; scripts write sha256sum order |
| #20 G435 `046D:0ACB` | First-discovery despite audio gate |
| #19 Barracuda `0535`/`0536` | Strict YS-Tech GET path |
| #21 ATK F1 PRO duplicate | Dongle/cable collapse |
| itsadmiral Superlight 2 multi-row | Dual-path dedupe only (same `logi:unit:` / G HUB+HID+BT same model). Compat no longer hardcodes C54D as SUPERSTRIKE. SUPERSTRIKE SKU never renamed to Superlight. |

---

## Open GitHub (public)

| # | Who | Ask (incl. comments) | Status |
|---|-----|----------------------|--------|
| 18 | Josh-Twist | AULA F108ProV2C sticky 80% when hub closed; cable `38A6:273A` | Need hub-open vs hub-closed Copy device reports; cannot invent reject-80 |
| 12 closed | pikikaki777 | OP1w 4k off while charging; PRO X 2 LIGHTSPEED duplicate (`0AF7` + G HUB); mixed UI language | All three **fixed in tree** (next release). Cable B4 when the dongle is asleep. Settings → Language side list. Chart strings translated |
| 19 | Levandowsci | Barracuda 2.4G | Reply posted — waiting on retest |
| 20 | sqwi-ty | G435 LIGHTSPEED | Reply posted — waiting on retest |
| 21 | NoahBK | ATK F1 PRO dual tray rows | **Verified** — “works perfectly”, closed |
| 22 | theuz14 | Baseus AeQur GH02 `10D6:4802` | Need-data reply posted — waiting on capture |
| 13 closed | vuongbrian59-wq | BlackShark OK after manual DL; in-app update SHA error | SHA fixed in tree; optional thanks after release |
| 14 closed | Piro771 | Aerox 90% vs 85% | Fix in 2.1.0+; nudge verify on 2.1.1 |

---

## Reddit / forum (scan comments too)

| Who | Asks found | Status |
|-----|------------|--------|
| MelodicMycologist484 | Strip white on light Windows taskbar | Auto contrast in tree — reply after release |
| itsadmiral | (1) headphones OK (2) one **PRO X SUPERLIGHT 2** as three names @ same % (3) Exit | Exit + same-instance dedupe **fixed local** (no SUPERSTRIKE↔Superlight SKU merge) |
| **wasr_33** | Refresh closes flyout; Orbital V2 `1915:080B` | Refresh keep-open done; Orbital need capture; reply not posted |
| ServeNo3137 | H510 (shared) + M913 dongle | Verify M913; reply not posted |
| Own_Attorney8697 | H510 PRO + **King Ultra** report | Need protocol; reply not posted |
| Representative_Fan87 | Model O 2 PRO | Already replied need capture — wait |
| Zealousideal_Pear964 | DeathAdder V3 HS | Already replied verify — wait |
| Valuable-Ad5506 | Vaxee E1 4K + Keychron K8 Pro | Need follow-up after report — not posted |
| Mrtenbelovv DM | G435 + Keychron Link | G435 **confirmed** on 2.1.2 (0% then OK). **Replied in Reddit chat 2026-12-02** (short, no repeat of the Keychron ask). Keychron keyboard pending their test |
| Forum xFxem | G930 / Claws / tray % | TR reply already posted |
| Forum furkangorur | Basilisk X / MX Keys | TR reply already posted |

---

## Blocked / cannot invent

- AULA sticky 80 vs real 80 — indistinguishable without paired reports  
- Orbital / Model O `2035` / Vaxee E1 / H510+King Ultra / Baseus — no safe frame  
- Synapse process scraping — no (AV); use HID  
- ~~Logitech multi-mouse~~ — same-unit / same-model dual-path collapse in tree; SUPERSTRIKE and Superlight stay distinct SKUs
- OP1w 4k while charging — same B4 read on the mouse's own USB PID when the dongle reports asleep. No invented charging byte. Retest on the next release
- PRO X 2 LIGHTSPEED headset G HUB + receiver — collapsed in tree (`g pro x 2 lightspeed`)

---

## Release gate (when user says go)

1. All critical fixes in (incl. multi-mouse if landed)  
2. Setup + Portable + `scripts/write-sha256-manifest.ps1` + verify  
3. Defender clean  
4. Real VT links in `release-v2.1.2.md` + README  
5. Tag + publish → post FIXED / need-data replies from pending.md  

Local note: branch may be ahead with WIP commits; artifacts may exist under `rust/target/release/` — rebuild after new fixes before any future publish.
