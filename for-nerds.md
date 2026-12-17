# For nerds: how the Sonic Generations 3DS port works

[README.md](README.md) tells you how to use it. This file explains what happens inside, what is
borrowed, what is new, and how it was tested. It assumes you know roughly what a CPU, a compiler and
a DLL are, and nothing about the 3DS.

> Ground rule that shapes everything below: **no game content is ever in this repository or its
> releases.** Everything made from the game (the translated C code, the compiled DLL, pictures,
> sounds, saves, save states) is made on the player's own PC from their own copy.

## 1. The big picture

```
 your decrypted .cia / .3ds
        │
        ▼
 zakuro.exe --recompile ──► 3dsrecomp: ARM code → C (≈180 files, ≈216 MB of C)
        │                         │
        │                         ▼
        │                   gcc / clang / zig → %APPDATA%\3dsrecomp\0004000000062200.dll  (≈89 MB)
        ▼
 zakuro.exe game.cia ──► loads the DLL, runs the game's code as native x86-64,
                        emulates the 3DS's OS services, GPU (PICA200 → Vulkan) and DSP (sound)
```

Two programs by [fearkov](https://github.com/fearkov) do almost all of the work:

- **[3dsrecomp](https://github.com/fearkov/3dsrecomp)** is a static recompiler. It reads the game's
  ARM11 code, finds the functions, and writes each one out as C. A C compiler turns that into a
  normal Windows DLL. Code it couldn't find ahead of time (jumps through tables it couldn't follow,
  code made at runtime) falls back to an ARM interpreter.
- **[Zakuro](https://github.com/fearkov/zakuro)** is a high-level 3DS emulator written in Rust. It
  plays the part of the 3DS's operating system (file system, graphics, sound, buttons, saves),
  draws the PICA200 GPU's commands with Vulkan, and runs the recompiled DLL instead of
  interpreting ARM code.

This repo adds the glue that makes it one click, and checks that this game works.

## 2. Numbers (European version, `0004000000062200`)

| | |
|---|---|
| Functions found and translated | 130,831 entry points |
| Generated C | 180 files, ≈216 MB |
| Compile, 2 jobs at a time, 13.6 GB RAM PC | ≈16 minutes |
| Compiled DLL | ≈89 MB |
| Instructions still interpreted while playing | 0.04% to 0.08% |
| Speed | the game's own 60 fps |

## 3. What the Zakuro patch adds

[`zakuro-patch/sonic-generations.patch`](zakuro-patch/sonic-generations.patch)
applies to Zakuro v0.2.33. Unlike the Dream Team port, this game needed no fixes inside
the emulator: it ran correctly on stock Zakuro. The patch adds:

- `zakuro.exe --recompile <game> [update] [--download-compiler]`: recompiles and exits, printing
  `progress <fraction> <what>` lines that the launcher and RecompLauncher show. It writes a
  `.built-with` stamp (Zakuro's version and the game file's size) next to the DLL, and skips the
  whole build when the stamp matches, so running it again costs nothing.
- `zakuro.exe --title-id <game>`: prints the game's title id. The launcher uses it to check the
  picked file is a readable, decrypted 3DS game before doing anything slow.
- Portable mode (`crates/zakuro/src/portable.rs`): when a folder named `portable` sits next to the
  exe, Zakuro points `APPDATA`, `LOCALAPPDATA`, `TEMP` and `TMP` at it before anything else starts,
  so Zakuro, 3dsrecomp and even the C compiler all write there.
- `zakuro_core::recompiled::library_path`: where the DLL for a title goes, there or not. The build
  also writes `recompiled.done` beside it, one name for every region, which RecompLauncher checks.
- `crates/zakuro/src/sonic.rs`, on only for Sonic Generations' two title ids: the intro logos run
  at full speed, muted, for their first 800 frames (`skip_intro_logos`, on by default); **R** presses
  START, down, A for the player, which is the pause menu's Restart; **F6** shows a real-time timer in
  Zakuro's corner text. None of it touches the game's memory. **F2** also cycles the layouts.
- `portable.txt` next to the exe makes the `portable` folder, for the remaster plan's convention.
- When RecompLauncher starts it (`RECOMPLAUNCHER_DATA` set), that folder is used the same way, ahead
  of portable mode, as RecompLauncher's guide asks: settings, saves, the recompiled game and the
  downloaded compiler all stay in the game's own `{data}` folder, temp files in `{data}/cache/temp`.
  The manifest shows Zakuro's main settings (resolution, screens, filter, smoother motion, texture
  packs, intro skip, FPS) on the game's page in the launcher, and has a mods folder button.

These pieces come from the [Dream Team port](https://github.com/meandmydawgcoco-collab/dream-team-pc),
where they were written and tested first.

## 4. The launcher (`launcher/`)

`Play Sonic Generations.exe` is a small Rust program:

1. Finds the game: the file dragged onto it, or the one picked last time, or asks with a file
   picker. It runs `zakuro.exe --title-id` on it; an encrypted file gets a plain-English message
   about GodMode9 instead of a crash.
2. Recompiles once, without asking anything. It looks for gcc on PATH, then in
   `C:\msys64\ucrt64\bin`. With none, it passes `--download-compiler`, and Zakuro downloads the
   free Zig compiler into its own tools folder (the portable folder in portable mode). It remembers
   which game file the DLL was built from and only rebuilds for a different one.
3. Adds this game's settings to Zakuro's `settings.toml` once (`[per_game.0004000000062200]`: 3x
   resolution, English, big top screen with the touch screen small beside it), and never touches
   them again, so changes made in Zakuro's menu stick.
4. Copies the save folder to `%APPDATA%\sonic-generations-pc\backups\<time>` and keeps the last 10.
5. Starts `zakuro.exe --fullscreen <game>`.

## 5. RecompLauncher

`recomplauncher.json` sits at the top of the release zip. Its `prepare` step runs
`zakuro.exe --recompile {input:game}` (with `--download-compiler` when the player ticks the Zig
option) and is done when `{config}/3dsrecomp/0004000000062200.dll` exists. `start` runs
`zakuro.exe --fullscreen {input:game}`. Saves are listed so RecompLauncher can back them up.

## 6. Building on GitHub, not on your PC

[`.github/workflows/release.yml`](.github/workflows/release.yml) runs on every push:

1. **no-game-files**: fails the build if any file in the repo looks like a game file, a dump, a
   picture, a sound or a compiled program.
2. **windows**: downloads Zakuro v0.2.33, applies the patch, builds `zakuro.exe` and the launcher,
   packs the zip, then starts the packed `zakuro.exe` on a built-in test pattern (no game) to prove
   it runs, and checks the zip holds only `.exe`, `.json` and `.txt` files.
3. On a `v*` tag it puts the zip in a **draft** release to look over before publishing.

The game's own code is never compiled on GitHub: that needs the game, and the game never goes
there. Each player's PC does that one step for their own copy.

## 7. How it was playtested

Playing a platformer by script is hard: hold right and Sonic soon falls in a pit. So testing used
a small "rewind" player (kept outside this repo because its files are the game's content):

- Zakuro's test harness (`examples/boot.rs`) can run without a window, press buttons on given
  frames (`ZAKURO_INPUT`), save and load the whole machine's state (`ZAKURO_SAVE_AT`,
  `ZAKURO_LOAD`), and write both screens out as pictures (`ZAKURO_DUMP_AT`).
- The bottom screen shows a START → GOAL bar with Sonic's head on it. How far the head is along
  the bar is the player's score.
- For each 3-second piece of the stage, it tries a few ways of playing (run and boost, jump every
  so often, run up into the screen, back off and hop), keeps the one that gets furthest, and saves
  the state. If every way loses ground (Sonic died), it rewinds two pieces and tries other moves.
- When the bar goes away the stage is over; the pictures show the results screen.
- Menus and story scenes in between were stepped through with scripted presses and checked in
  pictures.

[docs/playtest.md](docs/playtest.md) lists the stages and what was seen.

## 8. Known gaps

- Only the European version has been played. The American one (`0004000000062300`) should work
  the same but hasn't been tried.
- Only Windows is built. Zakuro and 3dsrecomp run on Linux and macOS too; a build for them is
  future work.
- The 3D slider effect (stereoscopic 3D) isn't used; the game is shown in 2D.
- The game can clip its sound now and then in very loud moments. That is the game's own mix,
  heard at full volume; it was measured at about 0.02% of samples.

## 9. File map

| Path | What |
|---|---|
| `launcher/src/main.rs` | the one-click launcher |
| `zakuro-patch/sonic-generations.patch` | changes to Zakuro v0.2.33 |
| `scripts/build-zakuro.ps1` | clone Zakuro, apply the patch, build |
| `scripts/make-release.ps1` | build everything and pack the zip |
| `recomplauncher.json` | RecompLauncher's install, setup and start steps |
| `.github/workflows/release.yml` | the GitHub build |
| `docs/playtest.md` | what was played |
| `docs/release-notes/` | per-version notes |
