//! Play Sonic Generations: one click to recompile your own copy of Sonic Generations for the 3DS (the first
//! time only), set it up, and start it in the patched Zakuro that sits next to this exe.
//!
//! BRING YOUR OWN GAME: nothing from the game ships with this. It asks for your own decrypted dump.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// the version this was made and tested with, Europe's; the American one (0004000000062300) should work too
const TESTED_TITLE: &str = "0004000000062200";
const MSYS_GCC: &str = r"C:\msys64\ucrt64\bin";

fn main() {
    println!("Play Sonic Generations  (BRING YOUR OWN GAME)");
    println!("---------------------------------------------");
    if let Err(problem) = run() {
        println!();
        println!("Stopped: {problem}");
        pause();
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let here = std::env::current_exe().map_err(|e| e.to_string())?.parent().unwrap().to_path_buf();
    let zakuro = here.join("zakuro.exe");
    if !zakuro.exists() {
        return Err(format!("{} is missing. Keep this exe in the folder it came in.", zakuro.display()));
    }
    // portable mode: a folder named portable next to the exes keeps everything, Zakuro's things too (it looks for the same folder)
    let portable = here.join("portable");
    let portable = portable.is_dir().then_some(portable);
    let appdata = match &portable {
        Some(portable) => {
            println!("Portable mode: everything is kept in {}", portable.display());
            move_to_portable(portable);
            portable.clone()
        }
        None => PathBuf::from(std::env::var_os("APPDATA").ok_or("APPDATA isn't set")?),
    };
    let ours = appdata.join("sonic-generations-pc");
    let _ = std::fs::create_dir_all(&ours);

    let (rom, title) = game(&zakuro, &ours)?;
    println!("Your game: {}", rom.display());
    if title != TESTED_TITLE {
        println!("Note: this is title {title}. It was tested with the European version ({TESTED_TITLE}); yours should work, but nobody has checked yet.");
    }
    // the library is made from the game, so a different file is recompiled
    let library = appdata.join("3dsrecomp").join(format!("{title}.dll"));
    let marker = ours.join("built-with.txt");
    let pair = rom.display().to_string();
    let built = std::fs::read_to_string(&marker).ok().is_some_and(|text| text.trim() == pair);
    if library.exists() && built {
        println!("Already recompiled, skipping that step.");
    } else {
        recompile(&zakuro, &rom, portable.is_some())?;
        if !library.exists() {
            return Err("the recompile finished but made no library for this game. Is this file Sonic Generations for the 3DS?".into());
        }
        let _ = std::fs::write(&marker, &pair);
    }

    settings(&appdata, &title)?;

    println!("Starting the game...");
    let mut play = Command::new(&zakuro);
    play.arg("--fullscreen").arg(&rom).current_dir(&here);
    play.spawn().map_err(|e| format!("couldn't start Zakuro, {e}"))?;
    Ok(())
}

/// the game dragged onto the exe, or the one picked last time, or a new pick, and its title id
fn game(zakuro: &Path, ours: &Path) -> Result<(PathBuf, String), String> {
    let saved = ours.join("rom-path.txt");
    let dropped = std::env::args_os().nth(1).map(PathBuf::from).filter(|path| path.is_file());
    let remembered = std::fs::read_to_string(&saved).ok().map(|text| PathBuf::from(text.trim())).filter(|path| path.is_file());
    let mut rom = match dropped.or(remembered) {
        Some(rom) => rom,
        None => pick_game()?,
    };
    loop {
        let out = Command::new(zakuro).arg("--title-id").arg(&rom).output().map_err(|e| format!("couldn't start Zakuro, {e}"))?;
        if out.status.success() {
            let title = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            let _ = std::fs::write(&saved, rom.to_string_lossy().as_bytes());
            return Ok((rom, title));
        }
        let said = String::from_utf8_lossy(&out.stderr).to_lowercase();
        println!();
        if said.contains("encrypt") {
            return Err("your game file is encrypted. Dump a DECRYPTED copy from your own 3DS with GodMode9, then run this again.".into());
        } else {
            println!("That file can't be read as a 3DS game: {}", said.trim());
        }
        let _ = std::fs::remove_file(&saved);
        rom = pick_game()?;
    }
}

fn pick_game() -> Result<PathBuf, String> {
    println!("Pick your DECRYPTED Sonic Generations (3DS), dumped from your own 3DS...");
    rfd::FileDialog::new()
        .set_title("Pick your decrypted Sonic Generations for the 3DS (.cia, .3ds, .cci or .cxi)")
        .add_filter("3DS game", &["cia", "3ds", "cci", "cxi"])
        .pick_file()
        .ok_or_else(|| "no game was picked".to_owned())
}

/// recompiles the game through Zakuro, finding or installing gcc first
fn recompile(zakuro: &Path, rom: &Path, portable: bool) -> Result<(), String> {
    println!();
    println!("First time: recompiling your game into PC code. This takes about 15 minutes, once.");
    // portable, a missing gcc is made up for w/ Zig downloaded into the portable folder, instead of MSYS2 installed on C:
    let (gcc_dir, zig) = match find_gcc() {
        Ok(dir) => (dir, false),
        Err(()) if portable => (None, ask_zig()?),
        Err(()) => (install_gcc(())?, false),
    };
    let mut path = std::ffi::OsString::new();
    if let Some(dir) = &gcc_dir {
        path.push(dir);
        path.push(";");
    }
    path.push(std::env::var_os("PATH").unwrap_or_default());

    let mut command = Command::new(zakuro);
    command.arg("--recompile").arg(rom);
    if zig {
        command.arg("--download-compiler");
    }
    let mut child = command
        .env("PATH", path)
        .env("RUST_LOG", "warn")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("couldn't start Zakuro, {e}"))?;
    let out = child.stdout.take().unwrap();
    let echo = std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            println!("  {line}");
        }
    });
    let mut said = String::new();
    for line in BufReader::new(child.stderr.take().unwrap()).lines().map_while(Result::ok) {
        println!("  {line}");
        said.push_str(&line);
        said.push('\n');
    }
    let _ = echo.join();
    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() {
        return Ok(());
    }
    if said.to_lowercase().contains("encrypted") {
        return Err("your game file is encrypted. Dump a DECRYPTED copy from your own 3DS with GodMode9, then run this again.".into());
    }
    Err("the recompile failed. The messages above say why.".into())
}

