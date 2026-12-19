//! Sherex AMD 2.7.28: the Mods page. The mods beside vodka.exe, of two kinds:
//!
//! - ViceHook mods: `mods\*.asi` (and their data folders there). The engine's mod loader starts
//!   `mods\ViceHook.dll`, which Kerosene brings, and ViceHook loads every `.asi` beside it.
//! - VISE plugins: `plugins\*.asi` and their `scripts\*.luau`. VISE (`vise_core.dll`, brought with
//!   Lafy Music) loads them.
//!
//! A mod is turned off by moving its `.asi` files into a `.disabled` folder beside them (VISE's own
//! convention: `plugins\.disabled`), and on by moving them back. A mod installed from a `.zip` here
//! is written down in `mods\sherex-mods.json` with every file it put down, so it can be turned off
//! and removed whole; a loose `.asi` found in those folders is shown too. The launcher's own
//! (Kerosene, VISE's plugins) are shown but left to their options.
//!
//! An install never runs anything from the zip, never writes over a file that is there already
//! (ViceHook, Kerosene, another mod's), and refuses a zip that would put a stand-in for a Windows
//! DLL beside the game (`dxgi.dll`, `version.dll`... over the layer's own D3D12 and DXGI) or that
//! brings another build of the game's executable.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

/// The record of the mods installed from this page, under vodka.exe's folder.
const MANIFEST: &str = "mods\\sherex-mods.json";
/// Where an `.asi` that is off waits, inside its own folder.
const DISABLED: &str = ".disabled";
/// Windows and Direct3D DLL names a mod puts beside a game to load itself: here they would stand in
/// front of the layer's own D3D12 and DXGI (or of VISE's and Kerosene's loaders).
const PROXIES: &[&str] = &[
    "dxgi.dll", "d3d12.dll", "d3d11.dll", "dinput8.dll", "version.dll", "winmm.dll", "winhttp.dll",
    "dsound.dll", "xinput1_3.dll", "xinput1_4.dll", "xinput9_1_0.dll",
];

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
struct Entry {
    /// `vicehook` or `vise`, for the page.
    kind: String,
    /// Every file the install put down, relative to vodka.exe's folder (`\` separated).
    files: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModItem {
    /// `m:<name>` for an installed mod, `f:<kind>:<file>` for a loose `.asi`.
    pub id: String,
    pub name: String,
    pub kind: String,
    pub enabled: bool,
    /// Kerosene or VISE's own: shown, left to the launcher's options.
    pub managed: bool,
    pub files: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModsState {
    pub items: Vec<ModItem>,
    /// `mods\ViceHook.dll` is there (Kerosene on): ViceHook mods load.
    pub vicehook: bool,
    /// `vise_core.dll` is there (Lafy Music on): VISE plugins load.
    pub vise: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallReport {
    pub name: String,
    pub installed: bool,
    pub message: String,
}

fn manifest_path(root: &Path) -> PathBuf {
    root.join(MANIFEST)
}

fn load_manifest(root: &Path) -> BTreeMap<String, Entry> {
    fs::read_to_string(manifest_path(root))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_manifest(root: &Path, manifest: &BTreeMap<String, Entry>) -> Result<()> {
    let path = manifest_path(root);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(&path, serde_json::to_string_pretty(manifest)?).with_context(|| format!("gravar {}", path.display()))
}

/// The `.disabled` place of a file given relative to the root (`mods\x.asi` -> `mods\.disabled\x.asi`).
fn disabled_of(rel: &str) -> String {
    match rel.rsplit_once('\\') {
        Some((dir, file)) => format!("{dir}\\{DISABLED}\\{file}"),
        None => format!("{DISABLED}\\{rel}"),
    }
}

fn is_asi(rel: &str) -> bool {
    rel.to_ascii_lowercase().ends_with(".asi")
}

/// Kerosene's and VISE's own plugins: their options in the launcher put them there and take them away.
fn managed_file(kind: &str, file: &str) -> bool {
    let f = file.to_ascii_lowercase();
    match kind {
        "vicehook" => f == "kerosene.asi",
        _ => f.starts_with("vise-") || f == "hello.asi",
    }
}

/// The mods beside vodka.exe (`root`), installed ones first, then the loose `.asi` files.
pub fn list(root: &Path) -> Result<ModsState> {
    let manifest = load_manifest(root);
    let mut items = Vec::new();
    let mut owned = std::collections::HashSet::new();
    for (name, entry) in &manifest {
        let asis: Vec<&String> = entry.files.iter().filter(|f| is_asi(f)).collect();
        for f in &entry.files {
            owned.insert(f.to_ascii_lowercase());
            owned.insert(disabled_of(f).to_ascii_lowercase());
        }
        let enabled = asis.iter().any(|f| root.join(f.as_str()).is_file());
        items.push(ModItem {
            id: format!("m:{name}"),
            name: name.clone(),
            kind: entry.kind.clone(),
            enabled,
            managed: false,
            files: entry.files.len(),
        });
    }
    for (kind, dir) in [("vicehook", "mods"), ("vise", "plugins")] {
        for (sub, enabled) in [("", true), (DISABLED, false)] {
            let folder = if sub.is_empty() { root.join(dir) } else { root.join(dir).join(sub) };
            let Ok(read) = fs::read_dir(&folder) else { continue };
            let mut names: Vec<String> = read
                .flatten()
                .filter(|e| e.path().is_file())
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| is_asi(n))
                .collect();
            names.sort();
            for file in names {
                let rel = if sub.is_empty() { format!("{dir}\\{file}") } else { format!("{dir}\\{sub}\\{file}") };
                if owned.contains(&rel.to_ascii_lowercase()) {
                    continue;
                }
                let stem = file.rsplit_once('.').map_or(file.as_str(), |(s, _)| s).to_string();
                items.push(ModItem {
                    id: format!("f:{kind}:{file}"),
                    name: stem,
                    kind: kind.to_string(),
                    enabled,
                    managed: managed_file(kind, &file),
                    files: 1,
                });
            }
        }
    }
    Ok(ModsState {
        items,
        vicehook: root.join("mods\\ViceHook.dll").is_file(),
        vise: root.join("vise_core.dll").is_file(),
    })
}

/// Moves `from` to `to` (both relative to `root`) when `from` is there.
fn move_rel(root: &Path, from: &str, to: &str) -> Result<()> {
    let (src, dst) = (root.join(from), root.join(to));
    if !src.is_file() {
        return Ok(());
    }
    if let Some(dir) = dst.parent() {
        fs::create_dir_all(dir)?;
    }
    if dst.exists() {
        fs::remove_file(&dst)?;
    }
    fs::rename(&src, &dst).with_context(|| format!("mover {from} para {to} (feche o jogo e tente de novo)"))
}

fn loose_rel(kind: &str, file: &str) -> Result<String> {
    if file.contains(['\\', '/']) || !is_asi(file) {
        bail!("nome de arquivo inválido: {file}");
    }
    let dir = match kind {
        "vicehook" => "mods",
        "vise" => "plugins",
        _ => bail!("tipo de mod desconhecido: {kind}"),
    };
    Ok(format!("{dir}\\{file}"))
}

/// Turns the mod `id` on or off.
pub fn set_enabled(root: &Path, id: &str, on: bool) -> Result<()> {
    if let Some(name) = id.strip_prefix("m:") {
        let manifest = load_manifest(root);
        let entry = manifest.get(name).with_context(|| format!("mod {name} não encontrado"))?;
        for f in entry.files.iter().filter(|f| is_asi(f)) {
            let off = disabled_of(f);
            if on { move_rel(root, &off, f)? } else { move_rel(root, f, &off)? }
        }
        return Ok(());
    }
    if let Some(rest) = id.strip_prefix("f:") {
        let (kind, file) = rest.split_once(':').context("mod inválido")?;
        if managed_file(kind, file) {
            bail!("{file} é do launcher: ligue ou desligue pela opção dele (Kerosene ou Lafy Music)");
        }
        let rel = loose_rel(kind, file)?;
        let off = disabled_of(&rel);
        return if on { move_rel(root, &off, &rel) } else { move_rel(root, &rel, &off) };
    }
    bail!("mod inválido: {id}")
}

/// Removes the mod `id`: the files its install put down (wherever on or off), or the loose `.asi`.
pub fn remove(root: &Path, id: &str) -> Result<()> {
    if let Some(name) = id.strip_prefix("m:") {
        let mut manifest = load_manifest(root);
        let entry = manifest.remove(name).with_context(|| format!("mod {name} não encontrado"))?;
        for f in &entry.files {
            for rel in [f.clone(), disabled_of(f)] {
                let path = root.join(&rel);
                if path.is_file() {
                    fs::remove_file(&path).with_context(|| format!("apagar {rel} (feche o jogo e tente de novo)"))?;
                }
            }
        }
        // Folders the mod made and left empty.
        let mut dirs: Vec<PathBuf> = entry.files.iter().filter_map(|f| root.join(f).parent().map(Path::to_path_buf)).collect();
        dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
        dirs.dedup();
        for dir in dirs {
            if dir != root.join("mods") && dir != root.join("plugins") && dir != root.join("scripts") {
                let _ = fs::remove_dir(&dir);
            }
        }
        return save_manifest(root, &manifest);
    }
    if let Some(rest) = id.strip_prefix("f:") {
        let (kind, file) = rest.split_once(':').context("mod inválido")?;
        if managed_file(kind, file) {
            bail!("{file} é do launcher: tire pela opção dele (Kerosene ou Lafy Music)");
        }
        let rel = loose_rel(kind, file)?;
        for r in [rel.clone(), disabled_of(&rel)] {
            let path = root.join(&r);
            if path.is_file() {
                fs::remove_file(&path).with_context(|| format!("apagar {r} (feche o jogo e tente de novo)"))?;
            }
        }
        return Ok(());
    }
    bail!("mod inválido: {id}")
}

/// Where the files of a zip go, before anything is written ([`plan`]).
#[derive(Debug, PartialEq)]
struct Plan {
    /// (index in the zip, destination relative to the root).
    files: Vec<(usize, String)>,
    kind: String,
}

/// Plans an install from the zip's entries (`(path inside the zip, is a folder)`): a `mods` folder goes
/// to `mods\`, `plugins` and `scripts` folders (often under `bin\`) to VISE's, and with neither the
/// `.asi` files to `mods\`. Installers, scripts of the shell and documents are left out.
fn plan(entries: &[(String, bool)]) -> Result<Plan> {
    let lower: Vec<Vec<String>> = entries
        .iter()
        .map(|(p, _)| p.replace('\\', "/").split('/').filter(|c| !c.is_empty()).map(str::to_ascii_lowercase).collect())
        .collect();
    let original: Vec<Vec<String>> = entries
        .iter()
        .map(|(p, _)| p.replace('\\', "/").split('/').filter(|c| !c.is_empty()).map(str::to_string).collect())
        .collect();
    for (i, parts) in lower.iter().enumerate() {
        if entries[i].1 {
            continue;
        }
        let Some(file) = parts.last() else { continue };
        let inside_mod_folder = parts.iter().any(|c| c == "mods" || c == "plugins");
        if PROXIES.contains(&file.as_str()) && !inside_mod_folder {
            bail!(
                "este mod põe um {file} ao lado do jogo, no lugar de uma DLL do Windows: ele brigaria com o motor do Sherex \
                 (que faz o D3D12 e o DXGI) e não foi instalado"
            );
        }
        if file.ends_with(".exe") && (file.starts_with("vodka") || file.starts_with("larp") || file.starts_with("clancy")) {
            bail!("este mod traz outro exe do jogo ({file}): ele roda no lugar do Sherex, não junto, e não foi instalado");
        }
    }
    let has = |name: &str| lower.iter().any(|p| p.iter().any(|c| c == name));
    let (has_mods, has_vise) = (has("mods"), has("plugins") || has("scripts"));
    let mut files = Vec::new();
    let mut vise = false;
    for (i, parts) in lower.iter().enumerate() {
        if entries[i].1 || parts.is_empty() {
            continue;
        }
        let file = parts.last().unwrap();
        let ext = file.rsplit_once('.').map_or("", |(_, e)| e);
        let installer = matches!(ext, "bat" | "cmd" | "ps1" | "sh" | "msi")
            || (ext == "exe" && (file.contains("setup") || file.contains("install") || file.contains("update")));
        if installer {
            continue;
        }
        let orig = &original[i];
        let dest = if let Some(at) = parts.iter().position(|c| c == "mods") {
            Some(format!("mods\\{}", orig[at + 1..].join("\\")))
        } else if let Some(at) = parts.iter().position(|c| c == "plugins" || c == "scripts") {
            vise = true;
            Some(format!("{}\\{}", parts[at], orig[at + 1..].join("\\")))
        } else if !has_mods && !has_vise && ext == "asi" {
            Some(format!("mods\\{}", orig.last().unwrap()))
        } else {
            None
        };
        if let Some(dest) = dest.filter(|d| !d.ends_with('\\')) {
            files.push((i, dest));
        }
    }
    if !files.iter().any(|(_, d)| is_asi(d)) {
        bail!("não achei nenhum arquivo de mod (.asi) neste zip para a pasta mods ou para o VISE");
    }
    Ok(Plan { files, kind: if vise { "vise".into() } else { "vicehook".into() } })
}

/// Installs the mod in the zip at `zip` beside vodka.exe (`root`): see [`plan`]. Nothing is written over.
pub fn install_zip(root: &Path, zip: &Path) -> Result<InstallReport> {
    let name = zip
        .file_stem()
        .and_then(|s| s.to_str())
        .context("nome do zip inválido")?
        .trim()
        .to_string();
    let mut manifest = load_manifest(root);
    if manifest.contains_key(&name) {
        bail!("o mod {name} já está instalado: remova antes de instalar de novo");
    }
    let file = fs::File::open(zip).with_context(|| format!("abrir {}", zip.display()))?;
    let mut archive = zip::ZipArchive::new(file).context("o arquivo não é um .zip válido")?;
    let mut entries = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let path = entry.enclosed_name().context("um caminho do zip sai da pasta: não instalado")?;
        entries.push((path.to_string_lossy().into_owned(), entry.is_dir()));
    }
    let plan = match plan(&entries) {
        Ok(plan) => plan,
        Err(why) => return Ok(InstallReport { name, installed: false, message: why.to_string() }),
    };
    let mut written = Vec::new();
    let mut kept = Vec::new();
    for (index, dest) in &plan.files {
        let target = root.join(dest);
        if target.exists() || root.join(disabled_of(dest)).exists() {
            kept.push(dest.clone());
            continue;
        }
        if let Some(dir) = target.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut entry = archive.by_index(*index)?;
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes)?;
        fs::write(&target, bytes).with_context(|| format!("gravar {dest} (feche o jogo e tente de novo)"))?;
        written.push(dest.clone());
    }
    if !written.iter().any(|d| is_asi(d)) {
        // Every .asi was there already: nothing of this mod would be new.
        for d in &written {
            let _ = fs::remove_file(root.join(d));
        }
        return Ok(InstallReport {
            name,
            installed: false,
            message: "os arquivos .asi deste mod já existem na pasta do jogo: nada foi instalado".into(),
        });
    }
    manifest.insert(name.clone(), Entry { kind: plan.kind.clone(), files: written.clone() });
    save_manifest(root, &manifest)?;
    let mut message = format!("instalado: {} arquivo(s)", written.len());
    if !kept.is_empty() {
        message.push_str(&format!("; {} já existia(m) e ficou(aram) como estava(m) ({})", kept.len(), kept.join(", ")));
    }
    let state = list(root)?;
    if plan.kind == "vicehook" && !state.vicehook {
        message.push_str(". Para carregar, ligue o Kerosene (ele traz o ViceHook, que carrega os mods da pasta mods)");
    }
    if plan.kind == "vise" && !state.vise {
        message.push_str(". Para carregar, ligue o Lafy Music (ele traz o VISE, que carrega os plugins)");
    }
    Ok(InstallReport { name, installed: true, message })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(paths: &[&str]) -> Vec<(String, bool)> {
        paths.iter().map(|p| (p.to_string(), p.ends_with('/'))).collect()
    }

    #[test]
    fn a_mods_folder_goes_to_mods_and_installers_stay_out() {
        let p = plan(&e(&["Install.cmd", "install.ps1", "mods/ViceLiving.asi", "mods/ViceLiving/data.json", "phone-apps/a.js"]))
            .unwrap();
        assert_eq!(p.kind, "vicehook");
        let dests: Vec<&str> = p.files.iter().map(|(_, d)| d.as_str()).collect();
        assert_eq!(dests, ["mods\\ViceLiving.asi", "mods\\ViceLiving\\data.json"]);
    }

    #[test]
    fn vise_plugins_and_scripts_under_bin_go_to_vise() {
        let p = plan(&e(&[
            "ExtendedShops-1.2.0/ExtendedShops-Setup-1.2.0.exe",
            "ExtendedShops-1.2.0/bin/plugins/ExtendedShops.asi",
            "ExtendedShops-1.2.0/bin/plugins/ExtendedShops/converter/esconvert.exe",
            "ExtendedShops-1.2.0/bin/scripts/ExtendedShops_pause_icon.luau",
            "ExtendedShops-1.2.0/README.md",
        ]))
        .unwrap();
        assert_eq!(p.kind, "vise");
        let dests: Vec<&str> = p.files.iter().map(|(_, d)| d.as_str()).collect();
        assert_eq!(
            dests,
            [
                "plugins\\ExtendedShops.asi",
                "plugins\\ExtendedShops\\converter\\esconvert.exe",
                "scripts\\ExtendedShops_pause_icon.luau"
            ]
        );
    }

    #[test]
    fn a_lone_asi_goes_to_mods() {
        let p = plan(&e(&["FightClub.asi"])).unwrap();
        assert_eq!(p.files, [(0, "mods\\FightClub.asi".to_string())]);
    }

    #[test]
    fn a_windows_dll_stand_in_or_another_game_exe_is_refused() {
        let menyoo = plan(&e(&["Menyoo/dxgi.dll", "Menyoo/bins/both/MenyooDX12.dll", "Menyoo/Install-Menyoo.cmd"]));
        assert!(menyoo.unwrap_err().to_string().contains("dxgi.dll"));
        let coop = plan(&e(&["vodka-coop.exe", "runtime/shvi/plugins/story_probe.asi"]));
        assert!(coop.unwrap_err().to_string().contains("vodka-coop.exe"));
        // A DLL of that name inside a mods folder is the mod's own business there.
        assert!(plan(&e(&["mods/x.asi", "mods/x/version.dll"])).is_ok());
    }

    #[test]
    fn a_zip_without_an_asi_is_refused() {
        assert!(plan(&e(&["readme.txt", "scripts.bat"])).is_err());
    }

    #[test]
    fn turning_off_and_on_moves_the_asi_and_removing_takes_every_file() {
        let root = std::env::temp_dir().join(format!("sherex-mods-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("mods\\Foo")).unwrap();
        fs::write(root.join("mods\\Foo.asi"), b"a").unwrap();
        fs::write(root.join("mods\\Foo\\d.txt"), b"d").unwrap();
        fs::write(root.join("mods\\Kerosene.asi"), b"k").unwrap();
        let mut m = BTreeMap::new();
        m.insert("Foo".to_string(), Entry { kind: "vicehook".into(), files: vec!["mods\\Foo.asi".into(), "mods\\Foo\\d.txt".into()] });
        save_manifest(&root, &m).unwrap();
        let state = list(&root).unwrap();
        assert_eq!(state.items.len(), 2);
        assert!(state.items.iter().any(|i| i.id == "f:vicehook:Kerosene.asi" && i.managed));
        set_enabled(&root, "m:Foo", false).unwrap();
        assert!(root.join("mods\\.disabled\\Foo.asi").is_file() && !root.join("mods\\Foo.asi").exists());
        assert!(!list(&root).unwrap().items.iter().find(|i| i.id == "m:Foo").unwrap().enabled);
        set_enabled(&root, "m:Foo", true).unwrap();
        assert!(root.join("mods\\Foo.asi").is_file());
        assert!(set_enabled(&root, "f:vicehook:Kerosene.asi", false).is_err());
        remove(&root, "m:Foo").unwrap();
        assert!(!root.join("mods\\Foo.asi").exists() && !root.join("mods\\Foo").exists());
        assert!(root.join("mods\\Kerosene.asi").is_file());
        let _ = fs::remove_dir_all(&root);
    }
}
