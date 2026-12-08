# ptheme

**Só para Hyprland** (com config em Lua, `~/.config/hypr/hyprland.lua`, Hyprland 0.55+).

Troca o desktop inteiro entre três temas com um comando, levando junto o visual dos apps:

| Tema | Shell | Apps (GTK/Qt) | Ícones | Cursor | Fonte |
| --- | --- | --- | --- | --- | --- |
| `mac` | [MacShell](https://github.com/0-ss/MacShell) | WhiteSur | WhiteSur | [macOS](https://github.com/ful1e5/apple_cursor) | Inter |
| `windows` | waffle (Windows 11) do [illogical-impulse](https://github.com/end-4/dots-hyprland) | Fluent | Fluent | Fluent | Noto Sans |
| `ii` | illogical-impulse | o que você já tinha | | | |

## Uso

```sh
ptheme setup          # instala o que falta e liga o ptheme no Hyprland (uma vez)
ptheme list           # temas, * = ativo
ptheme mac            # troca (também: ptheme windows, ptheme ii, ptheme next)
ptheme doctor         # o que falta para cada tema
```

`SUPER+ALT+T` alterna mac → windows → ii.

## O que o `setup` faz

- Instala os pacotes do sistema que faltam (`dnf`, `pacman` ou `apt`, pedindo confirmação antes do `sudo`): git, curl, sassc, Kvantum, qt5ct, qt6ct, Inter e Noto Sans.
- Baixa e instala na sua pasta pessoal, a partir dos projetos originais: MacShell (o instalador dele cuida das dependências do shell), WhiteSur (GTK, ícones e Kvantum), cursor macOS e Fluent (GTK, ícones, cursor e Kvantum). Nada desses temas é copiado para este repositório.
- Escreve `~/.config/hypr/ptheme.lua` e adiciona `require("ptheme")` ao fim do `hyprland.lua`. Com o tema `mac` ele carrega o `macshell.lua` (atalhos e autostart do MacShell). Com os outros, inicia o illogical-impulse.
- Desliga o `require("macshell")` do `hyprland.lua` e o autostart do illogical-impulse em `hyprland/execs.lua`, porque quem inicia cada shell passa a ser o ptheme.
- Faz o `hypridle` bloquear a tela com o bloqueio do tema ativo (`ptheme lock`).
- Cada arquivo alterado ganha uma cópia `*.ptheme-bak` com o conteúdo original.

O illogical-impulse precisa já estar instalado para os temas `windows` e `ii`. Use `ptheme setup mac` se só quiser o tema macOS.

## Como guarda o visual

Cada tema tem um retrato próprio em `~/.config/ptheme/<tema>/`: `kdeglobals`, qt5ct, qt6ct, Kvantum, `fontconfig/fonts.conf`, `gtk-4.0` e as configurações de interface do GNOME (dconf). Ao trocar, o visual atual é salvo no tema que sai e o do tema que entra é aplicado, então ajustes feitos em um tema não vazam para outro. Os temas `mac` e `windows` sempre reaplicam o tema GTK, os ícones, o cursor, a fonte e o Kvantum deles.

Extras por máquina vão em hooks, scripts `sh` em `~/.config/ptheme/hooks/`: `enter-<tema>` e `leave-<tema>`. Por exemplo, para subir um daemon de wallpaper só no tema mac.

Apps já abertos podem precisar ser reabertos para pegar o visual novo.

## Instalação

```sh
cargo install --path .
ptheme setup
```

Ou baixe `ptheme-x86_64-linux` da última release (binário estático musl).
