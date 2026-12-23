//! Sherex AMD 2.7.28: the Mods page. The mods beside vodka.exe, of two kinds:
//!
//! - ViceHook mods: `mods\*.asi` (and their data folders there). The engine's mod loader starts
//!   `mods\ViceHook.dll`, which Kerosene brings, and ViceHook loads every `.asi` beside it.
//! - VISE plugins: `plugins\*.asi` and their `scripts\*.luau`. VISE (`vise_core.dll`, brought with
//!   Lafy Music) loads them.
//!
//! A mod is turned off by moving its `.asi` files into a `.disabled` folder beside them (VISE's own
//! convention: `plugins\.disabled`), with the scripts and phone apps VISE and phone-kit start by themselves
//! ([`switch_of`]), and on by moving them back. A mod installed from a `.zip` here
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
/// The settings files a mod's zip brought, kept as they came (same paths under it), so that a reset gives them back.
pub const ORIGINALS: &str = "mods-originais";
/// The largest of them kept, and what counts as one (nothing that runs, no pictures).
const ORIGINAL_MAX: usize = 256 * 1024;
const SETTINGS_EXT: &[&str] = &["ini", "json", "cfg", "toml", "txt", "xml", "csv"];
/// What a mod writes while it runs, by its extension: never a program, a script or a picture.
const DATA_EXT: &[&str] = &["ini", "json", "cfg", "toml", "txt", "xml", "csv", "dat", "sav", "db", "bin", "tmp", "bak", "off", "log"];
/// The model swaps the engine reads (`trocas\*.pack`: Uno com Escada).
const SWAPS: &str = "trocas";
/// The folders of a mod's files.
const HOMES: &[&str] = &["mods", "plugins", "scripts", SWAPS];
/// Folders in `mods`, `plugins` and `scripts` that no single mod owns.
const SHARED_DIRS: &[&str] =
    &[DISABLED, ".data", "lib", "examples", "phone_kit", "phonekit", "locales", "stream", "scripts", "addons", "themes", "kerosene", "lafy", "lafy-custom-radio"];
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
    /// The mod's id in the store it came from ([`crate::modstore`]); empty for a zip of the player's.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    store: String,
    /// The version the store installed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    version: String,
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
    /// Its id in the store, when it came from there.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub store: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModsState {
    pub items: Vec<ModItem>,
    /// `mods\ViceHook.dll` is there (Kerosene on): ViceHook mods load.
    pub vicehook: bool,
    /// `vise_core.dll` is there (Lafy Music on): VISE plugins load.
    pub vise: bool,
    /// The package carries the 4PlayersCoop (`coop\shvi\shvi_core.dll`): its option can turn it on.
    pub coop: bool,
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

/// The game's own files VISE's loader takes from `mods\stream\`.
const MODEL_EXT: &[&str] = &["zft", "zdr", "zdd", "ztd", "zcd", "zbn", "zmap", "ztyp", "zmt", "mrf", "zfd", "zmmd"];

fn is_asi(rel: &str) -> bool {
    has_ext_of(rel, &["asi"])
}

