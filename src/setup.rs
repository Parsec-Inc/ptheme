//! `ptheme setup` / `ptheme doctor`: what each theme needs, installing what is missing, and the Hyprland wiring.
use crate::theme::{self, Theme};
use crate::{look, util};
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

const CURSOR_URL: &str = "https://github.com/ful1e5/apple_cursor/releases/download/v2.0.1/macOS.tar.xz";

#[derive(Clone, Copy)]
enum Pm {
    Dnf,
    Pacman,
    Apt,
}

fn pm() -> Option<Pm> {
    if util::which("dnf") {
        Some(Pm::Dnf)
    } else if util::which("pacman") {
        Some(Pm::Pacman)
    } else if util::which("apt-get") {
        Some(Pm::Apt)
    } else {
        None
    }
}

/// System packages: (dnf, pacman, apt) names.
fn packages(t: Theme) -> Vec<[&'static str; 3]> {
    let mut v = vec![
        ["git", "git", "git"],
        ["curl", "curl", "curl"],
        ["sassc", "sassc", "sassc"],
        ["kvantum", "kvantum", "qt-style-kvantum"],
        ["qt5ct", "qt5ct", "qt5ct"],
        ["qt6ct", "qt6ct", "qt6ct"],
    ];
    match t {
        Theme::Mac => v.push(["rsms-inter-fonts", "inter-font", "fonts-inter"]),
        Theme::Windows => v.push(["google-noto-sans-fonts", "noto-fonts", "fonts-noto-core"]),
        Theme::Ii => {}
    }
    v
}

fn pkg_installed(pm: Pm, name: &str) -> bool {
    match pm {
        Pm::Dnf => util::quiet("rpm", &["-q", name]),
        Pm::Pacman => util::quiet("pacman", &["-Q", name]),
        Pm::Apt => util::quiet("dpkg", &["-s", name]),
    }
}

fn missing_packages(themes: &[Theme]) -> Vec<&'static str> {
    let Some(pm) = pm() else { return vec![] };
    let i = pm as usize;
    let mut out: Vec<&str> = themes.iter().flat_map(|t| packages(*t)).map(|p| p[i]).filter(|n| !pkg_installed(pm, n)).collect();
    out.sort();
    out.dedup();
    out
}

fn install_packages(names: &[&str], yes: bool) -> Result<()> {
    if names.is_empty() {
        return Ok(());
    }
    let Some(pm) = pm() else { bail!("gerenciador de pacotes não suportado; instale à mão: {}", names.join(" ")) };
    let mut args: Vec<&str> = match pm {
        Pm::Dnf => vec!["dnf", "install", "-y"],
        Pm::Pacman => vec!["pacman", "-S", "--needed", "--noconfirm"],
        Pm::Apt => vec!["apt-get", "install", "-y"],
    };
    args.extend_from_slice(names);
    if !util::ask(&format!("Instalar com sudo: {}?", names.join(" ")), yes) {
        bail!("cancelado");
    }
    util::run("sudo", &args)
}

/// A user-level piece a theme needs (shell, GTK/icon/cursor/Kvantum theme).
struct Asset {
    theme: Theme,
    name: &'static str,
    present: fn() -> bool,
    install: fn() -> Result<()>,
}

fn icons() -> PathBuf {
    util::home().join(".local/share/icons")
}
fn themes_dir() -> PathBuf {
    util::home().join(".themes")
}
fn kvantum() -> PathBuf {
    util::config().join("Kvantum")
}
fn ii_dir() -> PathBuf {
    util::config().join("quickshell/ii")
}

fn assets() -> Vec<Asset> {
    vec![
        Asset {
            theme: Theme::Mac,
            name: "MacShell (0-ss/MacShell)",
            present: || util::config().join("quickshell/MacShell/shell.qml").exists(),
            install: || {
                let d = clone("0-ss/MacShell")?;
                util::run_in("./install.sh", &["--yes", "--no-start", "--no-auto-update"], Some(&d))
            },
        },
        Asset {
            theme: Theme::Mac,
            name: "tema GTK WhiteSur",
            present: || themes_dir().join("WhiteSur-Dark/gtk-4.0/gtk.css").exists(),
            install: || keeping_gtk4(|| util::run_in("./install.sh", &["-c", "dark", "-l"], Some(&clone("vinceliuice/WhiteSur-gtk-theme")?))),
        },
        Asset {
            theme: Theme::Mac,
            name: "ícones WhiteSur",
            present: || icons().join("WhiteSur-dark").exists(),
            install: || util::run_in("./install.sh", &[], Some(&clone("vinceliuice/WhiteSur-icon-theme")?)),
        },
        Asset {
            theme: Theme::Mac,
            name: "Kvantum WhiteSur",
            present: || kvantum().join("WhiteSur").exists(),
            install: || copy_into(&clone("vinceliuice/WhiteSur-kde")?.join("Kvantum/WhiteSur"), &kvantum()),
        },
        Asset {
            theme: Theme::Mac,
            name: "cursor macOS (ful1e5/apple_cursor)",
            present: || icons().join("macOS").exists(),
            install: || {
                let tar = util::cache_dir().join("macOS.tar.xz");
                std::fs::create_dir_all(util::cache_dir())?;
                std::fs::create_dir_all(icons())?;
                util::run("curl", &["-fsSL", "-o", &tar.to_string_lossy(), CURSOR_URL])?;
                util::run("tar", &["-xJf", &tar.to_string_lossy(), "-C", &icons().to_string_lossy()])
            },
        },
        Asset {
            theme: Theme::Windows,
            name: "tema GTK Fluent",
            present: || themes_dir().join("Fluent-round-Dark/gtk-4.0/gtk.css").exists(),
            install: || {
                let d = clone("vinceliuice/Fluent-gtk-theme")?;
                keeping_gtk4(|| util::run_in("./install.sh", &["-c", "dark", "-t", "default", "--tweaks", "round", "-l"], Some(&d)))
            },
        },
        Asset {
            theme: Theme::Windows,
            name: "ícones e cursor Fluent",
            present: || icons().join("Fluent-dark").exists() && icons().join("Fluent-dark-cursors").exists(),
            install: || {
                let d = clone("vinceliuice/Fluent-icon-theme")?;
                util::run_in("./install.sh", &["standard"], Some(&d))?;
                let dst = icons().join("Fluent-dark-cursors");
                util::remove(&dst)?;
                util::copy_tree(&d.join("cursors/dist-dark"), &dst)
            },
        },
        Asset {
            theme: Theme::Windows,
            name: "Kvantum Fluent",
            present: || kvantum().join("Fluent").exists(),
            install: || copy_into(&clone("vinceliuice/Fluent-kde")?.join("Kvantum/Fluent"), &kvantum()),
        },
    ]
}

