# sonic-generations-pc

> [!WARNING]
> **NEVER run random, untrusted PowerShell scripts from strangers.** Not from issues, comments, Discord or videos.
> A command like `iex (irm ...)` downloads and runs a program from someone else's site, and can take over your PC.
> This project never asks you to paste one: the only PowerShell it uses is in its own files and releases.
> If a comment tells you to run one, don't, and report it.

<a href="https://recomplauncher.com"><picture><source media="(prefers-color-scheme: dark)" srcset="https://recomplauncher.com/assets/press/launcher/badge-light.svg"><img alt="Get it on RecompLauncher" src="https://recomplauncher.com/assets/press/launcher/badge-dark.svg" height="48"></picture></a>

**Sonic Generations** for the **Nintendo 3DS** running natively on **Windows**, using static
recompilation. Made and tested with the European version.

> ## 🎮 BRING YOUR OWN GAME
>
> **This repo contains no game files, and it never will.** No ROMs, no CIAs, no `code.bin`,
> no generated code, no compiled game libraries, no textures, no music.
>
> You need your **own** decrypted copy of the game, dumped from **your own** 3DS with
> [GodMode9](https://github.com/d0k3/GodMode9). Please don't ask for game files, and don't upload
> them anywhere, including issues and pull requests.

## What works

- **Boots and plays at full speed.** The game's code is turned into PC code ahead of time with
  [fearkov/3dsrecomp](https://github.com/fearkov/3dsrecomp) and runs on a lightly patched
  [fearkov/zakuro](https://github.com/fearkov/zakuro). Almost all of it runs as PC code: in testing,
  under 0.1% of the game's instructions were still run the slow way.
- **One screen, like a remaster:** in stages the top screen fills the window alone, with the lives
  counter and the START → GOAL bar from the bottom screen drawn small along its top edge, and the
  **?** hint button in the bottom-right corner (click it). The pause menu shows as a panel over the
  top screen (click its buttons too), and an act's title card shows the top screen alone. Other menus,
  which are on the touch screen, bring both screens back by themselves. **F2** switches to the
  classic two-screen layouts.
- **Native widescreen (16:9):** the stages are drawn wider, so you see more of the level at the
  sides instead of a stretched picture. The HUD keeps its true shape, and screens without 3D (menus,
  the pause screen) show at the 3DS's shape with black bars instead of being stretched. Turn it off,
  or pick 21:9, in Zakuro's menu (**Esc** → Top screen shape / Widescreen).
- **Upscaling:** the launcher sets 3x the 3DS's resolution (up to 8x in Zakuro's menu).
- **Extras:** the intro logos are skipped, **R** restarts the stage instantly, **F6** shows a
  speedrun timer, **F2** cycles the screen layouts, and your save is backed up before every start
  (the last 10 are kept). The full list, and what's still being worked on, is in
  [docs/remaster-status.md](docs/remaster-status.md).
- **Sound and music** play.
- **Playtested:** see [Tested](#tested) for what was played start to finish.

## Download (one click)

1. Get the latest zip from the
   [Releases page](https://github.com/meandmydawgcoco-collab/sonic-generations-pc/releases) and
   unzip it anywhere.
2. Double-click **Play Sonic Generations.exe** and pick your **decrypted** game (`.cia`, `.3ds`,
   `.cci` or `.cxi`). You can also drag the game onto the exe.
3. The first time, it recompiles your game into PC code, which takes about 15 minutes. It asks
   nothing: if your PC has no C compiler, it downloads the free Zig compiler (about 50 MB) by
   itself. After that it remembers your file, and every later click goes straight to playing.

The zip has the launcher and the patched `zakuro.exe`, and nothing from the game. Both are built
by GitHub's own machines from the code in this repo (see
[`.github/workflows/release.yml`](.github/workflows/release.yml)).

### Or with RecompLauncher

The release zip carries a `recomplauncher.json`, so [RecompLauncher](https://recomplauncher.com)
can install and update it. Its Easy Setup asks for your decrypted game, then recompiles it once (it
can fetch the free Zig compiler if your PC has no C compiler). Play starts the game full screen.

### Portable mode (keep everything next to the exe)

Normally the game's data goes in your user folders on the C: drive: settings, saves and logs in
`%APPDATA%\zakuro`, the recompiled game in `%APPDATA%\3dsrecomp`, and the shader cache and the
recompiler's work files (about 1 GB) in `%LOCALAPPDATA%`.

To keep it all in the folder you unzipped instead, make a new folder named **`portable`** next to
`zakuro.exe` and `Play Sonic Generations.exe`, then start the game. If you played before, the
launcher lists where your earlier data is, so you can move it in. The Zig compiler, when it's needed,
goes into `portable` too.

## Controls

A controller works like the 3DS's buttons, so the game's own button prompts are right.
Select + Start together (View + Menu on an Xbox controller) open Zakuro's menu; the D-pad moves there, A picks, B goes back.
On the keyboard:

| Key | Does |
|---|---|
| Arrow keys | D-pad (run) |
| X / Z | A / B |
| S / A | X / Y |
| Q / W | L / R |
| Enter / Backspace | Start / Select |
| I J K L | Circle pad |
| Mouse or touch screen | Touches the bottom screen (and the buttons drawn over the top screen) |
| Esc | Zakuro's menu (settings, controls, save states) |
| F5 / F8 | Save state / load state |
| R | Restart the stage |
| F6 | Speedrun timer on and off |
| F2 or F9 / F10 | Change how the two screens are arranged |
| F11 | Full screen on and off |
| Tab (held) | Fast forward |

All of them can be changed in Zakuro's menu (Esc).

## Tested

Played on a Windows 11 PC with the European game (title `0004000000062200`). See
[docs/playtest.md](docs/playtest.md) for every stage that was played and how.

## Build it yourself

You don't need to: GitHub builds the release zip. If you want to, you need
[Rust](https://rustup.rs), [Git](https://git-scm.com) and gcc from [MSYS2](https://www.msys2.org)
(`pacman -S mingw-w64-ucrt-x86_64-gcc`, then put `C:\msys64\ucrt64\bin` on your PATH).

```powershell
# Zakuro v0.2.33 with this repo's patch, into .\zakuro
powershell -ExecutionPolicy Bypass -File scripts\build-zakuro.ps1

# recompile your game, once
zakuro\target\release\zakuro.exe --recompile "C:\games\sonic-generations.cia"

# play
zakuro\target\release\zakuro.exe "C:\games\sonic-generations.cia"
```

`scripts\make-release.ps1` builds the release zip. How it all works is in
[for-nerds.md](for-nerds.md).

## Credits

- [fearkov](https://github.com/fearkov) for Zakuro and 3dsrecomp (MIT, see
  `zakuro-patch/LICENSE-zakuro.txt`). They do the real work here.
- Made with the help of Claude (AI), which wrote the launcher, the patch and these notes, and did
  the playtesting.
- Sonic Generations is © SEGA. This project is not affiliated with or endorsed by SEGA or Nintendo.
  It contains none of their files.

## License

MIT, see [LICENSE](LICENSE).

## Request a feature

Is there something you'd like to see? [Open an issue](https://github.com/meandmydawgcoco-collab/sonic-generations-pc/issues/new) and describe it. Feature requests are shared across all of these game ports, and we'll try to add them to every game, not just this one.