/// Sherex AMD 2.7.28 (22/12): what of a mod starts by itself, and where it waits while the mod is off, for the file
/// `rel`: its `.asi`, a script right in `scripts\` (VISE runs every `.luau` there, so a mod with only its `.asi` off
/// kept running: VICEHUSTLING's crew followed the player with the mod "off"), and an app of the phone, whole
/// (`scripts\phone_kit\apps\<app>`, which also brings VISE in, [`wants_vise`]). Since the store: a plain DLL right in
/// `mods\` (the engine's own loader starts it), a ViceHook Lua mod's `mods\scripts\<mod>\main.lua`, and a model
/// swap's `trocas\*.pack` (the engine reads only that folder's own files). Sherex AMD 3.0.28: a model of VISE's
/// loader, `mods\stream\<folder>` whole or a file right in `mods\stream\` (RDTK_'s Celta is only that); it waits
/// outside `stream`, which the loader reads with every folder in it.
fn switch_of(rel: &str) -> Option<(String, String)> {
    if is_asi(rel) {
        return Some((rel.to_string(), disabled_of(rel)));
    }
    let parts: Vec<&str> = rel.split('\\').collect();
    let is = |i: usize, name: &str| parts.get(i).is_some_and(|p| p.eq_ignore_ascii_case(name));
    let top = parts.len() == 2;
    if (top && is(0, "scripts") && has_ext_of(rel, &["luau"]))
        || (top && is(0, "mods") && has_ext_of(rel, &["dll"]) && !is(1, "ViceHook.dll"))
        || (top && is(0, SWAPS) && has_ext_of(rel, &["pack"]))
        || (parts.len() == 4 && is(0, "mods") && is(1, "scripts") && is(3, "main.lua"))
    {
        return Some((rel.to_string(), disabled_of(rel)));
    }
    if parts.len() > 4 && is(0, "scripts") && is(1, "phone_kit") && is(2, "apps") {
        let kit = parts[..2].join("\\");
        return Some((format!("{kit}\\{}\\{}", parts[2], parts[3]), format!("{kit}\\{DISABLED}\\{}", parts[3])));
    }
    if is(0, "mods") && is(1, "stream") && (parts.len() > 3 || (parts.len() == 3 && has_ext_of(rel, MODEL_EXT))) {
        return Some((parts[..3].join("\\"), format!("{}\\{DISABLED}\\{}", parts[0], parts[1..3].join("\\"))));
    }
    None
}

/// Every switch of a mod ([`switch_of`]), each once, the `.asi` files first.
fn switches(entry: &Entry) -> Vec<(String, String)> {
    let mut seen = std::collections::HashSet::new();
    let (asi, rest): (Vec<_>, Vec<_>) = entry
        .files
        .iter()
        .filter_map(|f| switch_of(f))
        .filter(|(on, _)| seen.insert(on.to_ascii_lowercase()))
        .partition(|(on, _)| is_asi(on));
    asi.into_iter().chain(rest).collect()
}

/// Where the file `rel` is while its mod is off (a phone app's file goes with its folder).
fn off_of(rel: &str) -> String {
    match switch_of(rel) {
        Some((on, off)) => format!("{off}{}", &rel[on.len()..]),
        None => disabled_of(rel),
    }
}

/// The mods turned off by a launcher that moved only their `.asi`: their scripts and phone apps go off too.
/// Returns their names.
pub fn settle(root: &Path) -> Vec<String> {
    let mut settled = Vec::new();
    for (name, entry) in load_manifest(root) {
        let (asi, rest): (Vec<_>, Vec<_>) = switches(&entry).into_iter().partition(|(on, _)| is_asi(on));
        let off = asi.iter().all(|(on, _)| !root.join(on).exists()) && asi.iter().any(|(_, off)| root.join(off).exists());
        if off && rest.iter().filter(|(on, off)| root.join(on).exists() && move_rel(root, on, off).is_ok()).count() > 0 {
            settled.push(name);
        }
    }
    settled
}

fn has_ext_of(name: &str, list: &[&str]) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| list.contains(&ext.to_ascii_lowercase().as_str()))
}

/// Sherex AMD 2.7.28 (22/12): what the mods installed from this page wrote since (settings, progress, logs), relative
/// to the root: the data files ([`DATA_EXT`]) in a mod's own folders that its install did not bring, and those beside
/// its `.asi` that carry its name (`mods\fightclub-state.ini`). Not what a mod's own installer or updater keeps.
pub fn written_since(root: &Path) -> Vec<String> {
    written_by(root, None)
}

