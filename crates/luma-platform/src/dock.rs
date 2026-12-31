//! Keeps the macOS Dock out of sight while luma is the shell.
//!
//! The Dock cannot be switched off (it also runs Mission Control), so it is set
//! to auto-hide with a delay long enough that it never slides in. The settings
//! it had are saved to a file first and put back from that file.

use std::fs;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

const DOMAIN: &str = "com.apple.dock";
/// Seconds the pointer must rest at the screen edge before the Dock appears.
const NEVER: &str = "1000";

/// The two settings luma changes. `None` means the key was not set.
#[derive(Debug, PartialEq)]
struct Settings {
    autohide: Option<String>,
    delay: Option<String>,
}

impl Settings {
    fn to_text(&self) -> String {
        let line = |v: &Option<String>| v.clone().unwrap_or_default();
        format!("{}\n{}\n", line(&self.autohide), line(&self.delay))
    }

    fn from_text(text: &str) -> Self {
        let mut lines = text.lines().map(|l| (!l.is_empty()).then(|| l.to_owned()));
        Self {
            autohide: lines.next().flatten(),
            delay: lines.next().flatten(),
        }
    }
}

fn read(key: &str) -> io::Result<Option<String>> {
    let output = Command::new("/usr/bin/defaults")
        .args(["read", DOMAIN, key])
        .output()?;
    // `defaults` fails when the key is not set.
    Ok(output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned()))
}

fn write(key: &str, kind: &str, value: Option<&str>) -> io::Result<()> {
    let mut command = Command::new("/usr/bin/defaults");
    match value {
        Some(value) => command.args(["write", DOMAIN, key, kind, value]),
        None => command.args(["delete", DOMAIN, key]),
    };
    let output = command.output()?;
    // Deleting a key that is already absent is fine.
    if output.status.success() || value.is_none() {
        Ok(())
    } else {
        Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

/// The Dock reads its settings when it starts.
fn restart() -> io::Result<()> {
    Command::new("/usr/bin/killall").arg("Dock").output()?;
    Ok(())
}

/// Hides the Dock, first saving its settings to `backup`.
pub fn hide(backup: &Path) -> io::Result<()> {
    // An existing backup holds the real originals (luma did not get to restore
    // them), so it must not be replaced with the hidden state.
    if !backup.exists() {
        let original = Settings {
            autohide: read("autohide")?,
            delay: read("autohide-delay")?,
        };
        if let Some(dir) = backup.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(backup, original.to_text())?;
    }
    write("autohide", "-bool", Some("true"))?;
    write("autohide-delay", "-float", Some(NEVER))?;
    restart()
}

/// Puts back what `hide` saved. Does nothing when there is no backup.
pub fn restore(backup: &Path) -> io::Result<()> {
    let text = match fs::read_to_string(backup) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    let original = Settings::from_text(&text);
    // `defaults read` prints booleans as 1 and 0.
    let autohide = original
        .autohide
        .map(|v| if v == "1" { "true" } else { "false" });
    write("autohide", "-bool", autohide)?;
    write("autohide-delay", "-float", original.delay.as_deref())?;
    fs::remove_file(backup)?;
    restart()
}

/// Starts a helper that runs `luma --restore-dock` once this process is gone,
/// however it ended: quit, crash, `kill` or Ctrl+C.
pub fn restore_on_exit() -> io::Result<()> {
    let script = r#"while kill -0 "$0" 2>/dev/null; do sleep 1; done; exec "$1" --restore-dock"#;
    Command::new("/bin/sh")
        .args(["-c", script])
        .arg(std::process::id().to_string())
        .arg(std::env::current_exe()?)
        // Its own group, so Ctrl+C in luma's terminal does not stop it.
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_keeps_unset_keys_unset() {
        for settings in [
            Settings {
                autohide: None,
                delay: None,
            },
            Settings {
                autohide: Some("1".into()),
                delay: None,
            },
            Settings {
                autohide: None,
                delay: Some("0.5".into()),
            },
        ] {
            assert_eq!(Settings::from_text(&settings.to_text()), settings);
        }
    }
}
