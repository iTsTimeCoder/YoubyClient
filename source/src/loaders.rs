//! Fabric و Forge وملفات jar المحلية (OptiFine)
use std::{collections::HashSet, fs, path::Path, process::Command};
use anyhow::{anyhow, bail, Result};
use mc_launcher_core::{loader::forge, prelude::*};
use crate::{game, java, ui};

/// مثبّتات Forge/OptiFine تشترط وجود هذا الملف
fn ensure_profiles(dir: &Path) -> Result<()> {
    let file = dir.join("launcher_profiles.json");
    if !file.exists() { fs::write(file, r#"{"profiles":{}}"#)?; }
    Ok(())
}

/// أحدث Forge بمقارنة الأرقام (لا نعتمد على ترتيب القائمة)
fn latest_forge(mc: &str) -> Result<String> {
    let prefix = format!("{mc}-");
    forge::list_forge_versions()?.into_iter()
        .filter(|v| v.starts_with(&prefix))
        .max_by_key(|v| v[prefix.len()..].split(['.', '-']).map(|n| n.parse().unwrap_or(0)).collect::<Vec<u64>>())
        .ok_or_else(|| anyhow!("No Forge release for {mc}"))
}

pub fn install(launcher: &Launcher, mc: &str, fabric: bool) -> Result<String> {
    game::install(launcher, mc)?;
    let loader = if fabric {
        LoaderSpec::Fabric { version: LoaderVersion::LatestStable }
    } else {
        // المكتبة تشغّل "java" من PATH، فنضيف Java الخاصة باللعبة أوله
        let java = java::ensure(launcher, mc)?;
        let mut paths = vec![java.parent().ok_or_else(|| anyhow!("bad Java path"))?.to_path_buf()];
        paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
        // آمن: البرنامج بخيط واحد ولا توجد خيوط تقرأ البيئة الآن
        unsafe { std::env::set_var("PATH", std::env::join_paths(paths)?) };
        ensure_profiles(launcher.minecraft_dir())?;
        LoaderSpec::Forge { version: LoaderVersion::Exact(latest_forge(mc)?) }
    };
    let request = InstallRequest { loader: Some(loader), ..InstallRequest::vanilla(mc) };
    Ok(launcher.install(request)?.version_id)
}

pub fn install_local_jar(launcher: &Launcher, mc: &str) -> Result<()> {
    let jars: Vec<String> = fs::read_dir(".")?.flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.to_lowercase().ends_with(".jar")).collect();
    if jars.is_empty() { bail!("Put your OptiFine/Forge .jar in: {}", std::env::current_dir()?.display()); }
    let Some(jar) = ui::pick(&jars) else { bail!("Invalid selection") };
    let name = ui::ask("Custom profile name (Enter = default):");
    if name.contains(['/', '\\', ':']) || name.starts_with('.') { bail!("Invalid profile name"); }

    game::install(launcher, mc)?;
    let java = java::ensure(launcher, mc)?;
    let dir = launcher.minecraft_dir();
    ensure_profiles(dir)?;
    let before: HashSet<String> = game::installed(launcher).into_iter().collect();
    let mut cmd = Command::new(java);
    cmd.arg("-jar").arg(jar);
    if jar.to_lowercase().contains("optifine") {
        println!("In the OptiFine window set the folder to {} then click Install.", dir.display());
    } else {
        cmd.arg("--installClient").arg(dir);
    }
    if !cmd.status()?.success() { bail!("Installer failed"); }
    let Some(found) = game::installed(launcher).into_iter().find(|v| !before.contains(v)) else {
        bail!("No new profile was created");
    };
    if name.is_empty() { println!("Installed profile: {found}"); return Ok(()); }

    let versions = dir.join("versions");
    let target = versions.join(&name);
    // لا نحذف مجلدًا موجودًا (قد يحتوي ملفات المستخدم)
    if target.exists() { bail!("'{name}' already exists. Installed as {found}"); }
    fs::rename(versions.join(&found), &target)?;
    let json_path = target.join(format!("{name}.json"));
    fs::rename(target.join(format!("{found}.json")), &json_path)?;
    let old_jar = target.join(format!("{found}.jar"));
    if old_jar.exists() { fs::rename(old_jar, target.join(format!("{name}.jar")))?; }
    let mut json: serde_json::Value = serde_json::from_str(&fs::read_to_string(&json_path)?)?;
    json["id"] = name.clone().into();
    fs::write(json_path, serde_json::to_string_pretty(&json)?)?;
    println!("Installed profile: {name}");
    Ok(())
}