/// [`written_since`], of the mod `only` alone (its id on the page) when given; a loose file counts as a mod too.
pub fn written_by(root: &Path, only: Option<&str>) -> Vec<String> {
    let mut manifest = load_manifest(root);
    if let Some((kind, file)) = only.and_then(|o| o.strip_prefix("f:")).and_then(|r| r.split_once(':'))
        && let Ok(rel) = loose_rel(kind, file)
    {
        manifest.insert(format!("f:{kind}:{file}"), Entry { files: vec![rel], ..Entry::default() });
    }
    let owned: std::collections::HashSet<String> = manifest
        .values()
        .flat_map(|e| &e.files)
        .flat_map(|f| [f.to_ascii_lowercase(), off_of(f).to_ascii_lowercase()])
        .collect();
    let mut found = std::collections::BTreeSet::new();
    let mut take = |rel: String| {
        let name = rel.rsplit('\\').next().unwrap_or_default().to_ascii_lowercase();
        if has_ext_of(&name, DATA_EXT) && name != "installed.txt" && !owned.contains(&rel.to_ascii_lowercase()) {
            found.insert(rel);
        }
    };
    for (_, entry) in manifest.iter().filter(|(name, _)| only.is_none_or(|o| o.strip_prefix("m:").unwrap_or(o) == name.as_str())) {
        let mut homes = std::collections::BTreeSet::new();
        for f in &entry.files {
            let parts: Vec<&str> = f.split('\\').collect();
            if let Some((on, off)) = switch_of(f).filter(|(on, _)| !is_asi(on) && parts.len() > 4 && on.contains("phone_kit")) {
                homes.extend([on, off]);
            } else if parts.len() > 2
                && ["mods", "plugins", "scripts"].contains(&parts[0].to_ascii_lowercase().as_str())
                && !SHARED_DIRS.contains(&parts[1].to_ascii_lowercase().as_str())
            {
                homes.insert(parts[..2].join("\\"));
            }
            // A script's own data (`vise.storage`: `scripts\.data\<script>.json`).
            if let Some(stem) = f.strip_prefix("scripts\\").and_then(|f| f.strip_suffix(".luau")).filter(|s| !s.contains('\\')) {
                let rel = format!("scripts\\.data\\{stem}.json");
                if root.join(&rel).is_file() {
                    take(rel);
                }
            }
            if parts.len() > 3 && parts[0].eq_ignore_ascii_case("mods") && parts[1].eq_ignore_ascii_case("scripts") {
                homes.insert(parts[..3].join("\\"));
            }
            let stem_of = f.rsplit_once('.').filter(|_| parts.len() == 2 && switch_of(f).is_some() && parts[0] != "scripts").map(|(s, _)| s);
            if let Some((dir, stem)) = stem_of.and_then(|f| f.rsplit_once('\\')).filter(|(_, s)| s.len() > 3) {
                for file in fs::read_dir(root.join(dir)).into_iter().flatten().flatten() {
                    let name = file.file_name().to_string_lossy().into_owned();
                    if file.file_type().is_ok_and(|t| t.is_file()) && name.to_ascii_lowercase().starts_with(&stem.to_ascii_lowercase()) {
                        take(format!("{dir}\\{name}"));
                    }
                }
            }
        }
        let mut open: Vec<String> = homes.into_iter().collect();
        while let Some(dir) = open.pop() {
            for file in fs::read_dir(root.join(&dir)).into_iter().flatten().flatten() {
                let name = file.file_name().to_string_lossy().into_owned();
                let rel = format!("{dir}\\{name}");
                match file.file_type() {
                    Ok(t) if t.is_dir() && !name.eq_ignore_ascii_case("update") => open.push(rel),
                    Ok(t) if t.is_file() => take(rel),
                    _ => {}
                }
            }
        }
    }
    found.into_iter().collect()
}

/// Kerosene's and VISE's own plugins (VISE's, Lafy Music's radio, phone-kit): their options in the launcher
/// put them there and take them away.
fn managed_file(kind: &str, file: &str) -> bool {
    let f = file.to_ascii_lowercase();
    match kind {
        "vicehook" => f == "kerosene.asi" || f == "vicehook.dll" || f == "vicelua.asi",
        "luau" => f == "phone_kit_runtime.luau",
        "troca" => false,
        _ => f.starts_with("vise-") || f == "hello.asi" || f == "lafy-custom-radio.asi" || f == "phone-kit.asi",
    }
}

/// The loose files right in `dir` (relative to the root) that `keep` takes.
fn files_in(root: &Path, dir: &str, keep: impl Fn(&str) -> bool) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join(dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| keep(n))
        .collect();
    names.sort();
    names
}