/// Shallow clone (or fast-forward) of a GitHub repo into ~/.cache/ptheme/src.
fn clone(repo: &str) -> Result<PathBuf> {
    let dir = util::cache_dir().join("src").join(repo.replace('/', "__"));
    if dir.join(".git").exists() {
        util::run("git", &["-C", &dir.to_string_lossy(), "pull", "-q", "--ff-only"])?;
    } else {
        std::fs::create_dir_all(dir.parent().unwrap())?;
        util::run("git", &["clone", "-q", "--depth", "1", &format!("https://github.com/{repo}.git"), &dir.to_string_lossy()])?;
    }
    Ok(dir)
}

fn copy_into(src: &Path, parent: &Path) -> Result<()> {
    std::fs::create_dir_all(parent)?;
    let dst = parent.join(src.file_name().unwrap());
    util::remove(&dst)?;
    util::copy_tree(src, &dst)
}

/// Theme installers with -l write ~/.config/gtk-4.0 directly: keep the active theme's copy intact.
fn keeping_gtk4(f: impl FnOnce() -> Result<()>) -> Result<()> {
    let live = util::config().join("gtk-4.0");
    let keep = util::cache_dir().join("gtk-4.0.keep");
    util::remove(&keep)?;
    std::fs::create_dir_all(util::cache_dir())?;
    let had = util::exists(&live);
    if had {
        util::copy_tree(&live, &keep)?;
    }
    let r = f();
    util::remove(&live)?;
    if had {
        std::fs::rename(&keep, &live)?;
    }
    r
}

fn ii_ok() -> bool {
    ii_dir().join("panelFamilies/WaffleFamily.qml").exists()
}

/// Problems found for the given themes (empty = ready).
pub fn problems(themes: &[Theme]) -> Vec<String> {
    let mut out = vec![];
    if !util::config().join("hypr/hyprland.lua").exists() {
        out.push("ptheme precisa do Hyprland com config em Lua (~/.config/hypr/hyprland.lua, Hyprland 0.55+)".into());
    }
    if themes.iter().any(|t| *t != Theme::Mac) && !ii_ok() {
        out.push("illogical-impulse (end-4/dots-hyprland) com o modo waffle não está instalado em ~/.config/quickshell/ii".into());
    }
    let pk = missing_packages(themes);
    if !pk.is_empty() {
        out.push(format!("pacotes faltando: {}", pk.join(" ")));
    }
    for a in assets().iter().filter(|a| themes.contains(&a.theme) && !(a.present)()) {
        out.push(format!("{}: falta {}", a.theme, a.name));
    }
    out.extend(crate::hypr::problems());
    out
}

pub fn setup(themes: &[Theme], yes: bool) -> Result<()> {
    if !util::config().join("hypr/hyprland.lua").exists() {
        bail!("ptheme só funciona no Hyprland com config em Lua (~/.config/hypr/hyprland.lua)");
    }
    if themes.iter().any(|t| *t != Theme::Mac) && !ii_ok() {
        bail!(
            "os temas windows e ii usam o illogical-impulse: instale-o antes (https://github.com/end-4/dots-hyprland) ou rode `ptheme setup mac`"
        );
    }
    install_packages(&missing_packages(themes), yes)?;
    for a in assets().iter().filter(|a| themes.contains(&a.theme)) {
        if (a.present)() {
            continue;
        }
        eprintln!("==> {}: instalando {}", a.theme, a.name);
        (a.install)().with_context(|| format!("instalando {}", a.name))?;
    }
    crate::hypr::install()?;

    // first run: the running desktop becomes the active theme, and seeds the snapshots of the others
    let cur = theme::current().unwrap_or_else(theme::detect);
    if !look::has_profile(cur) {
        look::save(cur)?;
    }
    theme::set_current(cur)?;
    let seed = util::state_dir().join(cur.name());
    for t in theme::ALL {
        if !look::has_profile(t) {
            util::copy_tree(&seed, &util::state_dir().join(t.name())).context("criando o perfil")?;
        }
    }
    eprintln!("pronto. Tema ativo: {cur}. Troque com `ptheme <tema>` ou SUPER+ALT+T (recarregue o Hyprland uma vez).");
    Ok(())
}
