mod config;
mod game;
mod java;
mod loaders;
mod ui;

use anyhow::Result;
use config::Settings;
use mc_launcher_core::{prelude::Launcher, utils::get_version_list};
use ui::*;

fn main() -> Result<()> {
    let _ = enable_ansi_support::enable_ansi_support();
    let dir = config::game_dir()?;
    let launcher = Launcher::new(&dir);
    let mut s = Settings::load(&dir);
    while s.username.is_empty() {
        header("YOUBY CLIENT");
        println!(" Welcome! What should we call you in game?");
        s.username = ask("Your name:");
        s.save(&dir)?;
    }
    loop {
        header("YOUBY CLIENT");
        println!(" Player: {}    Version: {}\n", s.username, s.version);
        println!(" [Enter] PLAY\n\n [1] Change name\n [2] Change version\n [3] Memory ({} MB{})",
            game::memory(s.max_ram), if s.max_ram == 0 { ", automatic" } else { "" });
        println!(" [4] Add mods\n [5] Exit");
        let result = match ask(">").as_str() {
            "" => game::launch(&launcher, &s),
            "1" => {
                let name = ask("New name:");
                if !name.is_empty() { s.username = name; }
                s.save(&dir)
            }
            "2" => select_version(&launcher, &mut s).and_then(|_| s.save(&dir)),
            "3" => { change_ram(&mut s); s.save(&dir) }
            "4" => mod_loaders(&launcher, &s),
            "5" => return Ok(()),
            _ => continue,
        };
        if let Err(e) = result {
            println!("\n{RED}Error: {e:#}{RESET}");
            pause();
        }
    }
}

fn select_version(launcher: &Launcher, s: &mut Settings) -> Result<()> {
    header("VERSIONS");
    println!(" [1] Installed\n [2] Releases\n [3] Snapshots\n [4] Type ID manually");
    let choice = ask("Option (1-4):");
    let chosen = match choice.as_str() {
        "1" => pick(&game::installed(launcher)).cloned(),
        "2" | "3" => {
            let kind = if choice == "2" { "release" } else { "snapshot" };
            let filter = ask("Filter (e.g. 1.20) [Enter = all]:");
            let list = get_version_list().map_err(|e| anyhow::anyhow!("Could not fetch versions: {e}"))?;
            let ids: Vec<String> = list.into_iter()
                .filter(|v| v.r#type == kind && v.id.contains(&filter))
                .map(|v| v.id).take(100).collect();
            pick(&ids).cloned()
        }
        "4" => Some(ask("Version ID:")),
        _ => None,
    };
    if let Some(id) = chosen.filter(|id| !id.is_empty()) {
        s.version = id;
        // فشل التحميل هنا لا يلغي الاختيار، ويُعاد عند التشغيل
        if let Err(e) = game::install(launcher, &s.version) {
            println!("{YELLOW}Download incomplete: {e}{RESET}");
            pause();
        }
    }
    Ok(())
}

fn change_ram(s: &mut Settings) {
    header("MEMORY");
    println!(" Type a size in GB (for example 4), or press Enter for automatic.");
    let input = ask(">");
    if input.is_empty() { s.max_ram = 0; return; }
    if let Ok(gb) = input.parse::<u64>() {
        if (1..=32).contains(&gb) { s.max_ram = gb * 1024; }
    }
}

fn mod_loaders(launcher: &Launcher, s: &Settings) -> Result<()> {
    header("MOD LOADERS");
    println!(" Target: {}\n [1] Fabric\n [2] Forge\n [3] Local jar / OptiFine\n [4] Back", s.version);
    match ask("Option (1-4):").as_str() {
        c @ ("1" | "2") => {
            let id = loaders::install(launcher, &s.version, c == "1")?;
            println!("{GREEN}Installed: {id}. Choose it in 'Change version'.{RESET}");
        }
        "3" => loaders::install_local_jar(launcher, &s.version)?,
        _ => return Ok(()),
    }
    pause();
    Ok(())
}
