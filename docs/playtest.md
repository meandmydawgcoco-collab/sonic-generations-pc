# Playtest

European game (`0004000000062200`), Windows 11, recompiled with this repo's build. How the stages
were played is in [for-nerds.md](../for-nerds.md#7-how-it-was-playtested).

| # | What | Result |
|---|---|---|
| 1 | Boot, SEGA / Sonic Team logos, title screen, menus | All correct |
| 2 | Green Hill, Act 1 (Classic Sonic) | Cleared, 0:49.79, results screen and new record shown |
| 3 | Story scene after Act 1 (Sonic and Tails) | Plays correctly |
| 4 | Green Hill, Act 2 (Modern Sonic) | About halfway through played: running, jumping, boosting, rings, enemies, no glitches. The test bot couldn't get past one tall wall, so the end of the stage wasn't reached |
| 5 | Pause menu: Continue, Restart | Both work (Restart is also the **R** key) |
| 6 | Save file | Written after Act 1 and read back on the next start |
| 7 | Stage select with more stages unlocked | Shows the other stages' cards and the Special Stage, Missions and Time Attack menus appear |
| 8 | Sound | 74 seconds recorded and checked: steady, no dropouts |
| 9 | One-screen remaster layout (v0.1.2) | Green Hill Act 1: the top screen alone with the lives and START → GOAL bar over it; pausing brought both screens back with the pause menu; the stage/menu check was right on all 27 sampled screens (title, menus, stage select, loading, saving, pause, stage) |

No crashes, freezes or graphics errors were seen in any run.

Not yet played through: the other stages' levels themselves, the bosses, and the Special Stages.
If you find a problem in them, please [open an issue](https://github.com/meandmydawgcoco-collab/sonic-generations-pc/issues).
