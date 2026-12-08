use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").expect("HOME não definido"))
}

pub fn config() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"))
}

/// ~/.config/ptheme: active theme, per-theme snapshots and hooks.
pub fn state_dir() -> PathBuf {
    config().join("ptheme")
}

pub fn cache_dir() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".cache")).join("ptheme")
}

pub fn which(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file()))
        .unwrap_or(false)
}

/// Runs a command, inheriting the terminal; fails on a non-zero exit.
pub fn run(cmd: &str, args: &[&str]) -> Result<()> {
    run_in(cmd, args, None)
}

pub fn run_in(cmd: &str, args: &[&str], dir: Option<&Path>) -> Result<()> {
    let mut c = Command::new(cmd);
    c.args(args);
    if let Some(d) = dir {
        c.current_dir(d);
    }
    let st = c.status().with_context(|| format!("não consegui rodar {cmd}"))?;
    if !st.success() {
        bail!("{cmd} {} falhou ({st})", args.join(" "));
    }
    Ok(())
}

/// Runs a command quietly and ignores the result (best-effort cleanup).
pub fn quiet(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn output(cmd: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(cmd).args(args).stderr(Stdio::null()).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Starts a long-lived process outside our session so it survives ptheme exiting.
pub fn spawn_detached(cmd: &str, args: &[&str]) -> Result<()> {
    let mut a = vec!["-f", cmd];
    a.extend_from_slice(args);
    Command::new("setsid")
        .args(&a)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("setsid não encontrado")?;
    Ok(())
}

/// Copies a file or a directory tree, keeping symlinks as symlinks.
pub fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    run("cp", &["-a", "--", &from.to_string_lossy(), &to.to_string_lossy()])
}

pub fn remove(p: &Path) -> Result<()> {
    match std::fs::symlink_metadata(p) {
        Err(_) => Ok(()),
        Ok(m) if m.is_dir() => std::fs::remove_dir_all(p).with_context(|| format!("removendo {}", p.display())),
        Ok(_) => std::fs::remove_file(p).with_context(|| format!("removendo {}", p.display())),
    }
}

pub fn exists(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok()
}

pub fn ask(question: &str, yes: bool) -> bool {
    if yes {
        return true;
    }
    eprint!("{question} [S/n] ");
    let mut s = String::new();
    std::io::stdin().read_line(&mut s).ok();
    !matches!(s.trim().to_lowercase().as_str(), "n" | "nao" | "não" | "no")
}