/// Sherex AMD 2.7.28: a mod here needs VISE (so the launcher puts it in even with Lafy Music off): a VISE
/// plugin of a mod (`plugins\*.asi` that is not VISE's own), a Luau script of one (`scripts\*.luau`), or an app on
/// the phone (`scripts\phone_kit\apps\*`, Vice Living's), which phone-kit runs on VISE.
pub fn wants_vise(root: &Path) -> bool {
    let app = fs::read_dir(root.join("scripts").join("phone_kit").join("apps"))
        .is_ok_and(|read| read.flatten().any(|e| e.path().is_dir()));
    app || !files_in(root, "plugins", |n| is_asi(n) && !managed_file("vise", n)).is_empty()
        || !files_in(root, "scripts", |n| has_ext_of(n, &["luau"]) && !managed_file("luau", n)).is_empty()
}

/// A mod here is written for ViceHook's Lua (`mods\scripts\<mod>\main.lua`), which `ViceLua.asi` runs.
pub fn wants_lua(root: &Path) -> bool {
    fs::read_dir(root.join("mods").join("scripts")).is_ok_and(|read| read.flatten().any(|e| e.path().join("main.lua").is_file()))
}

/// A mod here needs ViceHook even with Kerosene off: an `.asi` in `mods\` that is not Kerosene's, or a Lua mod.
pub fn wants_vicehook(root: &Path) -> bool {
    wants_lua(root) || !files_in(root, "mods", |n| is_asi(n) && !managed_file("vicehook", n)).is_empty()
}

/// The engine's own mod loader has something to start in `mods\` besides Kerosene: a DLL or what [`wants_vicehook`] says.
pub fn wants_loader(root: &Path) -> bool {
    wants_vicehook(root) || !files_in(root, "mods", |n| has_ext_of(n, &["dll"]) && !managed_file("vicehook", n)).is_empty()
}

/// A mod that is on brings models of its own (`mods\stream\`), which VISE's `vise-vfs.asi` puts in the game.
pub fn wants_stream(root: &Path) -> bool {
    load_manifest(root).values().any(|e| {
        e.files.iter().any(|f| f.to_ascii_lowercase().starts_with("mods\\stream\\")) && is_on(root, e)
    })
}

/// The mod is on: its `.asi` in place, or with none, any other of its switches.
fn is_on(root: &Path, entry: &Entry) -> bool {
    let parts = switches(entry);
    let asi = parts.iter().any(|(on, _)| is_asi(on));
    parts.iter().filter(|(on, _)| !asi || is_asi(on)).any(|(on, _)| root.join(on).exists())
}

/// Where the loose files of each kind live, and what of them counts as a mod.
const LOOSE: &[(&str, &str, &str)] = &[("vicehook", "mods", "asi"), ("vicehook", "mods", "dll"), ("vise", "plugins", "asi"), ("luau", "scripts", "luau"), ("troca", SWAPS, "pack")];

/// The mods beside vodka.exe (`root`), installed ones first, then the loose `.asi` files.
pub fn list(root: &Path) -> Result<ModsState> {
    let manifest = load_manifest(root);
    let mut items = Vec::new();
    let mut owned = std::collections::HashSet::new();
    for (name, entry) in &manifest {
        for f in &entry.files {
            owned.insert(f.to_ascii_lowercase());
            owned.insert(off_of(f).to_ascii_lowercase());
        }
        items.push(ModItem {
            id: format!("m:{name}"),
            name: name.clone(),
            kind: entry.kind.clone(),
            enabled: is_on(root, entry),
            managed: false,
            files: entry.files.len(),
            store: entry.store.clone(),
        });
    }
    for (kind, dir, ext) in LOOSE {
        for (sub, enabled) in [("", true), (DISABLED, false)] {
            let folder = if sub.is_empty() { dir.to_string() } else { format!("{dir}\\{sub}") };
            for file in files_in(root, &folder, |n| has_ext_of(n, &[ext]) && !n.eq_ignore_ascii_case("ViceHook.dll")) {
                if owned.contains(&format!("{folder}\\{file}").to_ascii_lowercase()) {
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
                    store: String::new(),
                });
            }
        }
    }
    Ok(ModsState {
        items,
        vicehook: root.join("mods\\ViceHook.dll").is_file(),
        vise: root.join("vise_core.dll").is_file(),
        coop: root.join("coop\\shvi\\shvi_core.dll").is_file(),
    })
}

