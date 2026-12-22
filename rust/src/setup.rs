//! Unknown-device setup: guided capture, local profiles, and poll integration.
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use wireless_battery::device::{DeviceKind, DeviceStatus, PollContext};
use wireless_battery::hid::{self, HidColl, HidDev};
use wireless_battery::util::{guess_kind, hex4};

/// Seconds spent listening for HID battery reports after the guided plug-in step.
pub const CAPTURE_SECS: u64 = 20;
const FEATURE_IDS: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
const FEATURE_LENGTHS: [usize; 3] = [8, 16, 32];

#[derive(Clone, Debug)]
pub struct CapturedFrame {
    pub vid: u16,
    pub pid: u16,
    pub page: u16,
    pub usage: u16,
    pub iface: i32,
    pub kind: &'static str,
    pub report_id: u8,
    pub bytes: Vec<u8>,
    pub count: u32,
}

#[derive(Clone, Debug)]
pub struct DeviceProfile {
    pub key: String,
    pub name: String,
    pub vid: u16,
    pub pid: u16,
    pub page: u16,
    pub usage: u16,
    pub iface: i32,
    pub kind: String,
    pub report_id: u8,
    pub offset: usize,
    /// Multiply the raw byte by this, then clamp 0..=100. 1 = plain percent.
    pub scale: f64,
    pub device_kind: DeviceKind,
    /// 0 = legacy/manual profile; >0 = two-capture learn wizard confidence (0..=100).
    pub confidence: u8,
    /// Separate byte that flips with USB charging, when the learn wizard found one.
    pub charging_offset: Option<usize>,
}

fn profiles_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Wireless Battery").join("device-profiles.json"))
}

fn is_vendor(page: u16) -> bool { page >= 0xff00 }
fn is_input_busy(page: u16) -> bool { matches!(page, 0x01 | 0x07 | 0x0c | 0x0d) }

pub fn load_profiles() -> Vec<DeviceProfile> {
    let Some(path) = profiles_path() else { return Vec::new() };
    let Ok(file) = std::fs::File::open(path) else { return Vec::new() };
    let mut bytes = Vec::new();
    if file.take(512 * 1024).read_to_end(&mut bytes).is_err() { return Vec::new() }
    let Ok(rows) = serde_json::from_slice::<Vec<Value>>(&bytes) else { return Vec::new() };
    profiles_from_rows(rows)
}

fn profiles_from_rows(rows: Vec<Value>) -> Vec<DeviceProfile> {
    rows.into_iter().filter_map(|row| {
        Some(DeviceProfile {
            key: row["key"].as_str()?.into(),
            name: row["name"].as_str()?.into(),
            vid: row["vid"].as_u64()? as u16,
            pid: row["pid"].as_u64()? as u16,
            page: row["page"].as_u64()? as u16,
            usage: row["usage"].as_u64().unwrap_or(0) as u16,
            iface: row["iface"].as_i64().unwrap_or(-1) as i32,
            kind: row["kind"].as_str().unwrap_or("input").into(),
            report_id: row["report_id"].as_u64().unwrap_or(0) as u8,
            offset: row["offset"].as_u64()? as usize,
            scale: row["scale"].as_f64().unwrap_or(1.0),
            device_kind: match row["device_kind"].as_str().unwrap_or("other") {
                "mouse" => DeviceKind::Mouse,
                "headset" => DeviceKind::Headset,
                "keyboard" => DeviceKind::Keyboard,
                "gamepad" => DeviceKind::Gamepad,
                _ => DeviceKind::Other,
            },
            confidence: row["confidence"].as_u64().unwrap_or(0) as u8,
            charging_offset: row["charging_offset"].as_u64().map(|v| v as usize),
        })
    })
    // Earlier versions could learn the report id itself as the level (#44); drop those profiles.
    .filter(|p| !(p.kind == "input" && p.offset == 0 && p.report_id != 0))
    .collect()
}

