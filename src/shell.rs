//! Starting and stopping the Quickshell configs behind each theme.
use crate::theme::Theme;
use crate::util;
use anyhow::{Context, Result};

fn macshell_start() -> String {
    let local = util::home().join(".local/bin/macshell-start");
    if local.exists() { local.to_string_lossy().into_owned() } else { "macshell-start".into() }
}

pub fn stop(t: Theme) {
    match t {
        Theme::Mac => {
            // macshell-start restarts MacShell when it dies: stop the watchdog first
            util::quiet("pkill", &["-f", "macshell-start"]);
            util::quiet("qs", &["kill", "-c", "MacShell"]);
            util::quiet("qs", &["kill", "-c", "MacLock"]);
        }
        Theme::Windows | Theme::Ii => {
            util::quiet("qs", &["kill", "-c", "ii"]);
        }
    }
}

pub fn running(t: Theme) -> bool {
    match t {
        Theme::Mac => util::quiet("pgrep", &["-f", "qs -c MacShell"]),
        Theme::Windows | Theme::Ii => util::quiet("pgrep", &["-f", "qs -c ii"]),
    }
}

pub fn start(t: Theme) -> Result<()> {
    if running(t) {
        return Ok(());
    }
    match t {
        Theme::Mac => {
            if util::which("awww-daemon") {
                util::spawn_detached("awww-daemon", &[])?;
            }
            util::spawn_detached("sh", &[&macshell_start()])
        }
        Theme::Windows | Theme::Ii => {
            set_panel_family(if t == Theme::Windows { "waffle" } else { "ii" })?;
            util::spawn_detached("qs", &["-c", "ii"])
        }
    }
}

/// illogical-impulse draws Windows 11 ("waffle") or its own panels depending on this key.
fn set_panel_family(family: &str) -> Result<()> {
    let path = util::config().join("illogical-impulse/config.json");
    let Ok(text) = std::fs::read_to_string(&path) else { return Ok(()) };
    let mut v: serde_json::Value = serde_json::from_str(&text).with_context(|| format!("{} inválido", path.display()))?;
    if v["panelFamily"] == family {
        return Ok(());
    }
    v["panelFamily"] = family.into();
    let tmp = path.with_extension("json.ptheme-tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&v)? + "\n")?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

/// Lock screen of the active theme (hypridle's lock_cmd and the lock key call this).
pub fn lock(t: Theme) -> Result<()> {
    let maclock = util::config().join("quickshell/MacLock/lock-via-ipc.sh");
    let ok = match t {
        Theme::Mac if maclock.exists() => util::quiet("sh", &[&maclock.to_string_lossy()]),
        Theme::Windows | Theme::Ii if running(t) => {
            util::quiet("hyprctl", &["dispatch", "hl.dsp.global(\"quickshell:lock\")"])
        }
        _ => false,
    };
    if !ok {
        util::run("hyprlock", &[])?;
    }
    Ok(())
}

/// Runs ~/.config/ptheme/hooks/<event>-<theme> when it exists, for machine-specific extras (wallpaper daemons...).
pub fn hook(event: &str, t: Theme) {
    let h = util::state_dir().join("hooks").join(format!("{event}-{t}"));
    if h.is_file() {
        util::quiet("sh", &[&h.to_string_lossy()]);
    }
}