/// a folder to put on PATH for gcc, None when it's on PATH already
fn find_gcc() -> Result<Option<PathBuf>, ()> {
    let runs = |gcc: &Path| Command::new(gcc).arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if runs(Path::new("gcc")) {
        return Ok(None);
    }
    let msys = PathBuf::from(MSYS_GCC);
    if runs(&msys.join("gcc.exe")) {
        return Ok(Some(msys));
    }
    Err(())
}

/// in portable mode w/o gcc: may Zig, a free C compiler, be downloaded into the portable folder
fn ask_zig() -> Result<bool, String> {
    println!();
    println!("Recompiling needs a free C compiler, and none is installed.");
    print!("Download the Zig compiler into the portable folder? It's about 100 MB. [Y/n] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().read_line(&mut answer);
    if answer.trim().to_lowercase().starts_with('n') {
        return Err("a C compiler is needed to recompile. Install MSYS2 (msys2.org) and its gcc (mingw-w64-ucrt-x86_64-gcc), or run this again and let it download Zig.".into());
    }
    Ok(true)
}

/// portable mode the first time: offers to move what's already in the user's AppData folders into the portable folder,
/// so saves, settings, save states, mods and the recompiled game come along and leave the C: drive
fn move_to_portable(portable: &Path) {
    let var = |name: &str| std::env::var_os(name).filter(|dir| !dir.is_empty()).map(PathBuf::from);
    let (Some(roaming), Some(local)) = (var("APPDATA"), var("LOCALAPPDATA")) else { return };
    // Zakuro's saves, settings and logs, the recompiled games, this launcher's own notes, then Zakuro's shader cache and
    // downloaded tools, and 3dsrecomp's build folders. they lie the same way in the portable folder
    let folders: Vec<PathBuf> = [roaming.join("zakuro"), roaming.join("3dsrecomp"), roaming.join("sonic-generations-pc"), local.join("zakuro"), local.join("3dsrecomp")]
        .into_iter()
        .filter(|folder| folder.is_dir())
        .collect();
    // only once, into a portable folder that has nothing of its own yet
    let fresh = ["zakuro", "3dsrecomp", "sonic-generations-pc"].iter().all(|name| !portable.join(name).exists());
    if folders.is_empty() || !fresh {
        return;
    }
    let size: u64 = folders.iter().map(|folder| tree_size(folder)).sum();
    println!();
    println!("You already have Zakuro data (saves, settings, the recompiled game, caches) in your AppData folders:");
    for folder in &folders {
        println!("  {}", folder.display());
    }
    println!("Move it into the portable folder ({} MB)? Anything else that uses Zakuro will no longer find it there.", size / (1024 * 1024));
    print!("[y/N] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().read_line(&mut answer);
    if !answer.trim().to_lowercase().starts_with('y') {
        println!("Left where it is. The portable folder starts empty.");
        return;
    }
    if zakuro_running() {
        println!("Zakuro is open, so nothing was moved. Close it and run this again.");
        return;
    }
    for folder in &folders {
        let name = folder.file_name().unwrap_or_default();
        let into = portable.join(name);
        println!("Moving {} ...", folder.display());
        match move_tree(folder, &into) {
            Ok(()) => {}
            Err(error) => println!("  stopped: {error}. What was moved is in {}, the rest stayed where it was.", into.display()),
        }
    }
    println!("Moved.");
}

fn tree_size(folder: &Path) -> u64 {
    std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| match entry.file_type() {
                    Ok(kind) if kind.is_dir() => tree_size(&entry.path()),
                    Ok(_) => entry.metadata().map_or(0, |meta| meta.len()),
                    Err(_) => 0,
                })
                .sum()
        })
        .unwrap_or(0)
}