pub fn save_profiles(profiles: &[DeviceProfile]) -> bool {
    let Some(path) = profiles_path() else { return false };
    let rows: Vec<_> = profiles.iter().map(|p| json!({
        "key": p.key, "name": p.name, "vid": p.vid, "pid": p.pid,
        "page": p.page, "usage": p.usage, "iface": p.iface, "kind": p.kind,
        "report_id": p.report_id, "offset": p.offset, "scale": p.scale,
        "device_kind": match p.device_kind {
            DeviceKind::Mouse => "mouse", DeviceKind::Headset => "headset",
            DeviceKind::Keyboard => "keyboard", DeviceKind::Gamepad => "gamepad",
            _ => "other",
        },
        "confidence": p.confidence,
        "charging_offset": p.charging_offset,
    })).collect();
    let Ok(bytes) = serde_json::to_vec_pretty(&rows) else { return false };
    if let Some(dir) = path.parent() { let _ = std::fs::create_dir_all(dir); }
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, bytes).is_ok()
        && wireless_battery::util::replace_file(&temporary, &path).is_ok()
}

pub fn upsert_profile(profile: DeviceProfile) -> bool {
    let mut profiles = load_profiles();
    if let Some(existing) = profiles.iter_mut().find(|p| p.key == profile.key) {
        *existing = profile;
    } else {
        profiles.push(profile);
    }
    save_profiles(&profiles)
}

fn frame_key(c: &HidColl, kind: &str, report_id: u8, bytes: &[u8]) -> String {
    format!("{:04X}:{:04X}:{:04X}:{:04X}:{}:{}:{}", c.vid, c.pid, c.page(), c.usage(), kind, report_id,
        bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(""))
}

