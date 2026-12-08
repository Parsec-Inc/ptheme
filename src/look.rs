//! App appearance: per-theme snapshots of the Qt/GTK/font files plus the GNOME interface settings,
//! and the keys each theme forces on top (GTK theme, icons, cursor, font, Kvantum).
use crate::theme::{Look, Theme};
use crate::util;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Files under ~/.config that make up a theme's app look.
pub const FILES: [&str; 6] = [
    "kdeglobals",
    "qt5ct/qt5ct.conf",
    "qt6ct/qt6ct.conf",
    "Kvantum/kvantum.kvconfig",
    "fontconfig/fonts.conf",
    "gtk-4.0",
];
const DCONF: &str = "/org/gnome/desktop/interface/";

fn profile(t: Theme) -> PathBuf {
    util::state_dir().join(t.name())
}

pub fn has_profile(t: Theme) -> bool {
    profile(t).join("interface.dconf").exists()
}

/// Saves the live look into theme `t`'s snapshot (copy first, then swap, so a failed copy keeps the old snapshot).
pub fn save(t: Theme) -> Result<()> {
    let dir = profile(t);
    for f in FILES {
        let live = util::config().join(f);
        if !util::exists(&live) {
            continue;
        }
        let dst = dir.join(f);
        let tmp = dir.join(format!("{f}.tmp"));
        std::fs::create_dir_all(dst.parent().unwrap())?;
        util::remove(&tmp)?;
        util::copy_tree(&live, &tmp)?;
        util::remove(&dst)?;
        std::fs::rename(&tmp, &dst)?;
    }
    let dump = util::output("dconf", &["dump", DCONF]).context("dconf dump falhou")?;
    std::fs::write(dir.join("interface.dconf"), dump)?;
    Ok(())
}

/// Puts theme `t`'s snapshot live, then forces its look.
pub fn load(t: Theme) -> Result<()> {
    let dir = profile(t);
    for f in FILES {
        let snap = dir.join(f);
        if !util::exists(&snap) {
            continue;
        }
        let live = util::config().join(f);
        std::fs::create_dir_all(live.parent().unwrap())?;
        util::remove(&live)?;
        util::copy_tree(&snap, &live)?;
    }
    if let Ok(dump) = std::fs::read_to_string(dir.join("interface.dconf")) {
        util::quiet("dconf", &["reset", "-f", DCONF]);
        let mut child = std::process::Command::new("dconf")
            .args(["load", DCONF])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .context("dconf load")?;
        use std::io::Write;
        child.stdin.take().unwrap().write_all(dump.as_bytes())?;
        child.wait()?;
    }
    if let Some(look) = t.look() {
        force(&look)?;
    }
    Ok(())
}

fn gset(key: &str, value: &str) {
    util::quiet("gsettings", &["set", "org.gnome.desktop.interface", key, value]);
}

pub fn cursor() -> String {
    util::output("gsettings", &["get", "org.gnome.desktop.interface", "cursor-theme"])
        .map(|s| s.trim().trim_matches('\'').to_string())
        .unwrap_or_else(|| "Adwaita".into())
}

fn force(l: &Look) -> Result<()> {
    gset("gtk-theme", l.gtk);
    gset("icon-theme", l.icons);
    gset("cursor-theme", l.cursor);
    gset("font-name", l.font);
    gset("color-scheme", "prefer-dark");
    let c = util::config();
    edit_ini(&c.join("kdeglobals"), "Icons", "Theme", l.icons)?;
    edit_ini(&c.join("kdeglobals"), "KDE", "widgetStyle", "kvantum")?;
    for f in ["qt5ct/qt5ct.conf", "qt6ct/qt6ct.conf"] {
        edit_ini(&c.join(f), "Appearance", "icon_theme", l.icons)?;
        edit_ini(&c.join(f), "Appearance", "style", "kvantum")?;
    }
    edit_ini(&c.join("Kvantum/kvantum.kvconfig"), "General", "theme", l.kvantum)?;
    link_gtk4(l.gtk)
}

/// libadwaita (GTK 4) apps only follow a theme through ~/.config/gtk-4.0: point it at the theme's own gtk-4.0 folder.
fn link_gtk4(gtk: &str) -> Result<()> {
    let src = [util::home().join(".themes"), util::home().join(".local/share/themes"), PathBuf::from("/usr/share/themes")]
        .into_iter()
        .map(|d| d.join(gtk).join("gtk-4.0"))
        .find(|d| d.join("gtk.css").exists());
    let Some(src) = src else { return Ok(()) };
    let dst = util::config().join("gtk-4.0");
    util::remove(&dst)?;
    std::fs::create_dir_all(&dst)?;
    for f in ["gtk.css", "gtk-dark.css", "assets"] {
        if src.join(f).exists() {
            std::os::unix::fs::symlink(src.join(f), dst.join(f))?;
        }
    }
    Ok(())
}

/// Sets `key=value` inside `[section]` of an INI file, adding the section or key when missing.
pub fn edit_ini(path: &Path, section: &str, key: &str, value: &str) -> Result<()> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    std::fs::create_dir_all(path.parent().unwrap())?;
    std::fs::write(path, set_ini(&text, section, key, value))?;
    Ok(())
}

pub fn set_ini(text: &str, section: &str, key: &str, value: &str) -> String {
    let header = format!("[{section}]");
    let mut out: Vec<String> = Vec::new();
    let (mut in_sec, mut seen_sec, mut done) = (false, false, false);
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            if in_sec && !done {
                // key was missing: add it at the end of the section, before trailing blank lines
                let at = out.iter().rposition(|l| !l.trim().is_empty()).map_or(out.len(), |i| i + 1);
                out.insert(at, format!("{key}={value}"));
                done = true;
            }
            in_sec = t == header;
            seen_sec |= in_sec;
        } else if in_sec && !done && t.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            out.push(format!("{key}={value}"));
            done = true;
            continue;
        }
        out.push(line.to_string());
    }
    if !done {
        if !seen_sec {
            if out.last().is_some_and(|l| !l.trim().is_empty()) {
                out.push(String::new());
            }
            out.push(header);
        }
        out.push(format!("{key}={value}"));
    }
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::set_ini;

    #[test]
    fn replaces_only_in_section() {
        let s = "[Icons]\nTheme=a\n\n[Sounds]\nTheme=freedesktop\n";
        assert_eq!(set_ini(s, "Icons", "Theme", "b"), "[Icons]\nTheme=b\n\n[Sounds]\nTheme=freedesktop\n");
    }

    #[test]
    fn adds_missing_key_and_section() {
        let s = "[KDE]\nfoo=1\n\n[Icons]\nTheme=a\n";
        assert_eq!(set_ini(s, "KDE", "widgetStyle", "kvantum"), "[KDE]\nfoo=1\nwidgetStyle=kvantum\n\n[Icons]\nTheme=a\n");
        assert_eq!(set_ini("", "General", "theme", "X"), "[General]\ntheme=X\n");
        assert_eq!(set_ini("[A]\nk=1\n", "General", "theme", "X"), "[A]\nk=1\n\n[General]\ntheme=X\n");
    }
}