/// Moves `from` to `to` (both relative to `root`; a file or a folder) when `from` is there.
fn move_rel(root: &Path, from: &str, to: &str) -> Result<()> {
    let (src, dst) = (root.join(from), root.join(to));
    if !src.exists() {
        return Ok(());
    }
    if let Some(dir) = dst.parent() {
        fs::create_dir_all(dir)?;
    }
    if dst.is_file() {
        fs::remove_file(&dst)?;
    }
    fs::rename(&src, &dst).with_context(|| format!("mover {from} para {to} (feche o jogo e tente de novo)"))
}

fn loose_rel(kind: &str, file: &str) -> Result<String> {
    let Some((_, dir, _)) = LOOSE.iter().find(|(k, _, ext)| *k == kind && has_ext_of(file, &[ext])) else {
        bail!("arquivo de mod desconhecido: {kind} {file}");
    };
    if file.contains(['\\', '/']) {
        bail!("nome de arquivo inválido: {file}");
    }
    Ok(format!("{dir}\\{file}"))
}

/// Turns the mod `id` on or off.
pub fn set_enabled(root: &Path, id: &str, on: bool) -> Result<()> {
    if let Some(name) = id.strip_prefix("m:") {
        let manifest = load_manifest(root);
        let entry = manifest.get(name).with_context(|| format!("mod {name} não encontrado"))?;
        // Off: the `.asi` first; on: last. Stopped halfway, the mod is off and [`settle`] finishes it.
        let mut parts = switches(entry);
        if on {
            parts.reverse();
        }
        for (at, off) in parts {
            if on { move_rel(root, &off, &at)? } else { move_rel(root, &at, &off)? }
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
            for rel in [f.clone(), off_of(f), format!("{ORIGINALS}\\{f}")] {
                let path = root.join(&rel);
                if path.is_file() {
                    fs::remove_file(&path).with_context(|| format!("apagar {rel} (feche o jogo e tente de novo)"))?;
                }
            }
        }
        // Folders the mod made and left empty.
        let mut dirs: Vec<PathBuf> = entry
            .files
            .iter()
            .flat_map(|f| [f.clone(), off_of(f), format!("{ORIGINALS}\\{f}")])
            .filter_map(|f| root.join(f).parent().map(Path::to_path_buf))
            .collect();
        dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
        dirs.dedup();
        for dir in dirs {
            // Up to the mods' own folders, while nothing is left in them.
            for at in dir.ancestors().take_while(|d| d.starts_with(root) && *d != root) {
                if HOMES.iter().any(|home| at == root.join(home)) || fs::remove_dir(at).is_err() {
                    break;
                }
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
        if file == "vodka-coop.exe" {
            bail!(
                "este é o 4PlayersCoop, que traz o próprio exe do jogo (vodka-coop.exe). O co-op dele já vem dentro do \
                 Sherex: ligue \"Co-op local (até 4 jogadores)\" no alto desta aba"
            );
        }
        if file.ends_with(".exe") && (file.starts_with("vodka") || file.starts_with("larp") || file.starts_with("clancy")) {
            bail!("este mod traz outro exe do jogo ({file}): ele roda no lugar do Sherex, não junto, e não foi instalado");
        }
    }
    let has = |name: &str| lower.iter().any(|p| p.iter().any(|c| c == name));
    let (has_mods, has_vise) = (has("mods"), has("plugins") || has("scripts"));
    let has_asi = lower.iter().any(|p| p.last().is_some_and(|f| is_asi(f)));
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
        } else if !has_mods && !has_vise && (ext == "asi" || (ext == "dll" && !has_asi && !PROXIES.contains(&file.as_str()))) {
            Some(format!("mods\\{}", orig.last().unwrap()))
        } else if !has_mods && !has_vise && !has_asi && ext == "luau" {
            vise = true;
            Some(format!("scripts\\{}", orig.last().unwrap()))
        } else {
            None
        };
        if let Some(dest) = dest.filter(|d| !d.ends_with('\\')) {
            files.push((i, dest));
        }
    }
    if !files.iter().any(|(_, d)| switch_of(d).is_some()) {
        bail!("não achei nenhum arquivo de mod (.asi, .dll, .luau ou modelo do jogo) neste zip para a pasta mods ou para o VISE");
    }
    // Only models: VISE's loader is what puts them in the game, and it goes in by itself ([`wants_stream`]).
    vise |= files.iter().filter_map(|(_, d)| switch_of(d)).all(|(on, _)| on.to_ascii_lowercase().starts_with("mods\\stream\\"));
    Ok(Plan { files, kind: if vise { "vise".into() } else { "vicehook".into() } })
}