/// Captures distinct frames for [`CAPTURE_SECS`] seconds. Safe: no writes on mouse/keyboard/media collections.
/// `on_progress` receives elapsed seconds (0..=CAPTURE_SECS) about once per second.
pub fn capture(on_progress: Option<&dyn Fn(u32)>) -> Vec<CapturedFrame> {
    let collections = hid::enum_hid();
    let known: BTreeSet<_> = wireless_battery::device::poll_all_devices()
        .into_iter().filter_map(|d| d.hw).collect();
    let candidates: Vec<_> = collections.into_iter()
        .filter(|c| !known.contains(&(c.vid, c.pid)))
        .filter(|c| is_vendor(c.page()) || (!is_input_busy(c.page()) && (c.in_len() >= 8 || c.feat_len() >= 8)))
        .take(16)
        .collect();

    let mut frames: BTreeMap<String, CapturedFrame> = BTreeMap::new();
    let end = Instant::now() + Duration::from_secs(CAPTURE_SECS);
    let mut next_progress = Instant::now();
    let mut next_feature = Instant::now();

    while Instant::now() < end {
        if let Some(cb) = on_progress {
            if Instant::now() >= next_progress {
                let left = end.saturating_duration_since(Instant::now()).as_secs() as u32;
                cb(CAPTURE_SECS as u32 - left.min(CAPTURE_SECS as u32));
                next_progress = Instant::now() + Duration::from_secs(1);
            }
        }
        let poll_features = Instant::now() >= next_feature;
        if poll_features { next_feature = Instant::now() + Duration::from_millis(800); }

        for collection in &candidates {
            if is_vendor(collection.page()) {
                if let Some(dev) = HidDev::open_read_only(collection) {
                    if let Some(report) = dev.read(80) {
                        record(&mut frames, collection, "input", report.first().copied().unwrap_or(0), &report);
                    }
                }
            }
            if poll_features && collection.feat_len() > 0 {
                if let Some(dev) = HidDev::open_feature_only(collection) {
                    for &id in &FEATURE_IDS {
                        for &len in &FEATURE_LENGTHS {
                            if len > collection.feat_len() as usize { continue }
                            if let Some(report) = dev.get_feature_exact(id, len) {
                                record(&mut frames, collection, "feature", id, &report);
                            }
                        }
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    if let Some(cb) = on_progress { cb(CAPTURE_SECS as u32); }
    let mut out: Vec<_> = frames.into_values().collect();
    out.sort_by(|a, b| b.count.cmp(&a.count));
    out
}

fn record(frames: &mut BTreeMap<String, CapturedFrame>, c: &HidColl, kind: &'static str, report_id: u8, bytes: &[u8]) {
    if bytes.is_empty() || bytes.len() > 64 { return }
    let key = frame_key(c, kind, report_id, bytes);
    if let Some(existing) = frames.get_mut(&key) {
        existing.count = existing.count.saturating_add(1);
    } else {
        frames.insert(key, CapturedFrame {
            vid: c.vid, pid: c.pid, page: c.page(), usage: c.usage(), iface: c.iface,
            kind, report_id, bytes: bytes.to_vec(), count: 1,
        });
    }
}

/// Suggest byte offsets whose value is within 0..=100 and close to `percent`.
pub fn suggest_offsets(frame: &CapturedFrame, percent: i32) -> Vec<(usize, f64)> {
    let mut out = Vec::new();
    for (offset, &byte) in frame.bytes.iter().enumerate() {
        if byte == 0 || byte > 100 { continue }
        let scale = if percent > 0 { f64::from(percent) / f64::from(byte) } else { 1.0 };
        let scaled = (f64::from(byte) * scale).round() as i32;
        if (scaled - percent).abs() <= 2 {
            out.push((offset, if (scale - 1.0).abs() < 0.05 { 1.0 } else { scale }));
        } else if byte as i32 == percent {
            out.push((offset, 1.0));
        }
    }
    if out.is_empty() {
        for (offset, &byte) in frame.bytes.iter().enumerate() {
            if (1..=100).contains(&byte) { out.push((offset, 1.0)); }
        }
    }
    out
}

/// One guided capture with the percent the user read off the device itself.
#[derive(Clone, Debug)]
pub struct LearnCapture {
    pub frames: Vec<CapturedFrame>,
    pub percent: i32,
    pub charging: bool,
}

/// A battery-byte candidate scored across two captures (not charging vs charging).
#[derive(Clone, Debug)]
pub struct LearnCandidate {
    /// Representative (most frequent) frame variant for this collection.
    pub frame: CapturedFrame,
    pub offset: usize,
    pub scale: f64,
    /// 0..=100. Capped when both captures show the same typed percent.
    pub score: u8,
    pub raw_a: i32,
    pub raw_b: i32,
    pub predicted_a: i32,
    pub predicted_b: i32,
    pub charging_offset: Option<usize>,
    /// Evidence codes: matched_both_captures | moved_with_level |
    /// stable_in_captures | scaled_mapping | same_percent_low_evidence
    pub evidence: Vec<&'static str>,
}

fn identity_key(frame: &CapturedFrame) -> String {
    format!("{:04X}:{:04X}:{:04X}:{:04X}:{}:{}:{}", frame.vid, frame.pid, frame.page,
        frame.usage, frame.iface, frame.kind, frame.report_id)
}

fn group_frames(frames: &[CapturedFrame]) -> BTreeMap<String, Vec<CapturedFrame>> {
    let mut groups: BTreeMap<String, Vec<CapturedFrame>> = BTreeMap::new();
    for frame in frames {
        groups.entry(identity_key(frame)).or_default().push(frame.clone());
    }
    groups
}

/// (dominant byte, share of weighted samples, distinct weighted values) at `offset`.
fn dominant_byte(group: &[CapturedFrame], offset: usize) -> Option<(i32, f64, usize)> {
    let mut values: BTreeMap<u8, u32> = BTreeMap::new();
    for frame in group {
        if let Some(&byte) = frame.bytes.get(offset) {
            *values.entry(byte).or_insert(0) += frame.count.max(1);
        }
    }
    let total: u32 = values.values().sum();
    if total == 0 { return None; }
    let (byte, count) = values.iter().max_by_key(|&(_, &n)| n)?;
    Some((i32::from(*byte), f64::from(*count) / f64::from(total), values.len()))
}

fn fit_scale(raw_a: i32, percent_a: i32, raw_b: i32, percent_b: i32) -> Option<f64> {
    let tries = [
        (raw_a, percent_a, raw_b, percent_b),
        (raw_b, percent_b, raw_a, percent_a),
    ];
    for (raw_from, percent_from, raw_other, percent_other) in tries {
        if raw_from <= 0 { continue; }
        let scale = f64::from(percent_from) / f64::from(raw_from);
        let predicted = (f64::from(raw_other) * scale).round() as i32;
        if (predicted - percent_other).abs() <= 3 {
            return Some(if (scale - 1.0).abs() < 0.01 { 1.0 } else { scale });
        }
    }
    None
}

fn find_charging_offset(a: &[CapturedFrame], b: &[CapturedFrame], exclude: usize) -> Option<usize> {
    let len_a = a.iter().map(|f| f.bytes.len()).min().unwrap_or(0);
    let len_b = b.iter().map(|f| f.bytes.len()).min().unwrap_or(0);
    let mut best: Option<(usize, f64)> = None;
    for offset in 0..len_a.min(len_b) {
        if offset == exclude { continue; }
        let (Some((value_a, share_a, _)), Some((value_b, share_b, _))) =
            (dominant_byte(a, offset), dominant_byte(b, offset)) else { continue; };
        let flips = (value_a <= 1 && value_b >= 1 && value_a != value_b)
            || (value_b <= 1 && value_a >= 1 && value_a != value_b);
        if flips {
            let share = share_a.min(share_b);
            if best.is_none_or(|(_, best_share)| share > best_share) {
                best = Some((offset, share));
            }
        }
    }
    best.map(|(offset, _)| offset)
}

/// Scores every byte offset present in both captures against the two typed percents.
/// A byte must fit a single scale in both captures; bytes that only flip with the
/// cable are reported as its charging flag instead of as the level.
pub fn score_candidates(a: &LearnCapture, b: &LearnCapture) -> Vec<LearnCandidate> {
    let groups_a = group_frames(&a.frames);
    let groups_b = group_frames(&b.frames);
    let mut candidates = Vec::new();
    for (key, group_a) in &groups_a {
        let Some(group_b) = groups_b.get(key) else { continue; };
        let representative = group_a.iter().max_by_key(|f| f.count).expect("non-empty group").clone();
        let max_offset = group_a.iter().map(|f| f.bytes.len()).min().unwrap_or(0)
            .min(group_b.iter().map(|f| f.bytes.len()).min().unwrap_or(0));
        for offset in 0..max_offset {
            let (Some((raw_a, share_a, distinct_a)), Some((raw_b, share_b, distinct_b))) =
                (dominant_byte(group_a, offset), dominant_byte(group_b, offset)) else { continue; };
            // The first byte of a numbered report is its id, not data. Scaled, it can "match" any
            // level (id 4 x 20.25 = 81%), so it is never a candidate (#44).
            let id = i32::from(representative.report_id);
            if offset == 0 && id != 0 && raw_a == id && raw_b == id { continue; }
            let Some(scale) = fit_scale(raw_a, a.percent, raw_b, b.percent) else { continue; };
            let predicted_a = (f64::from(raw_a) * scale).round() as i32;
            let predicted_b = (f64::from(raw_b) * scale).round() as i32;
            if (predicted_a - a.percent).abs() > 4 || (predicted_b - b.percent).abs() > 4 { continue; }

            let mut score: i32 = 30;
            let mut evidence: Vec<&'static str> = Vec::new();
            if (predicted_a - a.percent).abs() <= 2 && (predicted_b - b.percent).abs() <= 2 {
                score += 25;
                evidence.push("matched_both_captures");
            } else {
                score += 10;
            }
            if a.percent != b.percent {
                let moved = raw_a != raw_b
                    && (raw_b - raw_a).signum() == (b.percent - a.percent).signum();
                if moved {
                    score += 20;
                    evidence.push("moved_with_level");
                } else if raw_a == raw_b {
                    score -= 15;
                }
            } else {
                evidence.push("same_percent_low_evidence");
            }
            let min_share = share_a.min(share_b);
            if min_share >= 0.8 {
                score += 15;
                evidence.push("stable_in_captures");
            } else if min_share >= 0.5 {
                score += 5;
            } else {
                score -= 20;
            }
            if distinct_a > 6 || distinct_b > 6 { score -= 10; }
            if (scale - 1.0).abs() >= 0.01 {
                score += 5;
                evidence.push("scaled_mapping");
            }
            if is_input_busy(representative.page) { score -= 20; }
            if a.percent == b.percent { score = score.min(60); }

            candidates.push(LearnCandidate {
                frame: representative.clone(),
                offset,
                scale,
                score: score.clamp(1, 100) as u8,
                raw_a,
                raw_b,
                predicted_a,
                predicted_b,
                charging_offset: find_charging_offset(group_a, group_b, offset),
                evidence,
            });
        }
    }
    candidates.sort_by(|x, y| y.score.cmp(&x.score).then(y.frame.count.cmp(&x.frame.count)));
    candidates
}

pub fn learn_profile(candidate: &LearnCandidate, name: &str) -> DeviceProfile {
    let mut profile = profile_from_frame(&candidate.frame, name, candidate.offset, candidate.scale);
    profile.confidence = candidate.score;
    profile.charging_offset = candidate.charging_offset;
    profile
}

pub fn profile_from_frame(frame: &CapturedFrame, name: &str, offset: usize, scale: f64) -> DeviceProfile {
    let product = format!("{:04X}:{:04X}", frame.vid, frame.pid);
    DeviceProfile {
        key: format!("setup:{}:{}", product.to_ascii_lowercase(), offset),
        name: if name.trim().is_empty() { format!("Device {product}") } else { name.trim().into() },
        vid: frame.vid, pid: frame.pid, page: frame.page, usage: frame.usage, iface: frame.iface,
        kind: frame.kind.into(), report_id: frame.report_id, offset, scale,
        device_kind: guess_kind(name),
        confidence: 0,
        charging_offset: None,
    }
}

fn profile_matches(profile: &DeviceProfile, coll: &HidColl) -> bool {
    coll.vid == profile.vid && coll.pid == profile.pid && coll.page() == profile.page
        && (profile.usage == 0 || coll.usage() == profile.usage)
        && (profile.iface < 0 || coll.iface == profile.iface)
}

fn read_profile_bytes(profile: &DeviceProfile, coll: &HidColl) -> Option<Vec<u8>> {
    if profile.kind == "feature" {
        let dev = HidDev::open_feature_only(coll)?;
        let len = (profile.offset + 1).max(8).min(coll.feat_len().max(1) as usize);
        // A learned charging byte may sit past the level byte; read far enough for both.
        let len = match profile.charging_offset {
            Some(charging) => len.max(charging + 1).min(coll.feat_len().max(1) as usize),
            None => len,
        };
        dev.get_feature_exact(profile.report_id, len)
    } else {
        let dev = HidDev::open_read_only(coll)?;
        let end = Instant::now() + Duration::from_millis(400);
        loop {
            if Instant::now() >= end { return None }
            if let Some(report) = dev.read(100) {
                if report.first().copied().unwrap_or(0) == profile.report_id || profile.report_id == 0 {
                    break Some(report);
                }
            }
        }
    }
}

fn percent_from_bytes(profile: &DeviceProfile, bytes: &[u8]) -> Option<i32> {
    let raw = *bytes.get(profile.offset)? as f64;
    let percent = (raw * profile.scale).round() as i32;
    (0..=100).contains(&percent).then_some(percent)
}

fn charging_from_bytes(profile: &DeviceProfile, bytes: &[u8]) -> bool {
    profile.charging_offset
        .filter(|&offset| offset != profile.offset)
        .and_then(|offset| bytes.get(offset).copied())
        .is_some_and(|byte| byte != 0)
}

fn read_profile(profile: &DeviceProfile, coll: &HidColl) -> Option<i32> {
    percent_from_bytes(profile, &read_profile_bytes(profile, coll)?)
}

/// Samples a candidate profile live; used by the wizard confirmation step.
pub fn probe_profile(profile: &DeviceProfile, samples: u32) -> Vec<i32> {
    let mut out = Vec::new();
    for index in 0..samples {
        let colls = hid::enum_hid();
        if let Some(percent) = colls.iter()
            .filter(|coll| profile_matches(profile, coll))
            .find_map(|coll| read_profile(profile, coll))
        {
            out.push(percent);
        }
        if index + 1 < samples { std::thread::sleep(Duration::from_millis(400)); }
    }
    out
}

/// Polls saved local profiles for devices not claimed by native drivers.
pub fn poll(ctx: &mut PollContext) {
    for profile in load_profiles() {
        if ctx.is_claimed(profile.vid, profile.pid) { continue }
        let colls = ctx.find(profile.vid, profile.pid, |c| profile_matches(&profile, c));
        let Some(bytes) = colls.iter().find_map(|c| read_profile_bytes(&profile, c)) else { continue };
        let Some(percent) = percent_from_bytes(&profile, &bytes) else { continue };
        ctx.add(DeviceStatus {
            key: profile.key.clone(),
            name: profile.name.clone(),
            kind: profile.device_kind,
            via: wireless_battery::i18n::tr("Local setup"),
            percent,
            charging: charging_from_bytes(&profile, &bytes),
            hw: Some((profile.vid, profile.pid)),
            grace_sec: 300,
            ..Default::default()
        }, profile.vid, profile.pid);
    }
}

pub fn format_frame(frame: &CapturedFrame) -> String {
    let hex = frame.bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ");
    format!("{}:{} {} {}×  {}", hex4(frame.vid), hex4(frame.pid), frame.kind, frame.count, hex)
}

/// Maintainer-review driver skeleton for a learned candidate. Pure percent math
/// plus a regression test built from the captured frame; transport is left for
/// the reviewer to fill in against the real protocol.
pub fn driver_stub(profile: &DeviceProfile, frame: &CapturedFrame, percent: i32) -> String {
    let hex_list = frame.bytes.iter().map(|b| format!("0x{b:02X}")).collect::<Vec<_>>().join(", ");
    let mut stub = String::new();
    stub.push_str(&format!("//! {} ({}:{}) - learned candidate, maintainer review required.\n", profile.name, hex4(profile.vid), hex4(profile.pid)));
    stub.push_str("//! Verify the frame kind/report transport on real hardware before merging.\n\n");
    stub.push_str(&format!("pub const VID: u16 = 0x{};\n", hex4(profile.vid)));
    stub.push_str(&format!("pub const PID: u16 = 0x{};\n", hex4(profile.pid)));
    stub.push_str(&format!("const OFFSET: usize = {};\n", profile.offset));
    stub.push_str(&format!("const SCALE: f64 = {};\n", profile.scale));
    stub.push_str(&format!("const REPORT_ID: u8 = {};\n", frame.report_id));
    if let Some(charging) = profile.charging_offset {
        stub.push_str(&format!("const CHARGING_OFFSET: usize = {charging};\n"));
    }
    stub.push_str("\npub fn percent_from(frame: &[u8]) -> Option<i32> {\n");
    stub.push_str("    let raw = *frame.get(OFFSET)? as f64;\n");
    stub.push_str("    let percent = (raw * SCALE).round() as i32;\n");
    stub.push_str("    (0..=100).contains(&percent).then_some(percent)\n");
    stub.push_str("}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n");
    stub.push_str("    #[test]\n    fn captured_frame() {\n");
    stub.push_str(&format!("        assert_eq!(percent_from(&[{hex_list}]), Some({percent}));\n"));
    stub.push_str("    }\n}\n");
    stub
}

/// Sanitized two-capture report for a GitHub issue: vendor-page frames only,
/// no device paths, serial numbers, or Bluetooth names.
pub fn learn_report(
    a: &LearnCapture,
    b: &LearnCapture,
    candidates: &[LearnCandidate],
    profile: &DeviceProfile,
) -> String {
    use std::fmt::Write as _;
    let mut report = String::from("Wireless Battery learn report\n");
    let _ = writeln!(report, "Device: {}:{} ({} page 0x{:04X} usage {:04X} iface {} {} report {})",
        hex4(profile.vid), hex4(profile.pid), profile.name, profile.page, profile.usage,
        profile.iface, profile.kind, profile.report_id);
    for (label, capture) in [("A (not charging)", a), ("B (charging)", b)] {
        let _ = writeln!(report, "\nCapture {label}: typed {}%", capture.percent);
        let mut shown = 0;
        for frame in capture.frames.iter().filter(|f| is_vendor(f.page)) {
            if shown >= 20 { break; }
            let _ = writeln!(report, "  {}", format_frame(frame));
            shown += 1;
        }
        if shown == 0 { report.push_str("  (no vendor-page frames captured)\n"); }
    }
    report.push_str("\nCandidates (best first):\n");
    for candidate in candidates.iter().take(5) {
        let _ = writeln!(report,
            "- offset {} scale {:.3} score {}% raw {}->{}% (typed {}%), raw {}->{}% (typed {}%), charging_offset {:?}",
            candidate.offset, candidate.scale, candidate.score,
            candidate.raw_a, candidate.predicted_a, a.percent,
            candidate.raw_b, candidate.predicted_b, b.percent,
            candidate.charging_offset);
    }
    let _ = writeln!(report, "\nChosen profile: offset {} scale {:.3} confidence {}% charging_offset {:?}",
        profile.offset, profile.scale, profile.confidence, profile.charging_offset);
    if let Some(best) = candidates.first() {
        report.push_str("\nDriver stub for review:\n");
        report.push_str(&driver_stub(profile, &best.frame, best.predicted_a));
        report.push('\n');
    }
    report.push_str("\nContains no device paths, serial numbers or Bluetooth names.\n");
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_plain_percent_offset() {
        let frame = CapturedFrame {
            vid: 0x1234, pid: 0x5678, page: 0xff00, usage: 1, iface: 1,
            kind: "feature", report_id: 3, bytes: vec![3, 0, 0, 42, 0], count: 2,
        };
        let hits = suggest_offsets(&frame, 42);
        assert!(hits.iter().any(|(o, s)| *o == 3 && (*s - 1.0).abs() < 0.01));
    }

    #[test]
    fn builds_stable_profile_key() {
        let frame = CapturedFrame {
            vid: 0xABCD, pid: 0xEF01, page: 0xff02, usage: 2, iface: 0,
            kind: "input", report_id: 8, bytes: vec![8, 50], count: 1,
        };
        let profile = profile_from_frame(&frame, "Test Mouse", 1, 1.0);
        assert_eq!(profile.key, "setup:abcd:ef01:1");
        assert_eq!(profile.device_kind, DeviceKind::Mouse);
    }

    fn learn_frame(bytes: Vec<u8>, count: u32) -> CapturedFrame {
        CapturedFrame {
            vid: 0x1234, pid: 0x5678, page: 0xff00, usage: 1, iface: 0,
            kind: "feature", report_id: 3, bytes, count,
        }
    }

    #[test]
    fn report_id_is_never_the_level() {
        let frame = |bytes: Vec<u8>| CapturedFrame { kind: "input", report_id: 4, bytes, ..learn_frame(vec![], 6) };
        let a = LearnCapture { frames: vec![frame(vec![4, 0, 0])], percent: 81, charging: false };
        let b = LearnCapture { frames: vec![frame(vec![4, 0, 0])], percent: 81, charging: true };
        assert!(score_candidates(&a, &b).is_empty());
        // A real level next to the id is still found.
        let a = LearnCapture { frames: vec![frame(vec![4, 81, 0])], percent: 81, charging: false };
        let b = LearnCapture { frames: vec![frame(vec![4, 84, 0])], percent: 84, charging: true };
        assert!(score_candidates(&a, &b).iter().all(|c| c.offset == 1));
        assert!(!score_candidates(&a, &b).is_empty());
    }

    #[test]
    fn profiles_reading_the_report_id_are_dropped() {
        let row = |offset: u64| json!({ "key": "setup:342d:e410:0", "name": "Keyboard", "vid": 0x342D, "pid": 0xE410,
            "page": 0xFF00, "kind": "input", "report_id": 4, "offset": offset, "scale": 20.25 });
        let kept = profiles_from_rows(vec![row(0), row(2)]);
        assert_eq!(kept.iter().map(|p| p.offset).collect::<Vec<_>>(), [2]);
    }

    #[test]
    fn scores_moving_plain_percent() {
        let a = LearnCapture { frames: vec![learn_frame(vec![3, 0, 82], 10)], percent: 82, charging: false };
        let b = LearnCapture { frames: vec![learn_frame(vec![3, 0, 79], 10)], percent: 79, charging: true };
        let candidates = score_candidates(&a, &b);
        let best = candidates.first().expect("candidate");
        assert_eq!(best.offset, 2);
        assert!((best.scale - 1.0).abs() < 0.01);
        assert!(best.score >= 80, "score was {}", best.score);
        let profile = learn_profile(best, "1234:5678");
        assert_eq!(profile.confidence, best.score);
    }

    #[test]
    fn scores_scaled_mapping_and_charging_flip() {
        let a = LearnCapture { frames: vec![learn_frame(vec![200, 0], 8)], percent: 80, charging: false };
        let b = LearnCapture { frames: vec![learn_frame(vec![100, 1], 8)], percent: 40, charging: true };
        let candidates = score_candidates(&a, &b);
        let best = candidates.first().expect("candidate");
        assert_eq!(best.offset, 0);
        assert!((best.scale - 0.4).abs() < 0.01);
        assert_eq!(best.charging_offset, Some(1));
    }

    #[test]
    fn same_percent_captures_cap_confidence() {
        let a = LearnCapture { frames: vec![learn_frame(vec![50, 7], 9)], percent: 50, charging: false };
        let b = LearnCapture { frames: vec![learn_frame(vec![50, 7], 9)], percent: 50, charging: true };
        let candidates = score_candidates(&a, &b);
        let best = candidates.first().expect("candidate");
        assert!(best.score <= 60, "score was {}", best.score);
        assert!(best.evidence.contains(&"same_percent_low_evidence"));
    }

    #[test]
    fn flickering_byte_scores_below_stable() {
        // Offset 0 fits both percents but flickers: dominant value holds only 4/12 samples.
        let mut flicker_a = vec![learn_frame(vec![82, 82], 4)];
        flicker_a.extend([80, 81, 83, 84, 85, 86, 87, 88].map(|v| learn_frame(vec![v, 82], 1)));
        let mut flicker_b = vec![learn_frame(vec![79, 79], 4)];
        flicker_b.extend([77, 78, 80, 81, 82, 83, 84, 85].map(|v| learn_frame(vec![v, 79], 1)));
        let a = LearnCapture { frames: flicker_a, percent: 82, charging: false };
        let b = LearnCapture { frames: flicker_b, percent: 79, charging: true };
        let candidates = score_candidates(&a, &b);
        let stable = candidates.iter().find(|c| c.offset == 1).expect("stable candidate");
        let flicker = candidates.iter().find(|c| c.offset == 0).expect("flicker candidate");
        assert!(stable.score > flicker.score, "stable {} flicker {}", stable.score, flicker.score);
    }

    #[test]
    fn learn_report_is_sanitized_and_has_stub() {
        let mut other = learn_frame(vec![0xDE, 0xAD], 5);
        other.page = 0x0001;
        other.usage = 6;
        let a = LearnCapture { frames: vec![learn_frame(vec![3, 0, 82], 10), other], percent: 82, charging: false };
        let b = LearnCapture { frames: vec![learn_frame(vec![3, 0, 79], 10)], percent: 79, charging: true };
        let candidates = score_candidates(&a, &b);
        let best = candidates.first().expect("candidate");
        let profile = learn_profile(best, "1234:5678");
        let report = learn_report(&a, &b, &candidates, &profile);
        assert!(report.contains("1234:5678"));
        assert!(report.contains("percent_from"));
        assert!(!report.contains("DE AD"), "non-vendor frame leaked:\n{report}");
        assert!(!report.contains("\\\\?\\"), "device path leaked:\n{report}");
    }
}
