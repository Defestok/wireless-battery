use std::ffi::c_void;

use serde_json::Value;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

const REPO: &str = "cngksy/wireless-battery";
const INSTALLER: &str = "WirelessBattery-Setup.exe";
/// Only the release description (JSON) is fetched.
const MAX_BODY: usize = 4 * 1024 * 1024;

pub struct Release { pub version: String, page: String }

fn version(value: &str) -> Option<[u32; 3]> {
    let pieces: Vec<_> = value.trim_start_matches(['v', 'V']).split('.').collect();
    if !(2..=3).contains(&pieces.len()) || pieces.iter().any(|part| part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit())) { return None }
    let mut result = [0; 3];
    for (index, piece) in pieces.into_iter().enumerate() { result[index] = piece.parse().ok()?; }
    Some(result)
}

fn parse_release(release: &Value) -> Option<Release> {
    if release["draft"].as_bool() != Some(false) || release["prerelease"].as_bool() != Some(false) { return None }
    let tag = release["tag_name"].as_str()?;
    if version(tag)? <= version(env!("CARGO_PKG_VERSION"))? { return None }
    let assets = release["assets"].as_array()?;
    // Announce a release only once its installer is really there.
    let expected = format!("https://github.com/{REPO}/releases/download/{tag}/{INSTALLER}");
    if !assets.iter().any(|asset| asset["name"].as_str() == Some(INSTALLER) && asset["browser_download_url"].as_str() == Some(&expected)) { return None }
    Some(Release { version: tag.to_owned(), page: format!("https://github.com/{REPO}/releases/tag/{tag}") })
}

pub fn check() -> Result<Option<Release>, String> {
    let answer = http_get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))?;
    let release = serde_json::from_slice(&answer).map_err(|error| error.to_string())?;
    Ok(parse_release(&release))
}

/// Opens the release page in the user's browser. The app never downloads or runs an installer
/// itself: the user downloads Setup from GitHub like any other file, so Windows can check it.
pub fn open_release_page(release: &Release) -> Result<(), String> {
    let result = unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(release.page.as_str()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
    };
    // ShellExecuteW reports success as a value above 32.
    if result.0 as isize > 32 { Ok(()) } else { Err(format!("Could not open {}", release.page)) }
}

// WinHTTP transport based on Ferloom's GPL-3.0-or-later updater.
struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

/// Hosts a download may be redirected to (GitHub's API, pages and release file servers).
pub fn trusted_host(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    h == "github.com" || h == "api.github.com" || h.ends_with(".githubusercontent.com") || h == "githubusercontent.com"
}

/// HTTPS GET. Redirects are followed by WinHTTP but never to plain HTTP, and the final address
/// must be on one of GitHub's hosts. Errors on non-200 answers and on bodies over MAX_BODY.
pub fn http_get(url: &str) -> Result<Vec<u8>, String> {
    let rest = url.strip_prefix("https://").ok_or("only https URLs are used")?;
    let (host, path) = rest.split_once('/').map(|(h, p)| (h, format!("/{p}"))).unwrap_or((rest, "/".into()));
    if !trusted_host(host) {
        return Err(format!("{host} is not one of GitHub's hosts"));
    }
    unsafe {
        let session = Handle(WinHttpOpen(
            &HSTRING::from(format!("WirelessBattery/{}", env!("CARGO_PKG_VERSION"))),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ));
        if session.0.is_null() {
            return Err("WinHTTP is not available".into());
        }
        let _ = WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 30_000);
        // Never follow a redirect from HTTPS to HTTP (also WinHTTP's default; set explicitly).
        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
        let _ = WinHttpSetOption(Some(session.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&policy.to_le_bytes()));
        let connect = Handle(WinHttpConnect(session.0, &HSTRING::from(host), 443, 0));
        if connect.0.is_null() {
            return Err(format!("cannot reach {host}"));
        }
        let request = Handle(WinHttpOpenRequest(
            connect.0,
            &HSTRING::from("GET"),
            &HSTRING::from(path.as_str()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() {
            return Err("cannot create the request".into());
        }
        let headers: Vec<u16> = "Accept: application/vnd.github+json\r\n".encode_utf16().collect();
        let _ = WinHttpAddRequestHeaders(request.0, &headers, WINHTTP_ADDREQ_FLAG_ADD);
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(|e| format!("no connection ({})", e.message()))?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|e| format!("no answer ({})", e.message()))?;
        // Where the redirects ended.
        let mut buf = vec![0u16; 2048];
        let mut len = (buf.len() * 2) as u32;
        WinHttpQueryOption(request.0, WINHTTP_OPTION_URL, Some(buf.as_mut_ptr().cast()), &mut len).map_err(|e| e.to_string())?;
        {
            let final_url = String::from_utf16_lossy(&buf[..(len as usize / 2).min(buf.len())]);
            let final_url = final_url.trim_end_matches('\0');
            let ok = final_url.strip_prefix("https://").and_then(|r| r.split(['/', ':']).next()).is_some_and(trusted_host);
            if !ok {
                return Err(format!("the download was redirected to an unexpected address ({final_url})"));
            }
        }
        let mut status = 0u32;
        let mut len = 4u32;
        let mut index = 0u32;
        let _ = WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut c_void),
            &mut len,
            &mut index,
        );
        if status != 200 {
            return Err(if status == 404 { "no release found".into() } else { format!("HTTP {status}") });
        }
        let mut body = Vec::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(request.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut read).map_err(|e| e.message().to_string())?;
            if read == 0 {
                break;
            }
            if body.len() + read as usize > MAX_BODY {
                return Err("the download is far larger than expected - stopped".into());
            }
            body.extend_from_slice(&buf[..read as usize]);
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn release(tag: &str, asset_url: &str) -> Value {
        json!({ "draft": false, "prerelease": false, "tag_name": tag,
            "assets": [{ "name": INSTALLER, "browser_download_url": asset_url }] })
    }

    #[test]
    fn newer_release_points_to_its_official_page() {
        let url = format!("https://github.com/{REPO}/releases/download/v99.0.0/{INSTALLER}");
        let found = parse_release(&release("v99.0.0", &url)).unwrap();
        assert_eq!(found.version, "v99.0.0");
        assert_eq!(found.page, format!("https://github.com/{REPO}/releases/tag/v99.0.0"));
    }

    #[test]
    fn older_incomplete_or_odd_releases_are_ignored() {
        let url = |tag: &str| format!("https://github.com/{REPO}/releases/download/{tag}/{INSTALLER}");
        assert!(parse_release(&release("v0.0.1", &url("v0.0.1"))).is_none());
        assert!(parse_release(&release("v99.0.0", "https://example.com/setup.exe")).is_none());
        // The tag becomes part of an address that is opened, so only plain version numbers pass.
        assert!(parse_release(&release("v99.0.0&x", &url("v99.0.0&x"))).is_none());
    }
}
