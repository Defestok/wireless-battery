//! The few Windows calls the setup needs.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE, LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile,
};
use windows::Win32::System::LibraryLoader::{FindResourceW, LoadResource, LockResource, SizeofResource};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::{OpenMutexW, OpenProcess, PROCESS_SYNCHRONIZE, SYNCHRONIZATION_SYNCHRONIZE, WaitForSingleObject};
use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, FOLDERID_Programs, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId, PostMessageW, WM_CLOSE};
use windows::core::{GUID, HSTRING, Interface, PCWSTR, w};

pub fn init_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

fn known_folder(id: &GUID, fallback: &str) -> PathBuf {
    unsafe {
        match SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) {
            Ok(path) => {
                let folder = path.to_string().unwrap_or_default();
                CoTaskMemFree(Some(path.0.cast()));
                PathBuf::from(folder)
            }
            Err(_) => PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join(fallback),
        }
    }
}

pub fn local_app_data() -> PathBuf {
    known_folder(&FOLDERID_LocalAppData, r"AppData\Local")
}

pub fn start_menu() -> PathBuf {
    known_folder(&FOLDERID_Programs, r"AppData\Roaming\Microsoft\Windows\Start Menu\Programs")
}

/// A file stored in this program (RCDATA), as it was at build time.
pub fn resource(id: u16) -> io::Result<&'static [u8]> {
    const RCDATA: PCWSTR = PCWSTR(10 as *const u16);
    unsafe {
        let found = FindResourceW(None, PCWSTR(id as usize as *const u16), RCDATA);
        if found.is_invalid() {
            return Err(io::Error::last_os_error());
        }
        let size = SizeofResource(None, found) as usize;
        let data = LockResource(LoadResource(None, found)?) as *const u8;
        if data.is_null() || size == 0 {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
        }
        // Resources stay mapped as long as the program runs.
        Ok(std::slice::from_raw_parts(data, size))
    }
}

pub fn read_string(key: &str, name: &str) -> Option<String> {
    let mut buffer = vec![0u16; 2048];
    let mut size = (buffer.len() * 2) as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), RRF_RT_REG_SZ, None, Some(buffer.as_mut_ptr().cast()), Some(&mut size)) }.ok().ok()?;
    let end = buffer.iter().position(|&unit| unit == 0)?;
    Some(String::from_utf16_lossy(&buffer[..end]))
}

fn write(key: &str, name: &str, kind: u32, data: &[u8]) -> io::Result<()> {
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), kind, Some(data.as_ptr().cast()), data.len() as u32) }.ok()?;
    Ok(())
}

pub fn write_string(key: &str, name: &str, value: &str) -> io::Result<()> {
    let data: Vec<u8> = value.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    write(key, name, REG_SZ.0, &data)
}

pub fn write_dword(key: &str, name: &str, value: u32) -> io::Result<()> {
    write(key, name, REG_DWORD.0, &value.to_le_bytes())
}

pub fn delete_value(key: &str, name: &str) {
    let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name)) };
}

pub fn delete_key(key: &str) {
    let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(key)) };
}

pub fn today() -> String {
    let now = unsafe { GetLocalTime() };
    format!("{:04}{:02}{:02}", now.wYear, now.wMonth, now.wDay)
}

pub fn create_shortcut(link: &Path, program: &Path, folder: &Path) -> io::Result<()> {
    init_com(); // Also runs on the worker thread.
    unsafe {
        let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        shell.SetPath(&HSTRING::from(program))?;
        shell.SetWorkingDirectory(&HSTRING::from(folder))?;
        shell.cast::<IPersistFile>()?.Save(&HSTRING::from(link), true)?;
    }
    Ok(())
}

fn app_runs() -> bool {
    match unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!("Local\\WirelessBatteryMonitor")) } {
        Ok(mutex) => {
            unsafe {
                let _ = CloseHandle(mutex);
            }
            true
        }
        Err(_) => false,
    }
}

fn wait_for(process: HANDLE, limit: Duration) {
    unsafe {
        WaitForSingleObject(process, limit.as_millis() as u32);
        let _ = CloseHandle(process);
    }
}

/// Asks a running copy (installed or portable) to close, the same way its own Exit does, and waits
/// until it has. `installed` is the copy about to be replaced.
pub fn close_app(installed: &Path) {
    if !app_runs() {
        return;
    }
    unsafe {
        if let Ok(window) = FindWindowW(w!("WirelessBatteryController"), None) {
            let mut id = 0;
            GetWindowThreadProcessId(window, Some(&mut id));
            let process = OpenProcess(PROCESS_SYNCHRONIZE, false, id);
            let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
            if let Ok(process) = process {
                wait_for(process, Duration::from_secs(10));
            }
        }
    }
    // The 1.x versions have no such window, but understand --exit.
    if app_runs() && installed.is_file() {
        let _ = std::process::Command::new(installed).arg("--exit").spawn();
    }
    let started = Instant::now();
    while app_runs() && started.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(100));
    }
}
