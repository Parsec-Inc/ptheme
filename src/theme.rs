use crate::util;
use anyhow::{Result, bail};
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Mac,
    Windows,
    Ii,
}

pub const ALL: [Theme; 3] = [Theme::Mac, Theme::Windows, Theme::Ii];

/// The app look a theme forces on top of its snapshot. `None` (illogical-impulse) keeps whatever the user had.
pub struct Look {
    pub gtk: &'static str,
    pub icons: &'static str,
    pub cursor: &'static str,
    pub font: &'static str,
    pub kvantum: &'static str,
}

impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Theme::Mac => "mac",
            Theme::Windows => "windows",
            Theme::Ii => "ii",
        }
    }

    pub fn parse(s: &str) -> Result<Theme> {
        match s {
            "mac" | "macos" => Ok(Theme::Mac),
            "windows" | "win" | "win11" => Ok(Theme::Windows),
            "ii" | "illogical-impulse" => Ok(Theme::Ii),
            _ => bail!("tema desconhecido: {s} (use mac, windows ou ii)"),
        }
    }

    pub fn next(self) -> Theme {
        match self {
            Theme::Mac => Theme::Windows,
            Theme::Windows => Theme::Ii,
            Theme::Ii => Theme::Mac,
        }
    }

    pub fn look(self) -> Option<Look> {
        match self {
            Theme::Mac => Some(Look {
                gtk: "WhiteSur-Dark",
                icons: "WhiteSur-dark",
                cursor: "macOS",
                font: "Inter 11",
                kvantum: "WhiteSurDark",
            }),
            Theme::Windows => Some(Look {
                gtk: "Fluent-round-Dark",
                icons: "Fluent-dark",
                cursor: "Fluent-dark-cursors",
                font: "Noto Sans 10",
                kvantum: "FluentDark",
            }),
            Theme::Ii => None,
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Theme::Mac => "macOS: MacShell + WhiteSur + cursor macOS + Inter",
            Theme::Windows => "Windows 11: waffle do illogical-impulse + Fluent + Noto Sans",
            Theme::Ii => "illogical-impulse com o visual que você já tinha",
        }
    }
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.name())
    }
}

pub fn current_file() -> std::path::PathBuf {
    util::state_dir().join("current")
}

pub fn current() -> Option<Theme> {
    let s = std::fs::read_to_string(current_file()).ok()?;
    Theme::parse(s.trim()).ok()
}

pub fn set_current(t: Theme) -> Result<()> {
    std::fs::create_dir_all(util::state_dir())?;
    std::fs::write(current_file(), format!("{t}\n"))?;
    Ok(())
}

/// Guesses the running theme on a machine ptheme has not managed yet.
pub fn detect() -> Theme {
    if util::quiet("pgrep", &["-f", "qs -c MacShell"]) {
        return Theme::Mac;
    }
    let cfg = util::config().join("illogical-impulse/config.json");
    let waffle = std::fs::read_to_string(cfg)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .is_some_and(|v| v["panelFamily"] == "waffle");
    if waffle { Theme::Windows } else { Theme::Ii }
}
