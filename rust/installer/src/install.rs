use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::system;

const PRODUCT: &str = "Wireless Battery";
const APP: &str = "WirelessBattery.exe";
const LICENSE: &str = "LICENSE";
const UNINSTALLER: &str = "Uninstall.exe";
/// The entry in "Installed apps". Same name as the one the Inno Setup installer (up to 2.2.1)
/// used, so an update replaces that entry instead of adding a second one.
const ENTRY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{D6195BA7-D34B-43F4-96B7-A0E34ED9AEBB}_is1";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Files only the earlier installers put next to the app.
const EARLIER_FILES: [&str; 5] = ["unins000.exe", "unins000.dat", "unins000.msg", "README.md", "WirelessBattery-Compat.exe"];
const EARLIER_SHORTCUT: &str = "Uninstall Wireless Battery.lnk";
const PAGE: &str = "https://github.com/cngksy/wireless-battery";

/// True when this program is the copy that was placed in the program folder.
pub fn is_uninstaller() -> bool {
    std::env::current_exe().is_ok_and(|exe| exe.file_name().is_some_and(|name| name.eq_ignore_ascii_case(UNINSTALLER)))
}

fn registered_dir() -> Option<PathBuf> {
    system::read_string(ENTRY, "InstallLocation").map(PathBuf::from).filter(|dir| dir.is_absolute())
}

/// Compares folders as Windows does: any case, with or without the closing backslash.
fn same_folder(a: &Path, b: &Path) -> bool {
    let plain = |path: &Path| path.to_string_lossy().trim_end_matches(['\\', '/']).replace('/', "\\").to_lowercase();
    plain(a) == plain(b)
}

/// A folder picked by hand gets its own subfolder, unless it already is one or holds the app.
fn program_folder(picked: PathBuf) -> PathBuf {
    let own = picked.file_name().is_some_and(|name| name.eq_ignore_ascii_case(PRODUCT));
    if own || picked.join(APP).is_file() { picked } else { picked.join(PRODUCT) }
}

pub struct Target {
    pub dir: PathBuf,
}

impl Target {
    /// The asked folder, else where the app is installed now, else the usual place.
    pub fn choose(asked: Option<PathBuf>) -> Self {
        let dir = asked.or_else(registered_dir).unwrap_or_else(|| system::local_app_data().join("Programs").join(PRODUCT));
        Self { dir }
    }

    pub fn in_picked_folder(folder: PathBuf) -> Self {
        Self { dir: program_folder(folder) }
    }

    /// The installed copy to remove: the one this uninstaller sits in, else the registered one.
    pub fn installed(asked: Option<PathBuf>) -> Option<Self> {
        let own = is_uninstaller().then(|| std::env::current_exe().ok()?.parent().map(Path::to_path_buf)).flatten();
        let dir = own.or(asked).or_else(registered_dir)?;
        (dir.join(APP).is_file() || dir.join(UNINSTALLER).is_file()).then_some(Self { dir })
    }

    pub fn exists(&self) -> bool {
        self.app().is_file()
    }

    fn app(&self) -> PathBuf {
        self.dir.join(APP)
    }

    pub fn start(&self, updated: bool) -> io::Result<()> {
        let mut app = std::process::Command::new(self.app());
        if updated {
            app.arg("--updated");
        }
        app.current_dir(&self.dir).spawn().map(drop)
    }

    pub fn install(&self) -> io::Result<()> {
        let first_time = registered_dir().is_none();
        std::fs::create_dir_all(&self.dir)?;
        system::close_app(&self.app());
        replace(&self.app(), system::resource(101)?)?;
        replace(&self.dir.join(LICENSE), system::resource(102)?)?;
        let myself = std::env::current_exe()?;
        let uninstaller = self.dir.join(UNINSTALLER);
        if !same_folder(&myself, &uninstaller) {
            replace(&uninstaller, &std::fs::read(&myself)?)?;
        }
        self.remove_earlier_installer();
        self.register(&uninstaller)?;
        let group = system::start_menu().join(PRODUCT);
        std::fs::create_dir_all(&group)?;
        system::create_shortcut(&group.join(format!("{PRODUCT}.lnk")), &self.app(), &self.dir)?;
        // Start with Windows is on for a new install. Later the choice belongs to the app's own
        // setting, so an update never turns it back on.
        if first_time && system::read_string(RUN, PRODUCT).is_none() {
            system::write_string(RUN, PRODUCT, &quoted(&self.app()))?;
        }
        Ok(())
    }

