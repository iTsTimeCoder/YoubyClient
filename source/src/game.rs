//! تثبيت الإصدارات وتشغيل اللعبة
use std::{fs, process::{Command, Stdio}, thread::sleep, time::Duration};
use anyhow::{bail, Result};
use mc_launcher_core::{install::client::install_version_files, prelude::*};
use crate::{config::Settings, java, ui::*};

pub fn installed(launcher: &Launcher) -> Vec<String> {
    let versions = launcher.minecraft_dir().join("versions");
    let mut ids: Vec<String> = fs::read_dir(&versions).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|id| versions.join(id).join(format!("{id}.json")).is_file())
        .collect();
    ids.sort();
    ids
}

/// يثبت الإصدار أو يكمّل الملفات الناقصة، مع إعادة المحاولة
pub fn install(launcher: &Launcher, id: &str) -> Result<()> {
    let folder = launcher.minecraft_dir().join("versions").join(id);
    let marker = folder.join(".youby-ready");
    if marker.is_file() { return Ok(()); }
    let mut attempt = 1;
    loop {
        println!("{YELLOW}Installing / verifying {id}... (this can take a while){RESET}");
        let mut progress = |e: ProgressEvent| {
            if let ProgressEvent::StageStarted { .. } = e { println!("  ..."); }
        };
        // الملف المحلي موجود (Fabric/Forge/مخصص) -> نكمله، وإلا نحمل Vanilla
        let result = if folder.join(format!("{id}.json")).is_file() {
            launcher.load_version(id).and_then(|v| install_version_files(&v, launcher.minecraft_dir(), &mut progress))
        } else {
            launcher.install_with_progress(InstallRequest::vanilla(id), &mut progress).map(|_| ())
        };
        match result {
            Ok(()) => break,
            Err(e) if attempt < 5 => {
                println!("{YELLOW}[Retry {attempt}/5] {e}{RESET}");
                attempt += 1;
                sleep(Duration::from_secs(3));
            }
            Err(e) => return Err(e.into()),
        }
    }
    fs::write(marker, "")?;
    Ok(())
}

/// نفس خوارزمية Java: OfflinePlayer:name
fn offline_uuid(name: &str) -> String {
    let mut b = md5::compute(format!("OfflinePlayer:{name}")).0;
    b[6] = (b[6] & 0x0F) | 0x30;
    b[8] = (b[8] & 0x3F) | 0x80;
    uuid::Uuid::from_bytes(b).to_string()
}

/// 0 = automatic: half of the PC's memory, between 2 and 6 GB
pub fn memory(setting: u64) -> u64 {
    if setting > 0 { return setting; }
    let Ok(mut sys) = sysinfo::System::new() else { return 2048 };
    sys.refresh_memory();
    (sys.total_memory() / 1024 / 1024 / 2).clamp(2048, 6144)
}

pub fn launch(launcher: &Launcher, s: &Settings) -> Result<()> {
    install(launcher, &s.version)?;
    let mut java = java::ensure(launcher, &s.version)?;
    if cfg!(windows) {
        let javaw = java.with_file_name("javaw.exe");
        if javaw.is_file() { java = javaw; }
    }
    let version = launcher.load_version(&s.version)?;
    let options = LaunchOptions {
        account: Account::Offline { username: s.username.clone(), uuid: offline_uuid(&s.username) },
        java_executable: Some(java),
        // العوالم والمودات في المجلد الرئيسي مثل نسخة Python
        game_directory: Some(launcher.minecraft_dir().to_path_buf()),
        launcher_name: "YoubyClient".into(),
        launcher_version: env!("CARGO_PKG_VERSION").into(),
        ..Default::default()
    };
    let cmd = launcher.build_launch_command_from_version(&version, options)?;

    let ram = memory(s.max_ram);
    let log_path = launcher.minecraft_dir().join("logs").join("game_output.log");
    let log = fs::File::create(&log_path)?;
    let mut process = Command::new(&cmd.executable);
    process.arg(format!("-Xmx{}M", ram)).arg(format!("-Xms{}M", ram.min(512)))
        .args(&cmd.args).envs(cmd.env.iter().cloned()).current_dir(&cmd.working_dir)
        .stdin(Stdio::null()).stdout(log.try_clone()?).stderr(log);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        process.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    println!("{CYAN}Launching Minecraft...{RESET}");
    let mut child = process.spawn()?;
    sleep(Duration::from_secs(3));
    if child.try_wait()?.is_some() {
        let text = String::from_utf8_lossy(&fs::read(&log_path)?).into_owned();
        let tail: Vec<&str> = text.lines().rev().take(15).collect();
        bail!("Minecraft exited on startup:\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n"));
    }
    std::process::exit(0);
}
