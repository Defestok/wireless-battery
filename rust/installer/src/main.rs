#![windows_subsystem = "windows"]
//! Setup and uninstaller for Wireless Battery. Installs for the current user only: it never asks
//! for administrator rights and only touches its own folder, Start menu entry and registry values.

mod install;
mod options;
mod system;
mod text;
mod ui;

use install::Target;
use options::Options;
use text::{Text, text};
use ui::{Button, Dialog};

const VERSION: &str = env!("SETUP_VERSION");
const DONE: i32 = 0;
const FAILED: i32 = 1;
const CANCELLED: i32 = 2;

fn main() {
    let mut options = Options::parse(std::env::args().skip(1));
    // The copy in the program folder is the uninstaller, also when it is started by hand.
    options.uninstall |= install::is_uninstaller();
    system::init_com();
    let words = text();
    let code = match (options.uninstall, options.silent) {
        (false, true) => silent_install(&options),
        (false, false) => guided_install(&options, words),
        (true, silent) => uninstall(&options, silent, words),
    };
    std::process::exit(code);
}

fn silent_install(options: &Options) -> i32 {
    let target = Target::choose(options.dir.clone());
    let installed = target.install();
    if options.restart {
        // After a failed update the previous version is still there: bring it back.
        let _ = target.start(installed.is_ok());
    }
    if installed.is_ok() { DONE } else { FAILED }
}

fn guided_install(options: &Options, words: &Text) -> i32 {
    const INSTALL: i32 = 101;
    const FOLDER: i32 = 102;
    let mut target = Target::choose(options.dir.clone());
    loop {
        let title = if target.exists() { words.update } else { words.install };
        let answer = Dialog {
            heading: &title.replace("{version}", VERSION),
            body: &words.about.replace("{folder}", &target.dir.display().to_string()),
            buttons: &[Button(INSTALL, if target.exists() { words.update_button } else { words.install_button }), Button(FOLDER, words.folder_button)],
            cancel: true,
            ..Default::default()
        }
        .show();
        match answer.button {
            FOLDER => {
                if let Some(folder) = ui::pick_folder(&target.dir) {
                    target = Target::in_picked_folder(folder);
                }
            }
            INSTALL => match ui::busy(words.working, || target.install()) {
                Ok(()) => break,
                Err(error) => ui::problem(words.install_failed, &error),
            },
            _ => return CANCELLED,
        }
    }
    let answer = Dialog { heading: words.installed, body: words.installed_body, checkbox: Some(words.start_now), ..Default::default() }.show();
    if answer.checked {
        let _ = target.start(false);
    }
    DONE
}

fn uninstall(options: &Options, silent: bool, words: &Text) -> i32 {
    const REMOVE: i32 = 101;
    let Some(target) = Target::installed(options.dir.clone()) else {
        if !silent {
            ui::problem(words.not_installed, "");
        }
        return FAILED;
    };
    if silent {
        return if target.remove().is_ok() { DONE } else { FAILED };
    }
    let answer = Dialog {
        heading: words.remove,
        body: &words.remove_body.replace("{folder}", &target.dir.display().to_string()),
        buttons: &[Button(REMOVE, words.remove_button)],
        cancel: true,
        ..Default::default()
    }
    .show();
    if answer.button != REMOVE {
        return CANCELLED;
    }
    match ui::busy(words.working, || target.remove()) {
        Ok(()) => {
            Dialog { heading: words.removed, ..Default::default() }.show();
            DONE
        }
        Err(error) => {
            ui::problem(words.remove_failed, &error);
            FAILED
        }
    }
}