/// Writes the files `dests` (relative to `root`), each from `read(its index)`: never over one that is there (on or
/// off), and a settings file also under [`ORIGINALS`]. Returns what it wrote and what was there already. An error
/// halfway, or nothing in it that starts a mod, leaves the folder as it was.
fn place(root: &Path, dests: &[String], mut read: impl FnMut(usize) -> Result<Vec<u8>>) -> Result<(Vec<String>, Vec<String>)> {
    let mut written: Vec<String> = Vec::new();
    let mut kept = Vec::new();
    let mut each = |written: &mut Vec<String>| -> Result<()> {
        for (i, dest) in dests.iter().enumerate() {
            let target = root.join(dest);
            if target.exists() || root.join(off_of(dest)).exists() {
                kept.push(dest.clone());
                continue;
            }
            let bytes = read(i)?;
            if bytes.len() <= ORIGINAL_MAX && has_ext_of(dest, SETTINGS_EXT) {
                let original = root.join(ORIGINALS).join(dest);
                original.parent().map_or(Ok(()), fs::create_dir_all)?;
                fs::write(&original, &bytes)?;
            }
            target.parent().map_or(Ok(()), fs::create_dir_all)?;
            written.push(dest.clone());
            fs::write(&target, bytes).with_context(|| format!("gravar {dest} (feche o jogo e tente de novo)"))?;
        }
        Ok(())
    };
    let done = each(&mut written);
    if done.is_err() || !written.iter().any(|d| switch_of(d).is_some()) {
        for d in &written {
            let _ = fs::remove_file(root.join(d));
            let _ = fs::remove_file(root.join(ORIGINALS).join(d));
        }
        written.clear();
    }
    done.map(|()| (written, kept))
}

/// What the store knows of a mod that is here.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Here {
    /// The mod's id on the Mods page ([`ModItem::id`]).
    pub id: String,
    pub enabled: bool,
    /// The version the store installed; empty for one installed otherwise.
    pub version: String,
}

/// The mod `store` of the store, here already: installed by it, or found by any of its `main` files (a zip installed
/// before, or a file put there by hand).
pub fn here(root: &Path, state: &ModsState, store: &str, main: &[String]) -> Option<Here> {
    let manifest = load_manifest(root);
    let wanted = |f: &str| main.iter().any(|m| m.eq_ignore_ascii_case(f));
    let entry = manifest
        .iter()
        .find(|(_, e)| e.store == store)
        .or_else(|| manifest.iter().find(|(_, e)| e.store.is_empty() && e.files.iter().any(|f| wanted(f))));
    if let Some((name, e)) = entry {
        return Some(Here { id: format!("m:{name}"), enabled: is_on(root, e), version: e.version.clone() });
    }
    state
        .items
        .iter()
        .filter(|i| !i.managed)
        .find(|i| {
            i.id.strip_prefix("f:")
                .and_then(|r| r.split_once(':'))
                .and_then(|(kind, file)| loose_rel(kind, file).ok())
                .is_some_and(|rel| wanted(&rel))
        })
        .map(|i| Here { id: i.id.clone(), enabled: i.enabled, version: String::new() })
}

/// Installs a mod of the store under `name`: the files `dests`, each from `read(its index)`. An error when it could
/// not, with nothing left behind.
pub fn install_store(
    root: &Path,
    name: &str,
    store: &str,
    version: &str,
    dests: &[String],
    read: impl FnMut(usize) -> Result<Vec<u8>>,
) -> Result<InstallReport> {
    if load_manifest(root).contains_key(name) {
        bail!("{name} já está instalado");
    }
    let (written, kept) = place(root, dests, read)?;
    if written.is_empty() {
        bail!("os arquivos de {name} já existem na pasta do jogo (outro mod usa os mesmos nomes): nada foi instalado");
    }
    record(root, name, store, version, written.clone())?;
    let mut message = format!("instalado: {} arquivo(s)", written.len());
    if !kept.is_empty() {
        message.push_str(&format!("; {} já existia(m) e ficou(aram) como estava(m)", kept.len()));
    }
    Ok(InstallReport { name: name.to_string(), installed: true, message })
}