    fn register(&self, uninstaller: &Path) -> io::Result<()> {
        // Start clean: the entry may still hold values of the earlier installer.
        system::delete_key(ENTRY);
        let version = crate::VERSION;
        let remove = format!("{} --uninstall", quoted(uninstaller));
        for (name, value) in [
            ("DisplayName", PRODUCT.to_string()),
            ("DisplayVersion", version.to_string()),
            ("DisplayIcon", self.app().display().to_string()),
            ("Publisher", PRODUCT.to_string()),
            ("InstallLocation", self.dir.display().to_string()),
            ("InstallDate", system::today()),
            ("UninstallString", remove.clone()),
            ("QuietUninstallString", format!("{remove} /VERYSILENT")),
            ("URLInfoAbout", PAGE.to_string()),
            ("HelpLink", format!("{PAGE}/issues")),
            ("URLUpdateInfo", format!("{PAGE}/releases")),
        ] {
            system::write_string(ENTRY, name, &value)?;
        }
        let bytes: u64 = [APP, LICENSE, UNINSTALLER].iter().filter_map(|name| std::fs::metadata(self.dir.join(name)).ok()).map(|file| file.len()).sum();
        for (name, value) in [("NoModify", 1), ("NoRepair", 1), ("EstimatedSize", (bytes / 1024) as u32)] {
            system::write_dword(ENTRY, name, value)?;
        }
        Ok(())
    }

    /// Clears what the Inno Setup installer left, but only in a folder it really installed to.
    fn remove_earlier_installer(&self) {
        if !self.dir.join("unins000.dat").is_file() {
            return;
        }
        for name in EARLIER_FILES {
            let _ = std::fs::remove_file(self.dir.join(name));
        }
        let _ = std::fs::remove_file(system::start_menu().join(PRODUCT).join(EARLIER_SHORTCUT));
    }

    /// Removes what `install` put in place and nothing else: other files in the folder, the
    /// settings and the battery history stay.
    pub fn remove(&self) -> io::Result<()> {
        // Windows cannot remove a folder that is some program's current one.
        let _ = std::env::set_current_dir(std::env::temp_dir());
        system::close_app(&self.app());
        retry(|| match std::fs::remove_file(self.app()) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        })?;
        self.remove_earlier_installer();
        let _ = std::fs::remove_file(self.dir.join(LICENSE));
        self.remove_uninstaller();
        if system::read_string(RUN, PRODUCT).is_some_and(|command| command.eq_ignore_ascii_case(&quoted(&self.app()))) {
            system::delete_value(RUN, PRODUCT);
        }
        // Another copy may have been installed elsewhere since; then these belong to that one.
        if registered_dir().is_none_or(|dir| same_folder(&dir, &self.dir)) {
            system::delete_key(ENTRY);
            let group = system::start_menu().join(PRODUCT);
            let _ = std::fs::remove_file(group.join(format!("{PRODUCT}.lnk")));
            let _ = std::fs::remove_dir(group);
        }
        // Only succeeds on an empty folder.
        let _ = std::fs::remove_dir(&self.dir);
        Ok(())
    }

    /// A running program cannot be deleted, only moved: the uninstaller moves itself to the
    /// temporary folder, which Windows cleans up.
    fn remove_uninstaller(&self) {
        let uninstaller = self.dir.join(UNINSTALLER);
        if std::fs::remove_file(&uninstaller).is_err() {
            let _ = std::fs::rename(&uninstaller, std::env::temp_dir().join(format!("WirelessBattery-Uninstall-{}.exe", std::process::id())));
        }
    }
}

fn quoted(path: &Path) -> String {
    format!("\"{}\"", path.display())
}

/// Writes next to the old file and swaps the two in one step, so a failure leaves the old one.
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let fresh = path.with_extension("new");
    let swapped = (|| {
        let mut file = std::fs::File::create(&fresh)?;
        io::Write::write_all(&mut file, bytes)?;
        file.sync_all()?;
        drop(file);
        retry(|| std::fs::rename(&fresh, path))
    })();
    if swapped.is_err() {
        let _ = std::fs::remove_file(&fresh);
    }
    swapped
}

/// The app may need a moment to end, and a scanner may hold a new file: try for ten seconds.
fn retry(action: impl Fn() -> io::Result<()>) -> io::Result<()> {
    for _ in 0..40 {
        if action().is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    action()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_compare_like_windows_does() {
        assert!(same_folder(Path::new(r"C:\Apps\Wireless Battery\"), Path::new(r"c:\apps\wireless battery")));
        assert!(!same_folder(Path::new(r"C:\Apps\Wireless Battery"), Path::new(r"C:\Apps\Wireless Battery 2")));
    }

    #[test]
    fn picked_folder_gets_its_own_subfolder_once() {
        assert_eq!(program_folder(r"D:\Tools".into()), PathBuf::from(r"D:\Tools\Wireless Battery"));
        assert_eq!(program_folder(r"D:\Tools\wireless battery".into()), PathBuf::from(r"D:\Tools\wireless battery"));
    }

    #[test]
    fn replace_swaps_content_and_leaves_no_extra_file() {
        let dir = std::env::temp_dir().join(format!("wb-setup-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("app.exe");
        replace(&file, b"old").unwrap();
        replace(&file, b"new").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"new");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_app_is_inside_unchanged() {
        assert_eq!(&system::resource(101).unwrap()[..2], b"MZ");
        assert_eq!(system::resource(102).unwrap(), include_bytes!("../../LICENSE"));
    }
}
