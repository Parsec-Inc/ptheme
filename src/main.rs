mod hypr;
mod look;
mod setup;
mod shell;
mod theme;
mod util;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use theme::Theme;

/// Troca o desktop Hyprland entre macOS, Windows 11 e illogical-impulse (só Hyprland, config em Lua).
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Lista os temas (* = ativo)
    #[command(alias = "ls")]
    List,
    /// Troca para o tema: mac, windows ou ii
    #[command(alias = "use")]
    Set { theme: String },
    /// Vai para o próximo tema (mac -> windows -> ii)
    Next,
    /// Instala o que os temas precisam e liga o ptheme no Hyprland
    Setup {
        /// Temas a preparar (padrão: todos)
        themes: Vec<String>,
        /// Não pergunta antes de instalar pacotes
        #[arg(short, long)]
        yes: bool,
    },
    /// Mostra o que falta para cada tema
    Doctor,
    /// Bloqueia a tela com o bloqueio do tema ativo (usado pelo hypridle)
    Lock,
    /// Usado no login pelo Hyprland: aplica o cursor e inicia o shell do tema ativo
    #[command(hide = true)]
    Start,
    /// `ptheme mac` = `ptheme set mac`
    #[command(external_subcommand)]
    Theme(Vec<String>),
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let cur = theme::current();
    match cli.cmd {
        None => println!("{}", cur.map_or("(nenhum, rode `ptheme setup`)", Theme::name)),
        Some(Cmd::List) => {
            for t in theme::ALL {
                let mark = if Some(t) == cur { "*" } else { " " };
                println!("{mark} {:<8} {}", t.name(), t.describe());
            }
        }
        Some(Cmd::Set { theme }) => switch(Theme::parse(&theme)?)?,
        Some(Cmd::Theme(args)) => switch(Theme::parse(&args[0])?)?,
        Some(Cmd::Next) => switch(cur.unwrap_or(Theme::Ii).next())?,
        Some(Cmd::Setup { themes, yes }) => {
            let ts = if themes.is_empty() { theme::ALL.to_vec() } else { themes.iter().map(|s| Theme::parse(s)).collect::<Result<_>>()? };
            setup::setup(&ts, yes)?;
        }
        Some(Cmd::Doctor) => {
            let p = setup::problems(&theme::ALL);
            if p.is_empty() {
                println!("tudo certo");
            }
            for l in &p {
                println!("- {l}");
            }
        }
        Some(Cmd::Lock) => shell::lock(cur.unwrap_or(Theme::Ii))?,
        Some(Cmd::Start) => {
            let t = cur.unwrap_or(Theme::Ii);
            // illogical-impulse sets its own cursor at start; win the race
            std::thread::sleep(std::time::Duration::from_secs(1));
            util::quiet("hyprctl", &["setcursor", &look::cursor(), "24"]);
            // with the mac theme, macshell.lua already starts MacShell at login
            if t != Theme::Mac {
                shell::start(t)?;
            }
            shell::hook("enter", t);
        }
    }
    Ok(())
}

fn switch(new: Theme) -> Result<()> {
    let Some(cur) = theme::current() else { bail!("rode `ptheme setup` primeiro") };
    if new == cur {
        println!("já está em {cur}");
        return Ok(());
    }
    let missing = setup::problems(&[new]);
    if !missing.is_empty() {
        bail!("{new} não está pronto:\n- {}\nrode `ptheme setup {new}`", missing.join("\n- "));
    }
    look::save(cur)?;
    look::load(new)?;
    theme::set_current(new)?;

    shell::stop(cur);
    shell::hook("leave", cur);
    std::thread::sleep(std::time::Duration::from_millis(500));
    util::quiet("hyprctl", &["reload"]);
    shell::start(new)?;
    shell::hook("enter", new);

    util::quiet("hyprctl", &["setcursor", &look::cursor(), "24"]);
    util::quiet("fc-cache", &["-f"]);
    util::quiet("pkill", &["-USR1", "kitty"]);
    println!("tema: {new} (apps já abertos podem precisar ser reabertos)");
    Ok(())
}
