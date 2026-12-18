# Remaster plan: what's in, what's being worked on

The remaster plan for this port lists many fixes and extras. This page says where each one stands,
honestly. "Works" means it was built and checked running the real game; nothing is listed as working
that wasn't.

## Works now

| Feature | How | Key / setting |
|---|---|---|
| One-click setup | `Play Sonic Generations.exe`: pick your game once, it recompiles itself, no questions; downloads the free Zig compiler when the PC has none | — |
| Skip intro logos | the SEGA / Sonic Team logos run at full speed, muted (about a second instead of 13) | `skip_intro_logos = true` in Zakuro's `settings.toml` |
| Instant stage restart | presses the pause menu's own Restart for you | **R** (keyboard) |
| Speedrun timer | real-time timer in the corner; restarts with the stage when R is pressed | **F6** on/off |
| One-screen remaster layout (the default) | in stages the top screen shows alone, with the bottom screen's lives counter and START → GOAL bar drawn small along its top edge; menus, the pause menu and anything else on the touch screen bring both screens back by themselves | **F2** or the Screens setting |
| Pause menu over the top screen | in the remaster layout the pause menu (and its Help and Controls pages) shows as a panel in the middle of the top screen; click it like the touch screen | — |
| ? hint button on the top screen | the bottom screen's **?** shows in the top screen's lower right while the game shows it; clicking it opens the game's Help for that spot | mouse |
| Act title cards on one screen | the "Green Hill ACT 2" card shows the top screen alone | — |
| Native widescreen | 16:9 (or 21:9): the 3D is drawn wider so more of the stage shows; the HUD is kept at its shape; menus and the pause screen show at the 3DS's shape with bars, nothing is stretched | Esc menu → Top screen shape, Widescreen |
| Screen layouts | one screen (remaster), top over bottom, side by side, big top + small bottom, top only, bottom only | **F2** or F9 cycles, F10 swaps |
| Internal resolution 1x-8x | the 3D drawn at a multiple of the 3DS's resolution (3x by default) | Esc menu |
| Smooth / Sharp / Pixels filters | how the picture is scaled | Esc menu |
| 60 fps feel for 30 fps scenes | frame interpolation (draws a frame between two of the game's) | Esc menu |
| HD texture packs | Citra / Azahar packs, from `%APPDATA%\zakuro\mods\<title id>\textures` | Esc menu |
| Mods folder over the game's files | files in `mods\<title id>\romfs` replace the game's own, without touching your dump | — |
| Rolling save backups | the launcher copies your save to `backups\` before each start, keeps the last 10 | — |
| Save states | 9 slots | F5 / F8, Esc menu |
| Portable mode | a `portable` folder or a `portable.txt` file next to the exe keeps everything beside it | — |
| Fast forward | hold to run faster | Tab |
| Key and controller remapping | every 3DS button | Esc menu |
| FPS counter | | Esc menu |
| Fullscreen | | F11 |
| USA version | the American game (`0004000000062300`) is accepted too | — |
| No game files anywhere | the repo and the release are checked for game files on every build | — |

## Being worked on (game code has to be found and changed first)

These change how the game itself behaves, so the part of Sonic Generations' code that does each
thing has to be found by reverse engineering first, then hooked. Each is added to the table above
only once it works in the game.

| Feature | What it needs |
|---|---|
| Fix the Spanish Eggman line in the English Time Eater fight | find the voice cue table, remap one cue |
| Ally hint chatter: normal / reduced / muted | find the boss hint cooldown timer |
| Time Eater pacing speed-up, shorter phases | find the boss phase timers |
| Classic Sonic "enhanced momentum" physics, slope rolling | find Classic Sonic's ground and roll update |
| Super Sonic in normal stages, ring drain rate | find the transformation check and its emerald gate |
| Special Stage steering curve, depth cue, camera angle, skip / retry | find the Special Stage's input and camera code |
| Skip portrait cutscenes, minimal dialogue box | find the dialogue controller |
| Challenge modifiers (time attack countdown, no-ring, enemy rush) | find the ring and enemy event code |
| Wisp hook API for mods | find Wisp activation |
| Bloom presets, colour grading LUTs, colourblind filters | new shader passes in the presenter |
| External soundtrack replacement (`music/`) | find the music stream IDs |
| Separate window for each screen (two monitors) | a second window in Zakuro |
| In-game settings overlay with [Live] / [Restart Required] badges | for the new game settings above, once they exist |
| Crash minidumps | Zakuro already writes a crash report; .dmp files are to come |
| Checkpoint save import/export, cloud sync | save file tools |
