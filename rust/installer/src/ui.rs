//! Windows' own task dialogs: they follow the user's font, scaling and screen reader.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, S_FALSE, S_OK, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::Shell::{
    FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{IDCLOSE, SendMessageW};
use windows::core::{HRESULT, HSTRING, PCWSTR, w};

/// Button number and label. A second line in the label becomes its description.
pub struct Button<'a>(pub i32, pub &'a str);

#[derive(Default)]
pub struct Dialog<'a> {
    pub heading: &'a str,
    pub body: &'a str,
    pub buttons: &'a [Button<'a>],
    /// Offer Cancel instead of Close.
    pub cancel: bool,
    /// A box that starts ticked.
    pub checkbox: Option<&'a str>,
    pub error: bool,
}

#[derive(Default)]
pub struct Answer {
    pub button: i32,
    pub checked: bool,
}

/// The app's own icon, resource number 1 (a number passed as a pointer, not an address).
#[allow(clippy::manual_dangling_ptr)]
const APP_ICON: PCWSTR = PCWSTR(1 as *const u16);

fn config() -> TASKDIALOGCONFIG {
    let mut config = TASKDIALOGCONFIG { cbSize: size_of::<TASKDIALOGCONFIG>() as u32, pszWindowTitle: w!("Wireless Battery"), ..Default::default() };
    config.hInstance = unsafe { GetModuleHandleW(None) }.unwrap_or_default().into();
    config.Anonymous1.pszMainIcon = APP_ICON;
    config
}

impl Dialog<'_> {
    pub fn show(&self) -> Answer {
        let (heading, body, checkbox) = (HSTRING::from(self.heading), HSTRING::from(self.body), HSTRING::from(self.checkbox.unwrap_or_default()));
        let labels: Vec<HSTRING> = self.buttons.iter().map(|button| HSTRING::from(button.1)).collect();
        let buttons: Vec<TASKDIALOG_BUTTON> =
            self.buttons.iter().zip(&labels).map(|(button, label)| TASKDIALOG_BUTTON { nButtonID: button.0, pszButtonText: PCWSTR(label.as_ptr()) }).collect();

        let mut config = config();
        config.pszMainInstruction = PCWSTR(heading.as_ptr());
        config.pszContent = PCWSTR(body.as_ptr());
        config.dwCommonButtons = if self.cancel { TDCBF_CANCEL_BUTTON } else { TDCBF_CLOSE_BUTTON };
        // Collected first: the struct is packed, so its fields cannot be changed in place.
        let mut flags = TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT;
        if !buttons.is_empty() {
            flags |= TDF_USE_COMMAND_LINKS;
            config.cButtons = buttons.len() as u32;
            config.pButtons = buttons.as_ptr();
        }
        if self.checkbox.is_some() {
            flags |= TDF_VERIFICATION_FLAG_CHECKED;
            config.pszVerificationText = PCWSTR(checkbox.as_ptr());
        }
        config.dwFlags = flags;
        if self.error {
            config.Anonymous1.pszMainIcon = TD_ERROR_ICON;
        }
        let mut answer = Answer::default();
        let mut checked = Default::default();
        unsafe {
            let _ = TaskDialogIndirect(&config, Some(&mut answer.button), None, Some(&mut checked));
        }
        answer.checked = checked.as_bool();
        answer
    }
}

pub fn problem(heading: &str, detail: impl ToString) {
    Dialog { heading, body: &detail.to_string(), error: true, ..Default::default() }.show();
}

/// Runs `work` while a small window shows that something happens.
pub fn busy<T: Send>(heading: &str, work: impl FnOnce() -> T + Send) -> T {
    let done = AtomicBool::new(false);
    let heading = HSTRING::from(heading);
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let result = work();
            done.store(true, Ordering::Release);
            result
        });
        let mut config = config();
        config.pszMainInstruction = PCWSTR(heading.as_ptr());
        config.dwCommonButtons = TDCBF_CLOSE_BUTTON;
        config.dwFlags = TDF_SHOW_MARQUEE_PROGRESS_BAR | TDF_CALLBACK_TIMER;
        config.pfCallback = Some(busy_callback);
        config.lpCallbackData = &raw const done as isize;
        unsafe {
            let _ = TaskDialogIndirect(&config, None, None, None);
        }
        worker.join().unwrap()
    })
}

unsafe extern "system" fn busy_callback(window: HWND, event: TASKDIALOG_NOTIFICATIONS, _: WPARAM, _: LPARAM, data: isize) -> HRESULT {
    let done = unsafe { &*(data as *const AtomicBool) }.load(Ordering::Acquire);
    let send = |message: TASKDIALOG_MESSAGES, wparam: usize, lparam: isize| unsafe {
        SendMessageW(window, message.0 as u32, Some(WPARAM(wparam)), Some(LPARAM(lparam)));
    };
    let close = IDCLOSE.0 as usize;
    match event {
        TDN_CREATED => {
            send(TDM_SET_PROGRESS_BAR_MARQUEE, 1, 0);
            send(TDM_ENABLE_BUTTON, close, 0);
        }
        TDN_TIMER if done => {
            send(TDM_ENABLE_BUTTON, close, 1);
            send(TDM_CLICK_BUTTON, close, 0);
        }
        // The window stays until the work is finished.
        TDN_BUTTON_CLICKED if !done => return S_FALSE,
        _ => {}
    }
    S_OK
}

pub fn pick_folder(current: &Path) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        dialog.SetOptions(dialog.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        // Open at the nearest folder that exists already.
        if let Some(start) = current.ancestors().find(|folder| folder.is_dir())
            && let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(start), None)
        {
            let _ = dialog.SetFolder(&item);
        }
        dialog.Show(None).ok()?;
        let path = dialog.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let folder = path.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(path.0.cast()));
        folder.filter(|folder| folder.is_absolute())
    }
}
