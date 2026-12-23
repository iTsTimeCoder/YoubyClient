//! Downloads Java straight from Mojang (uncompressed files, SHA-1 checked).
//! The library's own downloader can't unpack Mojang's .lzma files.
use std::{fs, path::{Component, Path, PathBuf}};
use anyhow::{anyhow, bail, Context, Result};
use mc_launcher_core::{launcher::Launcher, runtime};
use reqwest::blocking::Client;
use serde_json::Value;
use sha1::{Digest, Sha1};

const INDEX: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

fn platform() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86") => "windows-x86",
        ("windows", "aarch64") => "windows-arm64",
        ("windows", _) => "windows-x64",
        (_, "x86") => "linux-i386",
        _ => "linux",
    }
}

fn get(client: &Client, url: &str) -> Result<Vec<u8>> {
    let mut last = None;
    for _ in 0..4 {
        match client.get(url).send().and_then(|r| r.error_for_status()).and_then(|r| r.bytes()) {
            Ok(b) => return Ok(b.to_vec()),
            Err(e) => last = Some(e),
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    Err(last.unwrap().into())
}

fn sha1_hex(data: &[u8]) -> String {
    Sha1::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

fn download(component: &str, base: &Path) -> Result<()> {
    let client = Client::builder().user_agent("YoubyClient").timeout(std::time::Duration::from_secs(300)).build()?;
    let index: Value = serde_json::from_slice(&get(&client, INDEX)?)?;
    let url = index[platform()][component][0]["manifest"]["url"].as_str()
        .ok_or_else(|| anyhow!("Mojang has no {component} for this system"))?;
    let manifest: Value = serde_json::from_slice(&get(&client, url)?)?;
    let files = manifest["files"].as_object().context("bad Java manifest")?;
    for (i, (name, info)) in files.iter().enumerate() {
        if !Path::new(name).components().all(|c| matches!(c, Component::Normal(_))) {
            bail!("unsafe path in manifest: {name}");
        }
        let path = base.join(name);
        match info["type"].as_str() {
            Some("directory") => fs::create_dir_all(&path)?,
            Some("file") => {
                let raw = &info["downloads"]["raw"];
                let hash = raw["sha1"].as_str().context("missing checksum")?;
                if fs::read(&path).map(|d| sha1_hex(&d) == hash).unwrap_or(false) { continue; }
                let data = get(&client, raw["url"].as_str().context("missing url")?)?;
                if sha1_hex(&data) != hash { bail!("damaged download: {name}. Please try again."); }
                if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
                fs::write(&path, data)?;
                #[cfg(unix)]
                if info["executable"] == true {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
                }
            }
            #[cfg(unix)]
            Some("link") => {
                if let Some(target) = info["target"].as_str() {
                    let _ = std::os::unix::fs::symlink(target, &path);
                }
            }
            _ => {}
        }
        print!("\r  Java: {}%   ", (i + 1) * 100 / files.len());
        let _ = std::io::Write::flush(&mut std::io::stdout());
    }
    println!();
    Ok(())
}

pub fn ensure(launcher: &Launcher, version_id: &str) -> Result<PathBuf> {
    let version = launcher.load_version(version_id)?;
    // Old versions don't name a Java runtime: they use Java 8
    let component = version.java_version.map(|j| j.component).unwrap_or_else(|| "jre-legacy".into());
    let dir: &Path = launcher.minecraft_dir();
    let base = dir.join("runtime").join(&component).join(platform()).join(&component);
    let marker = base.join(".youby-ok");
    if !marker.is_file() {
        println!("Downloading Java (first time only)...");
        fs::create_dir_all(&base)?;
        download(&component, &base)?;
        fs::write(&marker, "")?;
    }
    runtime::get_executable_path(&component, dir).ok_or_else(|| anyhow!("Java not found after download"))
}