/// Writes down the mod `name` of the store with the files it put here.
pub fn record(root: &Path, name: &str, store: &str, version: &str, files: Vec<String>) -> Result<()> {
    let mut manifest = load_manifest(root);
    let vise = files.iter().any(|f| f.starts_with("plugins\\") || f.starts_with("scripts\\"));
    let kind = if vise { "vise" } else { "vicehook" }.to_string();
    manifest.insert(name.to_string(), Entry { kind, files, store: store.to_string(), version: version.to_string() });
    save_manifest(root, &manifest)
}

/// The settings files the mod `name` came with ([`ORIGINALS`]), relative to the root.
pub fn originals_of(root: &Path, name: &str) -> Vec<String> {
    let entry = load_manifest(root).remove(name).unwrap_or_default();
    entry.files.into_iter().filter(|f| root.join(ORIGINALS).join(f).is_file()).collect()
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
    let dests: Vec<String> = plan.files.iter().map(|(_, dest)| dest.clone()).collect();
    let (written, kept) = place(root, &dests, |i| {
        let mut entry = archive.by_index(plan.files[i].0)?;
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes)?;
        Ok(bytes)
    })?;
    if written.is_empty() {
        return Ok(InstallReport {
            name,
            installed: false,
            message: "os arquivos deste mod já existem na pasta do jogo: nada foi instalado".into(),
        });
    }
    manifest.insert(name.clone(), Entry { kind: plan.kind.clone(), files: written.clone(), ..Entry::default() });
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
        message.push_str(". O VISE, que carrega os plugins, entra sozinho na próxima vez que o jogo abrir");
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

    /// RDTK_'s Celta 2014: three model files in a folder of `mods\stream\`, no `.asi` nor script.
    #[test]
    fn a_car_that_is_only_models_installs_and_turns_off_whole() {
        let p = plan(&e(&["Celta-V27/LEIA-ME.txt", "Celta-V27/mods/stream/Celta/akane.zft", "Celta-V27/mods/stream/Celta/akane_hi.zft"])).unwrap();
        assert_eq!(p.kind, "vise");
        let dests: Vec<String> = p.files.iter().map(|(_, d)| d.clone()).collect();
        assert_eq!(dests, ["mods\\stream\\Celta\\akane.zft", "mods\\stream\\Celta\\akane_hi.zft"]);

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        install_store(root, "Celta", "celta", "1", &dests, |_| Ok(b"RSC8".to_vec())).unwrap();
        let on = |root: &Path| root.join("mods\\stream\\Celta\\akane.zft").is_file();
        assert!(on(root) && wants_stream(root) && list(root).unwrap().items[0].enabled);
        set_enabled(root, "m:Celta", false).unwrap();
        // Nothing of it left where the loader looks.
        assert!(!on(root) && !root.join("mods\\stream\\Celta").exists() && !wants_stream(root));
        assert!(root.join("mods\\.disabled\\stream\\Celta\\akane_hi.zft").is_file() && !list(root).unwrap().items[0].enabled);
        set_enabled(root, "m:Celta", true).unwrap();
        assert!(on(root) && wants_stream(root));
        set_enabled(root, "m:Celta", false).unwrap();
        remove(root, "m:Celta").unwrap();
        assert!(!root.join("mods\\.disabled\\stream\\Celta").exists() && list(root).unwrap().items.is_empty());
        assert!(plan(&e(&["Pack/mods/stream/LEIA-ME.txt"])).is_err());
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
    fn a_vise_mod_or_a_phone_app_asks_for_vise() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("plugins").join(".disabled")).unwrap();
        fs::write(root.join("plugins").join("vise-menu.asi"), b"x").unwrap();
        fs::write(root.join("plugins").join("lafy-custom-radio.asi"), b"x").unwrap();
        fs::write(root.join("plugins").join(".disabled").join("drug-inv.asi"), b"x").unwrap();
        assert!(!wants_vise(root), "VISE's own and a turned-off mod ask for nothing");
        fs::write(root.join("plugins").join("ExtendedShops.asi"), b"x").unwrap();
        assert!(wants_vise(root));
        fs::remove_file(root.join("plugins").join("ExtendedShops.asi")).unwrap();
        fs::create_dir_all(root.join("scripts").join("phone_kit").join("apps").join("living-cars")).unwrap();
        assert!(wants_vise(root), "a phone app");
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
        m.insert("Foo".to_string(), Entry { kind: "vicehook".into(), files: vec!["mods\\Foo.asi".into(), "mods\\Foo\\d.txt".into()], ..Entry::default() });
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

    fn put(root: &Path, rel: &str) {
        let at = root.join(rel);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, rel).unwrap();
    }

    fn installed(root: &Path, name: &str, kind: &str, files: &[&str]) {
        let mut m = load_manifest(root);
        m.insert(name.into(), Entry { kind: kind.into(), files: files.iter().map(|f| f.to_string()).collect(), ..Entry::default() });
        save_manifest(root, &m).unwrap();
        files.iter().for_each(|f| put(root, f));
    }

    #[test]
    fn a_mod_turned_off_leaves_no_script_or_phone_app_running() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let (asi, luau) = ("plugins\\drug-inv.asi", "scripts\\drug_plug.luau");
        installed(root, "Drug", "vise", &[asi, luau, "scripts\\lib\\drug.luau", "scripts\\drug_tile.png"]);
        let app = "scripts\\phone_kit\\apps\\cars\\app.js";
        installed(root, "Living", "vicehook", &["mods\\Living.asi", app, "scripts\\phone_kit\\apps\\cars\\img\\a.png"]);
        assert!(wants_vise(root));
        set_enabled(root, "m:Drug", false).unwrap();
        set_enabled(root, "m:Living", false).unwrap();
        assert!(!root.join(luau).exists() && root.join("scripts\\.disabled\\drug_plug.luau").is_file());
        assert!(!root.join("scripts\\phone_kit\\apps\\cars").exists());
        assert!(root.join("scripts\\phone_kit\\.disabled\\cars\\img\\a.png").is_file());
        assert!(!wants_vise(root), "nothing on asks for VISE");
        assert!(list(root).unwrap().items.iter().all(|i| !i.enabled));
        set_enabled(root, "m:Drug", true).unwrap();
        set_enabled(root, "m:Living", true).unwrap();
        assert!([asi, luau, app].iter().all(|f| root.join(f).is_file()) && wants_vise(root));
        // Off as the older launcher left it (the `.asi` alone): finished here, and only for that mod.
        move_rel(root, asi, &disabled_of(asi)).unwrap();
        assert_eq!(settle(root), ["Drug"]);
        assert!(!root.join(luau).exists() && root.join(app).is_file());
        assert!(settle(root).is_empty());
        // Removed while off: every file goes, from where it waits.
        set_enabled(root, "m:Living", false).unwrap();
        remove(root, "m:Living").unwrap();
        remove(root, "m:Drug").unwrap();
        assert!(!root.join("scripts\\phone_kit\\.disabled\\cars").exists());
        assert!(!root.join("scripts\\.disabled\\drug_plug.luau").exists());
    }

    #[test]
    fn what_a_mod_wrote_is_told_from_what_its_install_brought() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        installed(root, "Shops", "vise", &["plugins\\Shops.asi", "plugins\\Shops\\list.txt", "scripts\\lib\\s.luau"]);
        installed(root, "FightClub", "vicehook", &["mods\\FightClub.asi"]);
        for f in [
            "plugins\\Shops\\Shops.ini", "plugins\\Shops\\data\\kept.txt", "plugins\\Shops\\installed.txt",
            "plugins\\Shops\\Uninstall.exe", "plugins\\Shops\\new.png", "plugins\\Shops\\update\\old.ini",
            "scripts\\lib\\other.json", "mods\\fightclub-state.ini", "mods\\ByHand.ini",
        ] {
            put(root, f);
        }
        let want = ["mods\\fightclub-state.ini", "plugins\\Shops\\Shops.ini", "plugins\\Shops\\data\\kept.txt"];
        assert_eq!(written_since(root), want);
        set_enabled(root, "m:FightClub", false).unwrap();
        assert_eq!(written_since(root), want, "a mod that is off counts too");
    }
}