/// moves every file in from into the same place under to, leaving a file that's already there alone (and the old one
/// where it was), then removes the folders left empty. a file on another drive is copied, and only removed once copied
fn move_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    // a whole folder on the same drive moves at once
    if !to.exists() && std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type()?.is_dir() {
            move_tree(&source, &target)?;
        } else if !target.exists() && std::fs::rename(&source, &target).is_err() {
            let copying = to.join(format!("{}.moving", entry.file_name().to_string_lossy()));
            std::fs::copy(&source, &copying)?;
            std::fs::rename(&copying, &target)?;
            std::fs::remove_file(&source)?;
        }
    }
    // left when something in it stayed
    let _ = std::fs::remove_dir(from);
    Ok(())
}

/// installs MSYS2 and its gcc with winget, after asking
fn install_gcc(_: ()) -> Result<Option<PathBuf>, String> {
    println!();
    println!("Recompiling needs a free C compiler (gcc, from MSYS2), and it isn't installed.");
    print!("Install it now with winget? It's about 500 MB. [Y/n] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().read_line(&mut answer);
    if answer.trim().to_lowercase().starts_with('n') {
        return Err("gcc is needed to recompile. Install MSYS2 (msys2.org) and its gcc (mingw-w64-ucrt-x86_64-gcc), then run this again.".into());
    }
    let msys_root = Path::new(r"C:\msys64");
    if !msys_root.join(r"usr\bin\bash.exe").exists() {
        println!("Installing MSYS2...");
        let status = Command::new("winget")
            .args(["install", "--id", "MSYS2.MSYS2", "-e", "--accept-package-agreements", "--accept-source-agreements"])
            .status()
            .map_err(|e| format!("couldn't run winget, {e}"))?;
        if !status.success() && !msys_root.join(r"usr\bin\bash.exe").exists() {
            return Err("MSYS2 didn't install. Install it from msys2.org, then run this again.".into());
        }
    }
    println!("Installing gcc (the first start of MSYS2 takes a minute)...");
    let status = Command::new(msys_root.join(r"usr\bin\bash.exe"))
        .args(["-lc", "pacman -S --noconfirm --needed mingw-w64-ucrt-x86_64-gcc"])
        .env("MSYSTEM", "UCRT64")
        .status()
        .map_err(|e| format!("couldn't start MSYS2, {e}"))?;
    if !status.success() {
        return Err("installing gcc failed. Open MSYS2 UCRT64, run: pacman -S mingw-w64-ucrt-x86_64-gcc, then run this again.".into());
    }
    find_gcc().map_err(|()| "gcc still isn't there after installing.".to_string())
}

/// Sonic's own settings, added once and left alone after, so changes made in Zakuro's menu stay
fn settings(appdata: &Path, title: &str) -> Result<(), String> {
    let settings = appdata.join("zakuro").join("settings.toml");
    let section = format!("[per_game.{title}]");
    let mut text = std::fs::read_to_string(&settings).unwrap_or_default();
    if text.contains(&section) {
        return Ok(());
    }
    if zakuro_running() {
        println!("Zakuro is open, so Sonic's settings weren't added. Close it and run this again for them.");
        return Ok(());
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!(
        "\n{section}\nresolution = 5\nlanguage = \"english\"\nlayout = \"large_top\"\n"
    ));
    let _ = std::fs::create_dir_all(settings.parent().unwrap());
    std::fs::write(&settings, text).map_err(|e| e.to_string())?;
    println!("Sonic set to: big top screen with the touch screen beside it, 5x resolution, English.");
    Ok(())
}

fn zakuro_running() -> bool {
    Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq zakuro.exe", "/NH"])
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).to_lowercase().contains("zakuro.exe"))
}

fn pause() {
    print!("Press Enter to close.");
    let _ = std::io::stdout().flush();
    let _ = std::io::stdin().read_line(&mut String::new());
}
