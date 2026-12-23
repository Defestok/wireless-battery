use std::path::PathBuf;

/// What the command line asks for. The switches are the ones the app has always used to start its
/// updates (2.0.0 to 2.2.1 pass them), so installed copies can update to this setup.
#[derive(Debug, Default, PartialEq)]
pub struct Options {
    pub uninstall: bool,
    /// No windows at all: `/VERYSILENT`, `/SILENT` or `/S`.
    pub silent: bool,
    /// Start the app again after a silent update: `/AUTORESTART=1`.
    pub restart: bool,
    /// Install here: `/DIR=C:\...`. Relative paths are ignored.
    pub dir: Option<PathBuf>,
}

impl Options {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Self {
        let mut options = Self::default();
        for arg in args {
            let (name, value) = arg.split_once('=').unwrap_or((&arg, ""));
            match name.to_ascii_uppercase().as_str() {
                "/VERYSILENT" | "/SILENT" | "/S" => options.silent = true,
                "/AUTORESTART" => options.restart = value == "1",
                "/DIR" => options.dir = Some(PathBuf::from(value.trim_matches('"'))).filter(|dir| dir.is_absolute()),
                "--UNINSTALL" | "/UNINSTALL" => options.uninstall = true,
                // /SUPPRESSMSGBOXES and /NORESTART describe what this setup does anyway.
                _ => {}
            }
        }
        options
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Options {
        Options::parse(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn understands_what_the_published_updaters_send() {
        let options = parse(&["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/AUTORESTART=1", r"/DIR=C:\Users\A B\Programs\Wireless Battery"]);
        assert_eq!(options, Options { uninstall: false, silent: true, restart: true, dir: Some(r"C:\Users\A B\Programs\Wireless Battery".into()) });
    }

    #[test]
    fn plain_start_shows_the_window() {
        assert_eq!(parse(&[]), Options::default());
        assert_eq!(parse(&["/AUTORESTART=0", "/UNKNOWN"]), Options::default());
    }

    #[test]
    fn folder_must_be_absolute() {
        assert_eq!(parse(&[r"/dir=..\elsewhere"]).dir, None);
        assert_eq!(parse(&["/DIR="]).dir, None);
        assert_eq!(parse(&["/dir=\"D:\\Tools\""]).dir, Some(r"D:\Tools".into()));
    }

    #[test]
    fn uninstall_can_be_silent() {
        let options = parse(&["--uninstall", "/SILENT"]);
        assert!(options.uninstall && options.silent);
    }
}
