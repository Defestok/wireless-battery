#[path = "../res/resources.rs"]
mod resources;

use std::path::PathBuf;

/// The app and its license go into the setup as they are: plain, uncompressed resources that any
/// tool (and any virus scanner) can read. Build the app first, then this package.
fn main() {
    println!("cargo:rerun-if-env-changed=SETUP_APP");
    let here = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let app = std::env::var_os("SETUP_APP").map(PathBuf::from).unwrap_or_else(|| here.join("../target/release/wireless-battery.exe"));
    let license = here.join("../LICENSE");
    for file in [&app, &license] {
        assert!(file.is_file(), "missing {}: build the app first (cargo build --release in rust/), or set SETUP_APP", file.display());
        println!("cargo:rerun-if-changed={}", file.display());
    }
    let version = std::fs::read_to_string(here.join("../VERSION")).unwrap();
    println!("cargo:rustc-env=SETUP_VERSION={}", version.trim());
    // Not canonicalize: rc.exe does not take the \\?\ paths it returns.
    let [app, license] = [app, license].map(|file| std::path::absolute(file).unwrap());
    resources::embed(&here.join("../res"), "Wireless Battery Setup", "WirelessBattery-Setup", &[(101, &app), (102, &license)]);
}
