use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::{
    config::{self, Config, GAME_EXE},
    settings::{self, DEFAULT, SETTINGS, Values},
};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Play,
    Shaders,
    Profile,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Play => "Play",
            Self::Shaders => "Prepare Shaders",
            Self::Profile => "NVIDIA Shader Profile",
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    kind: Kind,
    active: bool,
    message: String,
    done: Option<u64>,
    total: Option<u64>,
    /// Sherex AMD: bytes of game files read while the shaders are looked for (`SCAN`).
    scanned: Option<u64>,
    scan_total: Option<u64>,
    /// Sherex AMD: the game's pipelines made after the shaders (`PIPELINES`).
    pipelines: Option<u64>,
    pipelines_total: Option<u64>,
    failed: bool,
}

#[derive(Serialize, Clone)]
pub struct Line {
    pub source: &'static str,
    pub text: String,
}

#[derive(Default)]
struct Active {
    kind: Option<Kind>,
    child: Option<Child>,
    cancelled: bool,
}

#[derive(Clone, Default)]
pub struct Runner {
    active: Arc<Mutex<Active>>,
}

pub fn command(path: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    command
}

fn ps_single_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

#[cfg(windows)]
pub(crate) fn run_nvprofile_elevated(exe: &Path, root: &Path) -> bool {
    let script = format!(
        "$p = Start-Process -FilePath {} -ArgumentList 'nvprofile' -WorkingDirectory {} -Verb RunAs -Wait -PassThru; exit $p.ExitCode",
        ps_single_quote(&exe.to_string_lossy()),
        ps_single_quote(&root.to_string_lossy()),
    );
    command("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .status()
        .is_ok_and(|s| s.success() || s.code() == Some(3))
}

#[cfg(not(windows))]
pub(crate) fn run_nvprofile_elevated(_exe: &Path, _root: &Path) -> bool {
    false
}

/// Warns in the launcher console before Play / Prepare Shaders when foreign
/// files (such as Victory/ReVictory or LarpCity shader packs) are mixed into
/// VODKA's `shader-replace/` folder.
fn warn_foreign_shaders(config: &Config, root: &Path, output: &mut Output) {
    let Some(dir) = crate::pcsetup::resolve_shader_replace_dir(config, root) else {
        return;
    };
    let audit = crate::pcsetup::audit_shader_replace(&dir);
    if audit.foreign_files.is_empty() {
        return;
    }
    let marker = if audit.has_victory_marker {
        " (Victory / ReVictory shader pack detected)"
    } else {
        ""
    };
    output.note(&format!(
        "Warning: found {} foreign file(s) in shader-replace{marker} — foreign shader packs can cause missing pipelines or a black 3D world. Open PC Setup -> Remove foreign shaders to clean it.",
        audit.foreign_files.len(),
    ));
}

/// Silently ensures the NVIDIA driver shader-heap profile is registered for
/// `vodka.exe` before launching Play; prompts UAC once only when exit code 2
/// indicates the profile needs administrator privileges to be created/updated.
fn ensure_nvprofile(exe: &Path, root: &Path, output: &mut Output) {
    let is_nvidia = crate::hardware::detect()
        .gpu
        .is_some_and(|gpu| gpu.to_ascii_lowercase().contains("nvidia"));
    if !is_nvidia || !exe.is_file() {
        return;
    }
    let Ok(status) = command(exe).current_dir(root).arg("nvprofile").status() else {
        return;
    };
    if status.code() == Some(2) {
        output.message("Applying NVIDIA driver shader profile (UAC prompt)…");
        output.note("NVIDIA driver shader heap profile needs one-time administrator approval.");
        if run_nvprofile_elevated(exe, root) {
            output.note("NVIDIA driver shader heap profile applied.");
        } else {
            output.note("Skipped NVIDIA driver shader heap profile (elevation canceled or failed); continuing launch.");
        }
    }
}

pub fn runtime_dir(exe: &Path) -> Result<PathBuf> {
    config::validate_path("larpExe", exe)?;
    Ok(exe
        .parent()
        .context("The LARP executable needs a parent directory")?
        .to_owned())
}

fn resolve_runtime_dir(root: &Path, game_dir: &Path, subdir: &str, marker: &str) -> Option<PathBuf> {
    [root.join(subdir), game_dir.join("bin").join(subdir)]
        .into_iter()
        .find(|dir| dir.join(marker).is_file())
}

fn resolve_mfg_unlocker(
    root: &Path,
    game_dir: &Path,
    launch: &config::LaunchOptions,
    streamline_present: bool,
) -> Result<Option<PathBuf>> {
    if !launch.use_mfg_unlocker || !streamline_present {
        return Ok(None);
    }
    if !launch.mfg_unlocker.as_os_str().is_empty() {
        config::validate_path("mfgUnlocker", &launch.mfg_unlocker)?;
        return Ok(Some(launch.mfg_unlocker.clone()));
    }
    Ok([
        root.join("mfg").join("MFGUnlocker.dll"),
        game_dir.join("bin").join("mfg").join("MFGUnlocker.dll"),
    ]
    .into_iter()
    .find(|file| file.is_file()))
}

/// SHEREXXX 3.0.28: how many frames XeSS makes past what Intel's DLL gives this card by itself (3 to 6), or
/// nothing when the unlocker has no part in it. AMD: whatever multiplier the player picked with XeSS, here
/// or in F10 (settings.ini stops at 4x; 5x and 6x are the launcher's). NVIDIA: only its own switch, in place
/// of DLSS frame generation. It goes by the card, not by the `streamline` folder: the package always has
/// that folder, and with the old test an AMD card never got past 2x.
fn xess_unlocked_frames(maker: &str, launch: &config::LaunchOptions, settings: &crate::settings::Values) -> Option<u32> {
    let asked = launch.xemfg_frames.clamp(2, 6);
    match maker {
        "nvidia" => launch.xemfg_nvidia.then_some(asked),
        "amd" if settings.get("frame_generator").is_some_and(|g| g == "xess") => {
            match settings.get("frame_generation").map(String::as_str) {
                Some("3x") => Some(3),
                Some("4x") if launch.use_mfg_unlocker && asked > 4 => Some(asked),
                Some("4x") => Some(4),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The MFG Unlocker's overlay settings, beside the working directory.
const MFG_UI_INI: &str = "RTX40MFG-UI.ini";
/// The MFG Unlocker's runtime configuration JSON, beside the working directory.
const MFG_CONFIG_JSON: &str = "RTXMFG-Universal.json";
/// Win32 `VK_NONAME` (0xFC = 252): accepted by MFGUnlocker's `[Overlay] ToggleKey` range check
/// (`0x08..=0xFE`, rejecting `0` and modifier/Win/Esc keys) while never produced by any physical
/// keyboard — frees `Backspace` (the default `8`) for the game and keeps the overlay closed.
const MFG_NO_TOGGLE_KEY: &str = "252";

/// Updates (or inserts) a `key=value` entry in `section_name` (case-insensitive, e.g. `[Overlay]`)
/// of an INI file, preserving all other lines and sections.
fn ini_set(text: &str, section_name: &str, key_name: &str, value: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let target_section = section_name.to_ascii_lowercase();
    let mut section = String::new();
    let mut section_end = None;
    for (i, line) in lines.iter_mut().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            section = trimmed.to_ascii_lowercase();
            continue;
        }
        if section == target_section {
            section_end = Some(i + 1);
            if let Some((key, _)) = trimmed.split_once('=') {
                if key.trim().eq_ignore_ascii_case(key_name) {
                    *line = format!("{key_name}={value}");
                    return lines.join("\r\n") + "\r\n";
                }
            }
        }
    }
    match section_end.or_else(|| {
        lines
            .iter()
            .position(|l| l.trim().eq_ignore_ascii_case(section_name))
            .map(|i| i + 1)
    }) {
        Some(at) => lines.insert(at, format!("{key_name}={value}")),
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(section_name.to_owned());
            lines.push(format!("{key_name}={value}"));
        }
    }
    lines.join("\r\n") + "\r\n"
}

/// Prepares `RTX40MFG-UI.ini` for launcher-managed XeMFG: never auto-opens the first-launch menu,
/// disables the `Backspace` hotkey (`ToggleKey=252`), and keeps `ProxyBackBuffers=1`.
fn mfg_ui_ini_for_xemfg(text: &str) -> String {
    let out = ini_set(text, "[Overlay]", "FirstLaunchMenuShown", "1");
    let out = ini_set(&out, "[Overlay]", "ToggleKey", MFG_NO_TOGGLE_KEY);
    ini_set(&out, "[XeMFG]", "ProxyBackBuffers", "1")
}

/// Prepares `RTXMFG-Universal.json` for launcher-managed XeMFG with the chosen multiplier (`2..=6`),
/// preserving unrelated keys if an existing valid JSON object is present.
/// When `standalone` is `false` (OptiScaler SDK route), `xemfgStandalone` is kept `0` so MFGUnlocker
/// unlocks Intel's `libxess_fg.dll` directly for the engine's native XeFG swap chain.
fn mfg_universal_json_for_xemfg(existing: &str, frames: u32, standalone: bool) -> String {
    let frames = frames.clamp(2, 6);
    let standalone_flag = u32::from(standalone);
    let mut map = serde_json::from_str::<serde_json::Value>(existing)
        .ok()
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_else(|| {
            serde_json::json!({
                "followGame": true,
                "mode": "follow",
                "multiplier": 2,
                "dynamicTargetFrameRate": 0,
                "dlssgPreset": 0,
                "dlssgDefaults": 1,
                "vsyncMode": 0,
                "reflexFrameLimitFps": 0,
                "generatedOnlyDebug": false,
                "intervalLogging": false,
                "version": 13,
                "xemfgStandalone": standalone_flag,
                "xemfgFrames": frames,
                "xemfgDynamic": 0,
                "xemfgTargetFps": 0,
                "xemfgRounding": 1,
                "xemfgAllow1x": 1,
                "xemfgTargetAsCap": 0
            })
            .as_object()
            .unwrap()
            .clone()
        });
    map.insert("version".into(), serde_json::json!(13));
    map.insert("xemfgStandalone".into(), serde_json::json!(standalone_flag));
    map.insert("xemfgFrames".into(), serde_json::json!(frames));
    map.insert("xemfgDynamic".into(), serde_json::json!(0));
    map.insert("xemfgTargetFps".into(), serde_json::json!(0));
    serde_json::Value::Object(map).to_string()
}

/// Minimal zero-overhead `OptiScaler.ini` that runs OptiScaler purely as an ASI plugin host for
/// `MFGUnlocker.asi` while sharing the engine's `xess\libxess_fg.dll` and `xess\libxell.dll`.
/// Keeps DXGI spoofing, upscaler hijacking, ImGui overlay, and all hotkeys disabled so FSR 4.1.2,
/// native XeFG HUD-less inputs, and Backspace remain untouched.
/// Sherex: `Fsr4DoNotLoadAmdxc64`: OptiScaler never loads or hooks the AMD shader compiler (its FSR 4
/// on RDNA2 patch). With the AMD driver 32.0.21045.35002 that patch crashed the compiler in 7 of 9
/// players' runs that loaded it (shader preparation, `amdxc64.dll`); the engine's own FSR 4 is used.
fn optiscaler_ini_for_xemfg(xess_dir: &Path) -> String {
    let fg_path = xess_dir.join("libxess_fg.dll");
    let ll_path = xess_dir.join("libxell.dll");
    format!(
        "[FrameGen]\r\n\
         Enabled=false\r\n\
         FGInput=nofg\r\n\
         FGOutput=nofg\r\n\
         \r\n\
         [Inputs]\r\n\
         EnableDlssInputs=false\r\n\
         EnableXeSSInputs=false\r\n\
         EnableFsr2Inputs=false\r\n\
         EnableFsr3Inputs=false\r\n\
         EnableFfxInputs=false\r\n\
         \r\n\
         [Libraries]\r\n\
         XeFGPath={}\r\n\
         XeLLPath={}\r\n\
         \r\n\
         [Menu]\r\n\
         OverlayMenu=false\r\n\
         DisableSplash=true\r\n\
         ShowFps=false\r\n\
         ShortcutKey=-1\r\n\
         FpsShortcutKey=-1\r\n\
         FpsCycleShortcutKey=-1\r\n\
         FGShortcutKey=-1\r\n\
         \r\n\
         [Spoofing]\r\n\
         Dxgi=false\r\n\
         DxgiFactoryWrapping=false\r\n\
         StreamlineSpoofing=false\r\n\
         \r\n\
         [Plugins]\r\n\
         LoadAsiPlugins=true\r\n\
         \r\n\
         [FSR]\r\n\
         Fsr4DoNotLoadAmdxc64=true\r\n\
         \r\n\
         [fakenvapi]\r\n\
         UseFakenvapi=false\r\n\
         \r\n\
         [Log]\r\n\
         LogToFile=true\r\n\
         LogLevel=2\r\n\
         SingleFile=true\r\n",
        fg_path.display(),
        ll_path.display(),
    )
}

/// `text` (an `RTX40MFG-UI.ini`) with `[Overlay] FirstLaunchMenuShown=1`, so
/// the unlocker does not open its menu over the game on the first start, or
/// `None` when it already says so. Users still open it with its hotkey.
fn mfg_menu_marked_seen(text: &str) -> Option<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut section = String::new();
    let mut overlay_end = None;
    for (i, line) in lines.iter_mut().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            section = trimmed.to_ascii_lowercase();
            continue;
        }
        if section == "[overlay]" {
            overlay_end = Some(i + 1);
            if let Some((key, value)) = trimmed.split_once('=') {
                if key.trim().eq_ignore_ascii_case("FirstLaunchMenuShown") {
                    if value.trim() == "1" {
                        return None;
                    }
                    *line = "FirstLaunchMenuShown=1".to_owned();
                    return Some(lines.join("\r\n") + "\r\n");
                }
            }
        }
    }
    match overlay_end.or_else(|| lines.iter().position(|l| l.trim().eq_ignore_ascii_case("[overlay]")).map(|i| i + 1)) {
        Some(at) => lines.insert(at, "FirstLaunchMenuShown=1".to_owned()),
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push("[Overlay]".to_owned());
            lines.push("FirstLaunchMenuShown=1".to_owned());
        }
    }
    Some(lines.join("\r\n") + "\r\n")
}

/// Pulso (the 2.2.28 look) is the launcher's own: the game's HUD knows the five presets of the
/// engine, so it gets Paper with Pulso's black-and-white colours.
const PULSO_HUD: [(&str, &str); 14] = [
    ("bg", "#ffffff"),
    ("bg-elevated", "#ffffff"),
    ("surface", "#f1f1f1"),
    ("surface-hover", "#e5e5e5"),
    ("border", "#171717"),
    ("border-strong", "#000000"),
    ("fg", "#111111"),
    ("fg-muted", "#424242"),
    ("fg-subtle", "#626262"),
    ("accent", "#171717"),
    ("accent-fg", "#ffffff"),
    ("ok", "#222222"),
    ("warn", "#555555"),
    ("danger", "#901d28"),
];

pub(crate) fn overlay_theme_env(theme: &config::Theme) -> String {
    if theme.preset == "pulso" {
        let mut parts = vec!["paper".to_owned()];
        for (key, value) in PULSO_HUD {
            let value = theme.colors.get(key).map_or(value, String::as_str);
            parts.push(format!("{key}={value}"));
        }
        return parts.join(";");
    }
    let mut parts = Vec::with_capacity(1 + theme.colors.len());
    parts.push(theme.preset.clone());
    for (key, value) in &theme.colors {
        parts.push(format!("{key}={value}"));
    }
    parts.join(";")
}

/// Sherex AMD: what the prepared shaders depend on: this launcher, vodka.exe, the AMD replacement
/// shaders, the game's executable and the card's driver (the pipelines are the driver's). When
/// any of them changes, Play prepares the shaders again before the game starts (the translated
/// shaders still in the cache make that run short).
fn shaders_key(config: &Config, root: &Path) -> String {
    let core = core_exe(config, root);
    fn stamp(path: &Path) -> String {
        fs::metadata(path).map_or_else(
            |_| "-".to_owned(),
            |m| {
                let at = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_secs());
                format!("{} {at}", m.len())
            },
        )
    }
    let shaders = shader_dir(config, root).unwrap_or_default();
    let mut names: Vec<String> = fs::read_dir(&shaders)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| format!("{} {}", e.file_name().to_string_lossy(), stamp(&e.path())))
        .collect();
    names.sort();
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&names, &mut hash);
    format!(
        "launcher {}\nvodka {}\nshaders {} {:016x}\ngame {}\ngpu {}\n",
        crate::updater::CURRENT_VERSION,
        stamp(&core),
        names.len(),
        std::hash::Hasher::finish(&hash),
        stamp(&config.paths.game_dir.join(GAME_EXE)),
        crate::hardware::gpu_driver_identity(),
    )
}

/// Sherex AMD 1.17: the NVIDIA core, beside `vodka.exe` in the package: the Sherex engine built with
/// VODKA's own shader translator (the one made for NVIDIA cards), and VODKA's replacement shaders.
pub(crate) const NVIDIA_EXE: &str = "vodka-nvidia.exe";
pub(crate) const NVIDIA_SHADERS: &str = "shader-replace-nvidia";

/// Sherex AMD 1.17: whether this PC runs the NVIDIA core: an NVIDIA card, and the package has it.
/// Every other card (AMD) runs `vodka.exe` with the larp AMD channel's translator, as before.
fn nvidia_core(root: &Path) -> bool {
    root.join(NVIDIA_EXE).is_file()
        && crate::hardware::detect().gpu.as_deref().is_some_and(|g| g.to_ascii_lowercase().contains("nvidia"))
}

/// Sherex AMD 1.17: the engine this PC runs (see [`nvidia_core`]).
fn core_exe(config: &Config, root: &Path) -> PathBuf {
    if nvidia_core(root) { root.join(NVIDIA_EXE) } else { config.paths.larp_exe.clone() }
}

// The old launcher persisted 8 even on six-core systems. Let 0.7.6
// size the pool there unless the user selects a lower count or opts out.
fn use_native_workers(logical: usize, saved: u8, force: bool) -> bool {
    (1..=12).contains(&logical) && saved == 8 && !force
}

#[test]
fn sherex_worker_policy() {
    assert!(use_native_workers(12, 8, false));
    assert!(!use_native_workers(12, 8, true));
    assert!(!use_native_workers(12, 5, false));
    assert!(!use_native_workers(16, 8, false));
    assert!(!use_native_workers(0, 8, false));
}


/// Sherex AMD 1.17: the replacement shaders of the core this PC runs. AMD: the folder set in
/// Settings while it exists, else `shader-replace-amd-wide` beside vodka.exe (the larp AMD ones,
/// built for AMD's 2,097,152-view heap). NVIDIA: `shader-replace-nvidia` (VODKA's, built for
/// NVIDIA's heap; the AMD ones there would be the wrong heap the other way round).
fn shader_dir(config: &Config, root: &Path) -> Option<PathBuf> {
    if nvidia_core(root) {
        let dir = root.join(NVIDIA_SHADERS);
        return dir.is_dir().then_some(dir);
    }
    let current = root.join("shader-replace");
    if root.join("sherex-076.marker").is_file() { return Some(current); }
    [config.paths.shader_replace.clone(), root.join("shader-replace-amd-wide")]
        .into_iter()
        .find(|path| !path.as_os_str().is_empty() && path.is_dir())
}

/// Sherex AMD: the file that records the last finished preparation's [`shaders_key`].
fn shaders_mark(config: &Config) -> PathBuf {
    config.paths.cache_dir.join("shaders").join("sherex-prepared.txt")
}

/// Sherex AMD: whether the shaders were prepared, to the end, for this install, game and driver.
pub fn shaders_prepared(config: &Config) -> bool {
    let Ok(root) = runtime_dir(&config.paths.larp_exe) else { return false };
    if config.paths.cache_dir.as_os_str().is_empty() {
        return false;
    }
    fs::read_to_string(shaders_mark(config)).is_ok_and(|mark| mark == shaders_key(config, &root))
}

fn mark_shaders_prepared(config: &Config, root: &Path) {
    let mark = shaders_mark(config);
    if let Some(dir) = mark.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(mark, shaders_key(config, root));
}

/// The `LARP_*` variables `prepare_command` sets (or leaves unset on purpose) from the
/// launcher's settings. The settings page's own launch keys (`SETTINGS` entries with an `env`,
/// such as `LARP_RESOLUTION`) are managed too, through [`is_managed_larp_env`].
const MANAGED_LARP_ENV_KEYS: &[&str] = &[
    // Sherex AMD 2.5.28: "Luzes Sherex" (the own lighting).
    "LARP_LIGHTING",
    "LARP_AMBIENT",
    "LARP_AMBIENT_LEVEL",
    "LARP_LOG",
    "LARP_GAME_DIR",
    "LARP_CACHE_DIR",
    "LARP_SHADER_REPLACE",
    "LARP_DATA_DIR",
    "LARP_DLSS_PATH",
    "LARP_FSR_PATH",
    "LARP_XESS_PATH",
    "LARP_STREAMLINE_DIR",
    "LARP_MNK_BINDINGS",
    "LARP_OVERLAY_THEME",
    "LARP_XESS_FG",
    "LARP_OPTISCALER",
    "LARP_MFG_UNLOCKER",
    "LARP_DLSS_PRESET",
    "LARP_DLSS_INT8",
    "LARP_DLSS_INT8_DIR",
    "LARP_OWNED",
    "LARP_RT",
    "LARP_SUBRENDER_WORKERS",
    "LARP_LAZY_PIPELINES",
    "LARP_LAZY_DRAWN_REPLAY",
    "LARP_PERF_OVERLAY",
    "LARP_ULTRAWIDE",
    "LARP_NO_TEARING",
    "LARP_VSYNC",
    "LARP_WEATHER_FIX",
    "LARP_DS_TRIGGERS",
    "LARP_DUALSENSE",
    "LARP_POOL_LIMIT",
    "LARP_POOL_LIMIT_MB",
    "LARP_DETAIL_GOVERNOR",
    "LARP_PIPELINE_SEED",
    "LARP_DS_HAPTICS",
    "LARP_DS_TRIGGER_STRENGTH",
    "LARP_DS_LIGHTBAR",
    "LARP_MIP_BIAS",
    "LARP_DSTORAGE_CACHE_GB",
    "LARP_MENU_LANG",
    "LARP_PROMPTS",
];

/// Sherex AMD: the `LARP_*` variables `sherex_amd_env` sets on every launch (the configuration
/// tested on AMD). They are the launcher's: an older value in its own environment never reaches
/// a launch.
const SHEREX_LARP_ENV_KEYS: &[&str] = &[
    "LARP_FSR_VERSION",
    "LARP_NO_MODS",
    "LARP_KEPT_MIPS_MB",
    "LARP_MEM_LOG",
    "LARP_SEND_AS_PREPARED",
    "LARP_SUN_TILE_PACK",
    "LARP_RT_FAST_TRACE",
    "LARP_ALIAS_DIRECT",
    "LARP_PLACE_MOVE",
    "LARP_ASYNC_COMPUTE",
    "LARP_DEFER_LISTS",
    "LARP_MNK",
    "LARP_ANTILAG",
    "LARP_RT_HOLD_FRAMES",
    "LARP_SEND_AS_PREPARED_MIN_WEIGHT",
    "LARP_ALIAS_OVERLAP_LIMIT",
    "LARP_RESIDENCY_ALIAS_POOL",
    "LARP_BORDERLESS_STRETCH",
    "LARP_BORDERLESS_CROP",
    "LARP_DSTORAGE_WORKERS",
    "LARP_DSTORAGE_RAM_MB",
    "LARP_VRAM_RESERVE_PCT",
    "LARP_AUTO_TEXTURES",
    "LARP_MOUSE_RAW_THREAD",
];

/// A `LARP_*` variable (its name in upper case) the launcher owns: cleared before each launch
/// so a value from an earlier run or the launcher's own environment cannot leak into this one.
/// Any other `LARP_*` variable is a user's diagnostic or tuning override and passes through.
fn is_managed_larp_env(upper_name: &str) -> bool {
    MANAGED_LARP_ENV_KEYS.contains(&upper_name)
        || SHEREX_LARP_ENV_KEYS.contains(&upper_name)
        || SETTINGS
            .iter()
            .filter_map(|def| def.env)
            .any(|key| key.eq_ignore_ascii_case(upper_name))
}

/// Sherex AMD: the language the launcher shows (`pt` or `en`), as the settings menu over the
/// game takes it (`LARP_MENU_LANG`).
fn menu_lang(lang: &str) -> Option<&'static str> {
    let lang = lang.trim().to_ascii_lowercase();
    if lang.starts_with("pt") {
        Some("pt")
    } else if lang.starts_with("en") {
        Some("en")
    } else {
        None
    }
}

// Keep the shader choice identical in offline preparation and play.
fn stable_light(child: &mut Command, vram: usize, draw: Option<&str>, _custom: bool) {
    // Sherex: o envio enquanto prepara fica com o motor (ligado, como na Reclaim3). Desligado, a espera pela placa
    // com RT foi de 8-10 para 26-31 ms por quadro numa RX 6600 8 GB (12,5 fps contra 17-21).
    child.env("LARP_SUN_TILE_PACK", "0");
    if (4 << 30..9 << 30).contains(&vram) {
        let pct = draw.and_then(|s| s.strip_suffix('%')).and_then(|s| s.parse::<u32>().ok());
        // Sherex: só quando o jogador não escolheu a distância (sem valor ou os 50% do padrão de antes). A variável vale mais
        // que o F10 e passava por cima da escolha dele (os 80% do perfil Cidade, um 60% posto à mão).
        if pct.is_none() || pct == Some(50) {
            child.env("LARP_DRAW_SCALE", "40%");
        }
    }
}

#[test]
fn light4_uses_one_submission_and_respects_lower_draw_distance() {
    for (gb, draw, expected) in
        [(8, "50%", Some("40%")), (8, "30%", None), (12, "50%", None), (8, "80%", None), (8, "default", Some("40%"))]
    {
        let mut c = Command::new("vodka.exe");
        stable_light(&mut c, gb << 30, Some(draw), false);
        let val = |key: &str| c.get_envs().find(|(k,_)| *k == key).and_then(|(_,v)| v?.to_str());
        assert_eq!(val("LARP_SUN_TILE_PACK"), Some("0"));
        assert_eq!(val("LARP_SEND_AS_PREPARED"), None);
        assert_eq!(val("LARP_DRAW_SCALE"), expected);
    }
}

/// SHEREXXX 3.0.28: the engine keys the tests of 19 to 22/12 settled on an RX 6600 8 GB with 16 GB of RAM (until now
/// only the test shortcuts set them). On any Radeon, the two that keep the card from hanging: the drawing of the
/// power lines in order (`38ad582f523fd7cf`, in the work the card stopped in) and the check of what an indirect mesh
/// draw reads. On 8 GB, what keeps the textures loading: what sits unused leaves the card first, less memory held
/// back outside cutscenes and for the XeSS frames, fewer kept copies.
const RADEON: [(&str, &str); 2] = [("LARP_MESH_DRAIN", "38ad582f523fd7cf:1"), ("LARP_GUARD_MESH_INDIRECT", "1")];
const RADEON_8GB: [(&str, &str); 11] = [
    ("LARP_RESIDENCY_IDLE_LOW", "1"),
    ("SHEREX_XEFG_ROOM_MB", "224,288"),
    ("SHEREX_CARD_HEADROOM_CALM_MB", "352"),
    ("SHEREX_TEXTURE_AF", "title"),
    ("LARP_SECONDARY_MIP_BIAS", "1"),
    ("LARP_COMPACT_KEEP_KEPT", "0"),
    ("LARP_SMART_TRIM", "0"),
    ("LARP_STREAM_FULL_POOL_CALM", "0"),
    ("LARP_DSTORAGE_BURST_NORMAL", "0"),
    ("LARP_PAGING_SHED", "0"),
    ("LARP_HEAP_PASS_HELPERS", "0"),
];

/// Sets them where `own` (the player's own environment) says nothing about the key.
fn settled_keys(child: &mut Command, maker: &str, vram: usize, own: impl Fn(&str) -> bool) {
    if maker != "amd" {
        return;
    }
    let small: &[(&str, &str)] = if (7 << 30..9 << 30).contains(&vram) { &RADEON_8GB } else { &[] };
    for (key, value) in RADEON.iter().chain(small) {
        if !own(key) {
            child.env(key, value);
        }
    }
}

#[test]
fn a_radeon_gets_the_settled_keys_and_the_players_own_win() {
    let keys = |maker: &str, gb: usize, own: &str| {
        let mut c = Command::new("vodka.exe");
        settled_keys(&mut c, maker, gb << 30, |key| key == own);
        c.get_envs().map(|(k, _)| k.to_string_lossy().into_owned()).collect::<Vec<_>>()
    };
    assert_eq!(keys("amd", 8, "").len(), RADEON.len() + RADEON_8GB.len());
    assert_eq!(keys("amd", 16, "").len(), RADEON.len());
    assert!(keys("nvidia", 8, "").is_empty());
    assert!(!keys("amd", 8, "LARP_MESH_DRAIN").contains(&"LARP_MESH_DRAIN".to_owned()));
}

fn effective_profile(config: &Config) -> Config {
    let mut result = config.clone();
    let launch = &mut result.launch;
    if !launch.sherex_custom {
        launch.resolution = "1920x1080".into();
        // `rt_off` is "Luzes Sherex" now: the player's choice in either profile, not a profile setting.
        launch.ultrawide = false;
        launch.use_mfg_unlocker = false;
        launch.xemfg_nvidia = false;
    }
    result
}

#[test]
fn sherex_profile_defaults_and_round_trip() {
    let mut old: Config = serde_json::from_str(r#"{"launch":{"resolution":"3840x2160","rtOff":true,"useMfgUnlocker":true}}"#).unwrap();
    assert!(!Config::default().launch.sherex_custom);
    let standard = effective_profile(&old);
    assert_eq!(standard.launch.resolution, "1920x1080");
    // "Luzes Sherex" (rt_off) stays the player's choice in the standard profile; the MFG unlocker does not.
    assert!(standard.launch.rt_off && !standard.launch.use_mfg_unlocker);
    old.launch.sherex_custom = true;
    let restored: Config = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
    assert_eq!(effective_profile(&restored), old);
    assert_eq!(old.launch.resolution, "3840x2160");
}

fn prepare_command(config: &Config, root: &Path, kind: Kind) -> Result<Command> {
    let effective = effective_profile(config);
    let config = &effective;
    let paths = &config.paths;
    ensure!(
        !config::is_launcher_exe(&paths.larp_exe),
        "The Sherex engine is set to the launcher itself. Select vodka.exe in Settings -> Game."
    );
    let mut child = command(core_exe(config, root));
    child.current_dir(root);
    child
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    // Clear only the launcher's own `LARP_*` keys: user overrides such as
    // `LARP_PIPELINE_WORKERS` or `LARP_RT_FAST_TRACE` reach the game (#57, #66).
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy().to_ascii_uppercase();
        if is_managed_larp_env(&name) {
            child.env_remove(key);
        }
    }
    child.env("LARP_LOG", "info").env("NO_COLOR", "1");
    if kind == Kind::Profile {
        return Ok(child);
    }
    // Sherex AMD: the preparation runs at normal priority, as fast as the PC goes; the room
    // left to use the PC meanwhile is in its thread count (`translate::worker_threads`: one
    // logical processor always free, and the driver's compiles capped).
    #[cfg(windows)]
    if kind == Kind::Shaders {
        use std::os::windows::process::CommandExt;
        child.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    config::validate_path("gameDir", &paths.game_dir)?;
    config::validate_path("cacheDir", &paths.cache_dir)?;
    config::validate_path("shaderReplace", &paths.shader_replace)?;

    fs::create_dir_all(&paths.cache_dir).context("Creating the shader cache directory")?;
    child
        .env("LARP_GAME_DIR", &paths.game_dir)
        .env("LARP_CACHE_DIR", &paths.cache_dir);
    // Sherex AMD: only the larp AMD replacement shaders built for AMD's 2,097,152-view heap (the
    // fix for the hang on entering the world). The folder set in Settings wins while it exists;
    // otherwise the one beside vodka.exe, so the install can be moved. VODKA's own (NVIDIA)
    // replacements and the source tree are never used: on AMD they hung the card.
    let Some(dir) = shader_dir(config, root) else {
        let wanted = if nvidia_core(root) { NVIDIA_SHADERS } else { "shader-replace-amd-wide" };
        anyhow::bail!(
            "Falta a pasta '{wanted}' ao lado do vodka.exe ({}). Extraia o pacote do Sherex inteiro numa pasta.",
            root.join(wanted).display()
        );
    };
    child.env("LARP_SHADER_REPLACE", dir);
    // Sherex AMD: the preparation gets every variable the game gets (below), so the warm pipeline
    // manifest it writes has the game's identity: the game then passes over what the preparation
    // made instead of describing ~100,000 pipelines again in the menu (and the next preparation
    // passes over what the game made).

    config::validate_path("bindings", &paths.bindings)?;
    let data = config::data_dir(&paths.data_dir)?;
    // SHEREXXX 3.0.28: "Padrão Sherex" is the engine's fixed profile only on the cards it was made on; on a weaker one or
    // another maker's it is the card's own preset, written like the player's own.
    let card = crate::hardware::detect();
    let fixed = !config.launch.sherex_custom && crate::presets::standard_fits(card.vram(), card.gpu.as_deref().unwrap_or(""));
    child.env("SHEREX_PROFILE", if fixed { "standard" } else { "custom" });
    if kind == Kind::Play {
        apply_sherex_settings(&data, &config.launch);
    }
    child.env("LARP_DATA_DIR", data);
    let dlss_dir = resolve_runtime_dir(root, &paths.game_dir, "dlss", "nvngx_dlss.dll")
        .unwrap_or_else(|| root.join("dlss"));
    let fsr_dir = resolve_runtime_dir(
        root,
        &paths.game_dir,
        "fsr",
        "amd_fidelityfx_loader_dx12.dll",
    )
    .unwrap_or_else(|| root.join("fsr"));
    let xess_dir = resolve_runtime_dir(root, &paths.game_dir, "xess", "libxess.dll")
        .or_else(|| resolve_runtime_dir(root, &paths.game_dir, "xess", "libxess_fg.dll"))
        .unwrap_or_else(|| root.join("xess"));
    let streamline_dir =
        resolve_runtime_dir(root, &paths.game_dir, "streamline", "sl.interposer.dll");
    child
        .env("LARP_DLSS_PATH", dlss_dir)
        .env("LARP_FSR_PATH", fsr_dir)
        .env("LARP_XESS_PATH", &xess_dir);
    if let Some(ref dir) = streamline_dir {
        child.env("LARP_STREAMLINE_DIR", dir);
    }
    let bindings_file = if !paths.bindings.as_os_str().is_empty() {
        Some(paths.bindings.clone())
    } else {
        let candidate = paths.game_dir.join("bindings.ini");
        if candidate.is_file() {
            Some(candidate)
        } else if crate::bindings::save(&candidate, crate::bindings::Bindings::default()).is_ok() {
            Some(candidate)
        } else {
            let fallback = paths.data_dir.join("bindings.ini");
            if fallback.is_file()
                || crate::bindings::save(&fallback, crate::bindings::Bindings::default()).is_ok()
            {
                Some(fallback)
            } else {
                None
            }
        }
    };
    if let Some(bindings) = bindings_file {
        child.env("LARP_MNK_BINDINGS", bindings);
    }
    child.env("LARP_OVERLAY_THEME", crate::f9look::for_the_game(config));

    let launch = &config.launch;
    let mut saved_settings = crate::settings::load(&paths.data_dir).unwrap_or_default();
    if fixed {
        saved_settings.insert("upscaler".into(), "fsr".into());
        saved_settings.insert("upscaler_mode".into(), "quality".into());
        saved_settings.insert("frame_generator".into(), "xess".into());
        saved_settings.insert("frame_generation".into(), "2x".into());
    }
    // Sherex AMD 2.0.29: Series S has no Native (DLAA) upscaler mode: the title stops at its start
    // (0x80000003 at +0x2219650; 10 games in the players' logs of 13-14/12, the same player again and
    // again). The F10 setting goes to Quality before the game reads it, instead of the crash.
    let saved_settings = if launch.console == "series-s"
        && saved_settings.get("upscaler_mode").is_some_and(|m| m == "native")
    {
        let change = crate::settings::Values::from([("upscaler_mode".to_owned(), "quality".to_owned())]);
        crate::settings::save(&paths.data_dir, &change).unwrap_or(saved_settings)
    } else {
        saved_settings
    };
    let xess_fg_mult = if saved_settings
        .get("frame_generator")
        .map(String::as_str)
        == Some("xess")
    {
        match saved_settings.get("frame_generation").map(String::as_str) {
            Some("2x") => Some("2"),
            Some("3x") => Some("3"),
            Some("4x") => Some("4"),
            _ => None,
        }
    } else {
        None
    };
    // Sherex AMD: past 2x, Intel's libxess_fg.dll is unlocked up to 6x by OptiScaler v10's plugin host
    // (`optiscaler\OptiScaler.asi` loading `OptiScaler\plugins\MFGUnlocker.asi`), while vodka.exe's own
    // XeFG drives the swap chain with exact HUD-less color, depth, motion vectors, and camera. Set from the
    // launcher with no in-game menu and `ToggleKey=252` (`VK_NONAME`) so Backspace stays free.
    // DLSS frame generation is left out (no Streamline), so two generators never take the swap chain at once.
    let maker = crate::compat::card_maker();
    let unlocked = if kind == Kind::Play { xess_unlocked_frames(maker, launch, &saved_settings) } else { None };
    let xemfg = unlocked.is_some();
    let frames = unlocked.unwrap_or(2);
    let mfg_dll = root.join("mfg").join("MFGUnlocker.dll");
    let optiscaler_dir = root.join("optiscaler");
    let optiscaler_asi = optiscaler_dir.join("OptiScaler.asi");
    if xemfg && optiscaler_asi.is_file() && mfg_dll.is_file() {
        let plugins_dir = optiscaler_dir.join("OptiScaler").join("plugins");
        if fs::create_dir_all(&plugins_dir).is_ok() {
            let plugin_dst = plugins_dir.join("MFGUnlocker.asi");
            if fs::metadata(&plugin_dst).map(|m| m.len()).ok() != fs::metadata(&mfg_dll).map(|m| m.len()).ok() {
                if let Err(error) = fs::copy(&mfg_dll, &plugin_dst) {
                    eprintln!("XeMFG: MFGUnlocker.asi not copied to {}: {error}", plugins_dir.display());
                }
            }
        }
        let opti_ini = optiscaler_dir.join("OptiScaler.ini");
        if let Err(error) = fs::write(&opti_ini, optiscaler_ini_for_xemfg(&xess_dir)) {
            eprintln!("XeMFG: could not write {}: {error}", opti_ini.display());
        }
        let cfg_path = root.join(MFG_CONFIG_JSON);
        let existing_cfg = fs::read_to_string(&cfg_path).unwrap_or_default();
        let next_cfg = mfg_universal_json_for_xemfg(&existing_cfg, frames, false);
        if let Err(error) = fs::write(&cfg_path, next_cfg) {
            eprintln!("XeMFG: could not write {}: {error}", cfg_path.display());
        }
        let ini_path = root.join(MFG_UI_INI);
        let existing_ini = fs::read_to_string(&ini_path).unwrap_or_default();
        let next_ini = mfg_ui_ini_for_xemfg(&existing_ini);
        if let Err(error) = fs::write(&ini_path, next_ini) {
            eprintln!("XeMFG: could not write {}: {error}", ini_path.display());
        }
        child.env("LARP_OPTISCALER", &optiscaler_asi);
        child.env("LARP_XESS_FG", frames.to_string());
        child.env_remove("LARP_STREAMLINE_DIR");
    } else if xemfg && mfg_dll.is_file() {
        child.env("LARP_FRAME_GENERATION", "off");
        child.env("LARP_MFG_UNLOCKER", &mfg_dll);
        for dir in [root.join("mfg").join("RTXMFG-XeSS"), root.join("RTXMFG-XeSS")] {
            if fs::create_dir_all(&dir).is_ok() {
                for name in ["libxess_fg.dll", "libxell.dll"] {
                    let (from, to) = (xess_dir.join(name), dir.join(name));
                    if from.is_file() && fs::metadata(&to).map(|m| m.len()).ok() != fs::metadata(&from).map(|m| m.len()).ok() {
                        if let Err(error) = fs::copy(&from, &to) {
                            eprintln!("XeMFG: {} not copied to {}: {error}", name, dir.display());
                        }
                    }
                }
            }
        }
        let cfg_path = root.join(MFG_CONFIG_JSON);
        let existing_cfg = fs::read_to_string(&cfg_path).unwrap_or_default();
        let next_cfg = mfg_universal_json_for_xemfg(&existing_cfg, frames, true);
        if let Err(error) = fs::write(&cfg_path, next_cfg) {
            eprintln!("XeMFG: could not write {}: {error}", cfg_path.display());
        }
        let ini_path = root.join(MFG_UI_INI);
        let existing_ini = fs::read_to_string(&ini_path).unwrap_or_default();
        let next_ini = mfg_ui_ini_for_xemfg(&existing_ini);
        if let Err(error) = fs::write(&ini_path, next_ini) {
            eprintln!("XeMFG: could not write {}: {error}", ini_path.display());
        }
    } else if kind == Kind::Play && let Some(mult) = xess_fg_mult {
        child.env("LARP_XESS_FG", mult);
    } else if kind == Kind::Play
        && let Some(mfg) = resolve_mfg_unlocker(root, &paths.game_dir, launch, maker == "nvidia" && streamline_dir.is_some())?
    {
        child.env("LARP_MFG_UNLOCKER", mfg);
        // VODKA already configures the unlocker: keep its first-launch menu closed.
        let ini = root.join(MFG_UI_INI);
        let text = fs::read_to_string(&ini).unwrap_or_default();
        if let Some(seen) = mfg_menu_marked_seen(&text) {
            if let Err(error) = fs::write(&ini, seen) {
                eprintln!("could not write {}: {error}", ini.display());
            }
        }
    }
    if launch.resolution != DEFAULT {
        let resolution = SETTINGS.iter().find(|def| def.key == "resolution").unwrap();
        child.env(resolution.env.unwrap(), &launch.resolution);
    }
    if launch.dlss_preset != DEFAULT {
        child.env("LARP_DLSS_PRESET", &launch.dlss_preset);
    }
    if launch.dlss_int8 != "off" {
        let dir = resolve_runtime_dir(root, &paths.game_dir, "dlss-int8", "dlssg_sm86.dll")
            .unwrap_or_else(|| root.join("dlss-int8"));
        child
            .env("LARP_DLSS_INT8", &launch.dlss_int8)
            .env("LARP_DLSS_INT8_DIR", dir);
    }
    let owned = [
        (launch.ultimate_edition, "9PN4LLBR8RCH"),
        (launch.vice_city_pack, "9PLVSSH8849X"),
    ]
    .into_iter()
    .filter_map(|(owned, id)| owned.then_some(id))
    .collect::<Vec<_>>();
    if !owned.is_empty() {
        child.env("LARP_OWNED", owned.join(","));
    }

    // Sherex AMD 2.5.28: "Luzes Sherex" / "Sherex Light" (the old "Desativar ray tracing") turns on the own
    // lighting in place of ray tracing: no BVH builds (the far-triangle stand-in), the own-lighting shaders
    // beside the executable (`shader-replace-own-lighting`) and the engine's light passes (`crate::ambient`:
    // the indirect light traced on the screen), at the interior level the owner set (2.0).
    if launch.rt_off {
        child.env("LARP_LIGHTING", "own").env("LARP_AMBIENT", "1").env("LARP_AMBIENT_LEVEL", "2.0");
    }
    child
        // Sherex AMD: with "Luzes Sherex" rays trace against the far-triangle structure (no BVH builds, no
        // structure memory on the card: 600-960 MB on 8 GB).
        .env("LARP_RT", if launch.rt_off { "off" } else { "hardware" })
        .env(
            "LARP_SUBRENDER_WORKERS",
            launch.subrender_workers.to_string(),
        )
        .env(
            "LARP_LAZY_PIPELINES",
            if launch.lazy_pipelines { "1" } else { "0" },
        )
        .env(
            "LARP_PERF_OVERLAY",
            if launch.perf_overlay { "1" } else { "0" },
        )
        .env("LARP_ULTRAWIDE", if launch.ultrawide { "1" } else { "0" });
    if !launch.allow_tearing {
        child.env("LARP_NO_TEARING", "1");
    }
    if launch.vsync {
        child.env("LARP_VSYNC", "1");
    }
    if launch.weather_fix {
        child.env("LARP_WEATHER_FIX", "1");
    }
    // DualSense: left unset when on, so they turn on only while a PlayStation
    // pad is connected (`1` would force the PS5 rumble curve on Xbox pads too).
    if !launch.ds_triggers {
        child.env("LARP_DS_TRIGGERS", "0");
    }
    if !launch.ds_haptics {
        child.env("LARP_DS_HAPTICS", "0");
    }
    if matches!(launch.ds_trigger_strength.as_str(), "strong" | "medium" | "weak" | "off") {
        child.env("LARP_DS_TRIGGER_STRENGTH", &launch.ds_trigger_strength);
    }
    if launch.ds_lightbar != "dynamic" && !launch.ds_lightbar.is_empty() {
        child.env("LARP_DS_LIGHTBAR", &launch.ds_lightbar);
    }
    if let Some(bias) = launch.mip_bias {
        child.env("LARP_MIP_BIAS", bias.to_string());
    }
    if let Some(cap) = launch.dstorage_cache_gb {
        child.env("LARP_DSTORAGE_CACHE_GB", cap.to_string());
    }
    // Sherex AMD 1.16.28: the button prompts ("auto" leaves the engine's own choice).
    if let Some(style) = prompts_style(&launch.prompts) {
        child.env("LARP_PROMPTS", style);
    }
    // Sherex AMD 1.17: how a PlayStation pad comes in ("auto" leaves the engine's own choice).
    if let Some(mode) = ps_pad_mode(&launch.ps_pad) {
        child.env("LARP_DUALSENSE", mode);
    }
    // Sherex AMD 2.0: the detail governor ("auto": on for a card of 8 GB or less).
    if governor_on(&launch.detail_governor, crate::hardware::detect().vram()) {
        child.env("LARP_DETAIL_GOVERNOR", "1");
    }
    // Sherex AMD 1.17: "Segurar a VRAM": the streamed pool's limiter.
    if let Some(mode) = vram_hold_mode(&launch.vram_hold, crate::hardware::detect().vram()) {
        child.env("LARP_POOL_LIMIT", mode);
        if let Some(mb) = launch.vram_hold_mb.filter(|mb| *mb >= 1024) {
            child.env("LARP_POOL_LIMIT_MB", mb.to_string());
        }
    }
    sherex_amd_env(&mut child, launch, nvidia_core(root));
    coop_env(&mut child, root, launch.coop && kind == Kind::Play);
    // Sherex AMD 3.0.28: with Kerosene off the loader still starts a store mod that lives in `mods\`.
    if kind == Kind::Play && !launch.kerosene && crate::mods::wants_loader(root) {
        child.env("LARP_NO_MODS", "0");
    }
    if !nvidia_core(root) && root.join("sherex-076.marker").is_file() {
        let force = std::env::var("SHEREX_KEEP_WORKERS").as_deref() == Ok("1");
        if use_native_workers(crate::hardware::detect().logical_cores(), launch.subrender_workers, force) {
            child.env_remove("LARP_SUBRENDER_WORKERS");
        }
        // Replay the full known pipeline list at startup, even for old lazy profiles.
        child.env("LARP_LAZY_PIPELINES", "0");
        // Let the new engine size its queues and select FSR by adapter.
        for key in ["LARP_DSTORAGE_WORKERS", "LARP_SEND_AS_PREPARED_MIN_WEIGHT",
                    "LARP_SEND_AS_PREPARED", "LARP_FSR_VERSION", "LARP_RT_FAST_TRACE"] {
            child.env_remove(key);
        }
    }
    // Sherex AMD 2.7.28 (teste 138): "Economia de VRAM (pipelines)": only the pipelines drawn before (and compute) at the
    // menu, the rest from the driver's cache when first drawn. After the new engine's forced full replay, so it wins.
    // 3.0.28: only once there is a game to know them by (a new PC makes them all, at the menu and not in the street),
    // and not on the NVIDIA core, which knows no such list and would make none at the menu.
    if launch.pipelines_drawn_only && !nvidia_core(root) && drawn_before(&paths.cache_dir) {
        child.env("LARP_LAZY_PIPELINES", "1").env("LARP_LAZY_DRAWN_REPLAY", "1");
    }
    if !nvidia_core(root) && root.join("sherex-076.marker").is_file() {
        stable_light(&mut child, crate::hardware::detect().vram(),
            saved_settings.get("draw_scale").map(String::as_str), launch.sherex_custom);
        settled_keys(&mut child, maker, crate::hardware::detect().vram(), |key| std::env::var_os(key).is_some());
    }
    if kind == Kind::Shaders {
        return Ok(child);
    }

    child
        .arg("run")
        .arg(paths.game_dir.join(GAME_EXE))
        .arg("--execute")
        .args(["--console", &launch.console]);
    for (flag, value) in [
        ("--stream-budget", stream_budget(launch.stream_budget, card.vram(), maker == "amd")),
        ("--card-budget", card_budget(launch.card_budget, card.vram(), maker == "amd")),
    ] {
        if let Some(value) = value {
            child.arg(flag).arg(value.to_string());
        }
    }
    child.arg("--");
    if launch.skip_intro {
        child.arg("-skipToIIS");
    }
    Ok(child)
}

/// Sherex AMD: a card with less than 10 GB of its own memory (unknown: taken for one).
fn small_card(vram: usize) -> bool {
    vram == 0 || vram < 10 << 30
}

/// 3.0.28: whether an earlier game left enough of its list of drawn pipelines (33 bytes a line; an hour's play
/// leaves about 6,000).
fn drawn_before(cache_dir: &Path) -> bool {
    fs::metadata(cache_dir.join("pipelines").join("drawn-pipelines.txt")).is_ok_and(|m| m.len() >= 2000 * 33)
}

/// Sherex AMD: the stream budget: the one chosen, else on a card under 10 GB 2800 MB (the
/// engine's automatic one filled an 8 GB card to 8.1-8.8 GB on a 6.9 GB budget; 1.16.28: 2500 left
/// the title thinning its own textures, 3200 overflowed in Vice City; 2800 measured best on an
/// RX 6600, 12/12 tests 23-30), and 3200 on a Radeon since 3.0.28 (the driver's own memory no longer
/// leaves the card: 57 minutes at the hospital without a stall, tests 141-146), else automatic.
fn stream_budget(chosen: Option<u64>, vram: usize, radeon: bool) -> Option<u64> {
    const GIB: usize = 1 << 30;
    // Sherex AMD 1.17: a 4 GB card (RX 6500 XT, x4 PCIe link) had the 8 GB card's 2800: what
    // spills from such a card crosses a narrow link and stalls everything; 6 GB cards in between.
    chosen.or_else(|| match vram {
        v if v != 0 && v < 5 * GIB => Some(1200),
        v if v != 0 && v < 7 * GIB => Some(2000),
        v if small_card(v) => Some(if radeon { 3200 } else { 2800 }),
        _ => None,
    })
}

/// Sherex AMD 1.17: whether a card is a 4-6 GB one (RX 6500 XT, RX 5500 XT 4 GB, GTX 1650...),
/// where the lightest paths win over the picture.
fn tiny_card(vram: usize) -> bool {
    vram != 0 && vram < 6 << 30
}

/// Sherex AMD 1.17: the FSR the AMD core asks for: 4.1.2, but 3.1 on a 4-6 GB card, where FSR 4's
/// network costs a weak card milliseconds and memory it has not got.
/// 3.0.28: 3.1 too on a slow or old card of any size (RX 6500 XT 8 GB, RX 5700 XT), and on a processor's graphics.
fn fsr_version(vram: usize, weak: bool) -> &'static str {
    if tiny_card(vram) || weak { "3" } else { "4" }
}

/// Sherex teste 115: the player's "Versão do FSR": "4" (FSR 4.1.2), "3" (FSR 3.1.6), or anything
/// else, as [`fsr_version`] picks by the card.
fn fsr_version_for(choice: &str, vram: usize, weak: bool) -> &'static str {
    match choice.trim() {
        "4" => "4",
        "3" => "3",
        _ => fsr_version(vram, weak),
    }
}

/// Sherex AMD 1.16.28: the card budget: the one chosen, else 6500 MB on an 8 GB card (DXGI gives
/// 7-9 GiB; the system's own budget there is ~6.9-7.0 GB, so the layer keeps a margin for OBS, the
/// desktop and the driver; RX 6600, 12/12 tests 16-30), and 7000 on a Radeon since 3.0.28 (as
/// [`stream_budget`]: tests 141-146), else the system's.
fn card_budget(chosen: Option<u64>, vram: usize, radeon: bool) -> Option<u64> {
    const GIB: usize = 1 << 30;
    chosen.or_else(|| (7 * GIB..9 * GIB).contains(&vram).then_some(if radeon { 7000 } else { 6500 }))
}

/// 3.0.28: the frames without ray tracing on entering the world: the player's own number, else 60 on the RX 6600
/// family (played since 19/12) and 300 on any other card, where nobody measured less.
fn rt_hold_frames(chosen: Option<u64>, gpu: &str) -> u64 {
    let gpu = gpu.to_ascii_lowercase();
    chosen.unwrap_or(if gpu.contains("rx 6600") || gpu.contains("rx 6650") { 60 } else { 300 })
}

/// Sherex AMD 1.16.28: `LARP_PROMPTS` for the launcher's choice, `None` for the engine's own.
fn prompts_style(choice: &str) -> Option<&'static str> {
    match choice.trim().to_ascii_lowercase().as_str() {
        "playstation" | "ps" => Some("playstation"),
        "xbox" => Some("xbox"),
        "keys" | "keyboard" => Some("keys"),
        _ => None,
    }
}

/// Sherex AMD 1.17: `LARP_DUALSENSE` for the launcher's PlayStation pad choice (the engine's
/// `playstation::parse_dualsense_mode`: "native" reads Sony pads only straight, "0" not at all),
/// `None` for the engine's own (auto).
fn ps_pad_mode(choice: &str) -> Option<&'static str> {
    match choice.trim().to_ascii_lowercase().as_str() {
        "direct" | "native" => Some("native"),
        "remapper" | "steam" | "ds4windows" | "off" => Some("0"),
        _ => None,
    }
}

/// Sherex AMD 1.17: the package's list of the game's pipelines (records of runs of ours: the title's
/// descriptions and its shaders' hashes, no shader), beside vodka.exe.
pub(crate) const PIPELINE_SEED: &str = "pipeline-list/created-pipelines.bin";

/// Sherex AMD 1.17: `LARP_POOL_LIMIT` for the launcher's "Segurar a VRAM" (the engine's
/// `pager::parse_pool_limit`): "auto" makes room in the cutscenes on a card of 8 GB or less (an
/// 8 GB card reports 7.8-8 GiB; a 10 GB one 9.98, so the line is at 9) and on an unknown one,
/// never holding (test 41, 13/12: a hold in the cutscenes had the title cut them short); `None`
/// for off.
fn vram_hold_mode(choice: &str, vram: usize) -> Option<&'static str> {
    match choice.trim().to_ascii_lowercase().as_str() {
        "off" => None,
        "scenes" => Some("cenas"),
        "game" => Some("1"),
        "total" => Some("total"),
        // Sherex AMD 2.0: "auto" holds in the game too on a card of 8 GB or less (the hospital
        // tests 47-55, 13/12: held 384 MB under the budget, scenes with a bounded allowance).
        _ => (vram == 0 || vram < 9 << 30).then_some("1"),
    }
}

/// Sherex AMD 2.0: whether the detail governor runs: "on", "off", or "auto" (on for a card of
/// 8 GB or less: an 8 GB card reports 7.8-8 GiB, a 10 GB one 9.98; and on an unknown one).
fn governor_on(choice: &str, vram: usize) -> bool {
    match choice.trim().to_ascii_lowercase().as_str() {
        "on" => true,
        "off" => false,
        _ => vram == 0 || vram < 9 << 30,
    }
}

/// Sherex AMD 1.16.28: the disk readers the engine uses (`LARP_DSTORAGE_WORKERS`): half the
/// logical processors, 2 to 8. VODKA 0.6.2 left 2 on a 6-core/12-thread CPU, which could not
/// keep up driving fast (blurry textures, the game holding the player until the area loaded);
/// 6 there measured best on a Ryzen 5 5600G (12/12 tests 25-31: 4 and 6 better than 2, the CPU
/// then at 80-96%).
fn dstorage_workers(logical: usize) -> usize {
    (logical / 2).clamp(2, 8)
}

/// Sherex AMD: the ray-traced options at their lowest, with "Desativar ray tracing".
const RT_OFF_SETTINGS: &[(&str, &str)] = &[
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("bvh_quality", "low"),
];

/// The player's ray-tracing values while "Desativar ray tracing" is on (in the data folder).
pub(crate) const RT_BACKUP: &str = "sherex-rt-backup.json";
/// Marker written in `data_dir` once the initial recommended preset has been seeded into
/// `settings.ini`, so subsequent launches never overwrite options the player later cleared
/// to `default` or disabled in F10 / the launcher.
pub(crate) const PRESET_APPLIED_MARK: &str = "sherex-preset-applied.txt";

/// What a ray-tracing key the player never set goes back to when ray tracing is turned on again.
fn rt_back_value(key: &str) -> &'static str {
    match key {
        "rt_lod_light_shadows" | "rt_dynamic_shadows" => "on",
        _ => "medium",
    }
}

/// Sherex AMD: seeds the recommended preset (`crate::presets`) into `settings.ini` ONCE on a
/// fresh profile (tracked by [`PRESET_APPLIED_MARK`], never overwriting keys the player already
/// set, and never re-applying on later launches so F10/launcher edits — including resetting an
/// option to `default` — always persist), plus [`RT_OFF_SETTINGS`] backup/restore when `rt_off`
/// is explicitly toggled.
fn apply_sherex_settings(data_dir: &Path, launch: &config::LaunchOptions) {
    let saved = crate::settings::load(data_dir).unwrap_or_default();
    let mut changes = crate::settings::Values::new();
    let mark = data_dir.join(PRESET_APPLIED_MARK);
    if !mark.is_file() {
        // Seed the recommended preset once for options the player has not set yet. Under "Padrão Sherex" on a Radeon over
        // 8 GB there is nothing to write, and no mark: "Personalizado" still gives it the card's preset later.
        let hw = crate::hardware::detect();
        let gpu = hw.gpu.as_deref().unwrap_or("");
        let first = crate::presets::first_settings(hw.vram(), gpu, launch.sherex_custom);
        if !first.is_empty() {
            for (key, value) in first {
                if !saved.contains_key(&key) {
                    changes.insert(key, value);
                }
            }
            let _ = fs::create_dir_all(data_dir);
            let _ = fs::write(&mark, format!("{:?}\r\n", crate::presets::recommended(hw.vram(), gpu)));
        }
    }
    // Ray tracing off is only an option: the player's own ray-tracing values are kept aside
    // when it is turned on and put back when it is turned off again.
    let backup = data_dir.join(RT_BACKUP);
    if launch.rt_off {
        let mut kept = crate::settings::Values::new();
        for (key, value) in RT_OFF_SETTINGS {
            if saved.get(*key).map(String::as_str) != Some(*value) {
                // A key the player never set goes back to a middle value, not to "low".
                let own = saved.get(*key).cloned().unwrap_or_else(|| rt_back_value(key).to_owned());
                kept.insert((*key).into(), own);
                changes.insert((*key).into(), (*value).into());
            }
        }
        if !kept.is_empty() && !backup.exists() {
            if let Ok(text) = serde_json::to_string_pretty(&kept) {
                let _ = std::fs::write(&backup, text);
            }
        }
    } else if let Ok(text) = std::fs::read_to_string(&backup) {
        if let Ok(kept) = serde_json::from_str::<crate::settings::Values>(&text) {
            for (key, value) in kept {
                if RT_OFF_SETTINGS.iter().any(|(k, _)| *k == key) {
                    changes.insert(key, value);
                }
            }
        }
        let _ = std::fs::remove_file(&backup);
    }
    // One at a time: a key this build's settings do not know leaves the others written.
    for (key, value) in changes {
        let one = crate::settings::Values::from([(key.clone(), value)]);
        if let Err(error) = crate::settings::save(data_dir, &one) {
            eprintln!("settings.ini: {key} not written: {error:#}");
        }
    }
}

/// Sherex AMD: `LARP_KEPT_MIPS_MB` for a card of `vram` bytes (unknown: as on 8 GB).
/// Sherex AMD 1.17: whether the alias pool's common-byte overlap limit goes off: on a small card
/// unless "Corrigir brilhos" keeps it, and with "Economia de VRAM" only below 12 GB. 13/12: players
/// with an RX 9070 had coloured blotches and square blocks when the picture changed (the pause menu
/// too, with no generated frame): the saver had turned the limit off on a 16 GB card, which has
/// room for the ~800 MB it saves.
fn alias_limit_off(vram: usize, water_fix: bool, vram_saver: bool) -> bool {
    let big = vram >= 12 << 30;
    (small_card(vram) && !water_fix) || (vram_saver && !big)
}

/// Sherex AMD 1.17: by the card's size, up from one figure for every card of 8 GB and more: the
/// textures the title let go and the engine keeps on the card to give back when they are asked
/// again (no read from the disk, no coarse texture while it comes). The engine's own ceiling is
/// 512 MB; 256 held a 16 GB card to an eighth of its room.
fn kept_mips_mb(vram: usize) -> &'static str {
    const GIB: usize = 1 << 30;
    match vram {
        0 => "256",
        v if v < 7 * GIB => "128",
        // 512 on 8 GB until the tests of 19/12: they did not give their room back in time (`RADEON_8GB`).
        v if v < 10 * GIB => "256",
        v if v < 14 * GIB => "512",
        _ => "1024",
    }
}

/// [`kept_mips_mb`], or the player's own figure in the launcher's environment (`SHEREX_KEPT_MIPS_MB`, MB).
fn kept_mips_choice(vram: usize) -> String {
    std::env::var("SHEREX_KEPT_MIPS_MB")
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| v.parse::<u32>().is_ok())
        .unwrap_or_else(|| kept_mips_mb(vram).to_owned())
}

/// Sherex AMD: the configuration tested on an RX 6600 (the Sherex AMD 0.28 launcher's), plus the
/// launcher's switches for VODKA 0.5.0's new engine paths and the controller.
fn sherex_amd_env(child: &mut Command, launch: &config::LaunchOptions, nvidia: bool) {
    let hw = crate::hardware::detect();
    let (card, gpu) = (hw.vram(), hw.gpu.as_deref().unwrap_or(""));
    if !nvidia {
        // FSR 4.1.2 (FidelityFX SDK 2.4.0) in place of the FSR 3.1 the runtime picks on an RX 6000
        // (3.1 on a 4-6 GB card, [`fsr_version`]). Not on the NVIDIA core: FSR 4 is AMD's.
        child.env("LARP_FSR_VERSION", fsr_version_for(&launch.fsr_version, card, crate::presets::weak(gpu)));
    }
    child
        // Sherex AMD 1.17: the engine's own mod loader loads Kerosene from `mods\` ([`sync_kerosene_with`]): with
        // Lafy Music's VISE only until 22/12 (VISE has `xinput1_4.dll`), now always, so that Kerosene comes in one
        // way with or without VISE (a VISE mod with Lafy Music off had the two loaders fight for that name).
        .env("LARP_NO_MODS", if launch.kerosene { "0" } else { "1" })
        // Sherex AMD: the kept mip textures (a cache on the card): 256 MB tested on 8 GB, 128 MB
        // under 7 GB (6 GB cards), where every MB of the card's memory counts.
        .env("LARP_KEPT_MIPS_MB", kept_mips_choice(crate::hardware::detect().vram()))
        // The card's memory by pool in the log every 10 s: what fills an 8 GB card, seen in
        // a player's log (one line, no cost in the frame).
        .env("LARP_MEM_LOG", "1")
        // Sending each list part as it is prepared: +1.5 fps (A/B in one match, RX 6600), with the
        // A/B's cut (the engine's own is 512 on CPUs of up to 12 threads).
        .env("LARP_SEND_AS_PREPARED", "1")
        .env("LARP_SEND_AS_PREPARED_MIN_WEIGHT", "256")
        .env("LARP_ASYNC_COMPUTE", if launch.async_compute { "1" } else { "0" })
        .env("LARP_DEFER_LISTS", if launch.defer_lists { "1" } else { "0" })
        .env("LARP_MNK", if launch.keyboard_mouse { "1" } else { "0" });
    if !nvidia {
        child
            // VODKA paths that change the card's work, off in the configuration tested on AMD (the
            // NVIDIA core keeps VODKA's own).
            .env("LARP_RT_FAST_TRACE", "0")
            .env("LARP_ALIAS_DIRECT", "0")
            .env("LARP_PLACE_MOVE", "0")
            // AMD Anti-Lag 2 (larp-gpu `antilag`): the driver's wait before the game reads the input.
            .env("LARP_ANTILAG", if launch.anti_lag { "1" } else { "0" });
    }
    // The alias pool's HIGH residency priority ("Proteger os alvos de desenho", `protect_targets`).
    // Until 21/12 it was forced off under 10 GB ("cost fps"), from runs that also had the overlap
    // limit's +818 MB or HIGH on everything the card reads; never measured alone.
    child.env("LARP_RESIDENCY_ALIAS_POOL", if launch.protect_targets { "1" } else { "0" });
    // "Aproveitar melhor a VRAM" and "Texturas cedem lugar ao driver" (teste 140): room on the card, and what
    // leaves it first when there is none.
    child
        .env("SHEREX_SMALL_HEAPS", if launch.small_heaps { "1" } else { "0" })
        .env("SHEREX_TEXTURES_YIELD", if launch.textures_yield { "1" } else { "0" })
        // "Proteger a memória do driver" (teste 141): AMD only, in the engine.
        .env("SHEREX_DRIVER_PRIORITY", if launch.driver_priority { "1" } else { "0" });
    // The common-byte overlap limit is off on cards under 10 GB, as in 1.11.28: it takes the pool
    // from 512 to ~1,330-1,420 MB on an 8 GB card, and with OBS and the rest the card went 1-2 GB
    // past its budget (5-7 fps, 1.12.28 logs). Without it some bright coloured sparkles on glass
    // can come back when the picture changes. "Economia de VRAM" (`vram_saver`) turns it off on a
    // bigger card that overflows.
    let vram = crate::hardware::detect().vram();
    let small = small_card(vram);
    // "Corrigir brilhos na água e no vidro" (`water_fix`) keeps the limit on a small card.
    if alias_limit_off(vram, launch.water_fix, launch.vram_saver) {
        child.env("LARP_ALIAS_OVERLAP_LIMIT", "0");
    }
    // Sherex AMD 1.16.28: the configuration measured on an RX 6600 8 GB + Ryzen 5 5600G + 16 GB
    // (12/12 tests 16-30). A value in the launcher's own environment wins (tests).
    let own = |key: &str, value: String| std::env::var(key).unwrap_or(value);
    child.env(
        "LARP_DSTORAGE_WORKERS",
        own("LARP_DSTORAGE_WORKERS", dstorage_workers(hw.logical_cores()).to_string()),
    );
    // With 16 GB of RAM the readers' 1.5 GB copy in the PC's memory pushed the game to the disk:
    // 1-3 s stops at every new area (test 21); without it, none over 1 s (test 22).
    let ram = crate::hardware::total_ram();
    if ram != 0 && ram < 20 << 30 {
        child.env("LARP_DSTORAGE_RAM_MB", own("LARP_DSTORAGE_RAM_MB", "0".into()));
    }
    if small {
        // The card's memory reserved for the game (`SetVideoMemoryReservation`, 85 % of its budget).
        child.env("LARP_VRAM_RESERVE_PCT", own("LARP_VRAM_RESERVE_PCT", "85".into()));
        // The streaming pressure at the system's budget (the engine's valve) takes the place of the
        // automatic texture levels, which held every texture 2-3 levels down ("massinha"). On a
        // 4-6 GB card the automatic levels stay: there a coarse texture beats a stall.
        if !tiny_card(vram) {
            child.env("LARP_AUTO_TEXTURES", own("LARP_AUTO_TEXTURES", "0".into()));
        }
    }
    // Ray tracing held back on the first frames of each entry into the world (AMD cards hung there).
    child.env("LARP_RT_HOLD_FRAMES", rt_hold_frames(launch.rt_hold_frames, gpu).to_string());
    // Exclusive fullscreen, which the driver's Radeon Super Resolution needs (off: the F10
    // menu's borderless or windowed).
    // A picture of another aspect than the monitor's: stretched over it (borderless or exclusive),
    // cropped to it keeping its aspect (borderless), or with black bars around.
    let fill = launch.fill_screen.trim().to_ascii_lowercase();
    child.env("LARP_BORDERLESS_STRETCH", if fill == "stretch" { "1" } else { "0" });
    child.env("LARP_BORDERLESS_CROP", if fill == "crop" { "1" } else { "0" });
    if launch.exclusive_fullscreen {
        child.env("LARP_DISPLAY_MODE", "exclusive");
    }
}

/// Sherex AMD 2.7.28: the 4PlayersCoop the package carries: `coop\shvi\shvi_core.dll` (ScriptHook VI with
/// the co-op patches), `coop\shvi\plugins\story_probe.asi` (the co-op itself), its `coop.ini` and natives.
const COOP_DIR: &str = "coop";

/// The package has the co-op (`coop\shvi\shvi_core.dll` beside vodka.exe).
fn coop_available(root: &Path) -> bool {
    root.join(COOP_DIR).join("shvi").join("shvi_core.dll").is_file()
}

/// Sherex AMD 2.7.28: the co-op's switches. The engine starts ScriptHook VI (and reads every pad on its
/// own, for the co-op's players) only with `VICTORY_SCRIPTHOOK=1`, from `VICTORY_SCRIPTHOOK_DIR\shvi`.
/// Off, those and the plugin's own `LARP_COOP_*` are taken out, so an old value in the launcher's
/// environment never turns it on.
fn coop_env(child: &mut Command, root: &Path, on: bool) {
    for key in [
        "VICTORY_SCRIPTHOOK",
        "VICTORY_SCRIPTHOOK_DIR",
        "LARP_COOP_DEMO",
        "LARP_COOP_DEMO_REDIRECT",
        "LARP_COOP_MENU_OPEN",
        "LARP_COOP_PASSENGER_REDIRECT",
        "LARP_COOP_PASSENGER_REQUEST",
    ] {
        child.env_remove(key);
    }
    if on && coop_available(root) {
        child.env("VICTORY_SCRIPTHOOK", "1").env("VICTORY_SCRIPTHOOK_DIR", root.join(COOP_DIR));
    }
}

/// Sherex AMD 2.7.28: what to say in the launcher's log about the co-op when the game opens, `None` for
/// nothing: it is on but this package does not carry it, or it shares keys with Kerosene or Lafy Music.
fn coop_note(root: &Path, launch: &config::LaunchOptions) -> Option<String> {
    if !launch.coop {
        return None;
    }
    if !coop_available(root) {
        return Some("Co-op: ligado, mas ainda não foi baixado. Instale o \"Co-op local\" na loja da aba Mods; por enquanto o jogo abre sem ele.".into());
    }
    // Sherex AMD 2.7.28: Lafy Music has no F8 since teste 133 (its toggle key is empty: the radio is picked on the wheel).
    let mut shared = Vec::new();
    if launch.true_keys {
        shared.push("F8 abre o menu do co-op e também liga o registro de depuração do TrueKeys");
    }
    // 4PlayersCoop 2.1.0 opens with LB + d-pad left: no longer Kerosene's RB + d-pad left.
    if shared.is_empty() {
        return Some("Co-op: ligado. No jogo, LB + seta para a esquerda (ou F8) abre o menu do co-op: P2 → Create P2, depois Device.".into());
    }
    Some(format!(
        "Co-op: ligado junto com o TrueKeys. As teclas se cruzam: {}. Abra o co-op pelo controle (LB + seta para a esquerda).",
        shared.join("; ")
    ))
}

/// Sherex AMD 1.16.28: the Kerosene the package carries (`kerosene\`: `bin\xinput1_4.dll`, its
/// loader, and `mods\`), and the file the launcher leaves in `mods\` beside vodka.exe when it put
/// Kerosene there.
const KEROSENE_DIR: &str = "kerosene";
const KEROSENE_MARK: &str = "Kerosene-pelo-launcher.txt";

/// Sherex AMD 1.16.28: puts the package's Kerosene beside vodka.exe (in `root`) when `on`, and takes
/// away what the launcher put there when not: a Kerosene installed by hand (no mark) is left as it
/// is, and an `xinput1_4.dll` of another mod is moved to `kerosene-backup\` first. What it did, to
/// say in the launcher's log, `None` for nothing.
#[cfg(test)]
fn sync_kerosene(root: &Path, on: bool) -> Option<String> {
    sync_kerosene_with(root, on, true)
}

/// [`sync_kerosene`], `loader` saying whether Kerosene's `xinput1_4.dll` goes beside vodka.exe too:
/// not while Lafy Music's VISE has that name ([`sync_lafy`]); the engine's mod loader then loads
/// `mods\ViceHook.dll`, which loads `Kerosene.asi` (`LARP_NO_MODS=0`, apps/larp `mods.rs`).
fn sync_kerosene_with(root: &Path, on: bool, loader: bool) -> Option<String> {
    let source = root.join(KEROSENE_DIR);
    let mods = root.join("mods");
    let mark = mods.join(KEROSENE_MARK);
    let dll = root.join("xinput1_4.dll");
    let ours = source.join("bin").join("xinput1_4.dll");
    if !on {
        if !mark.is_file() {
            return None;
        }
        let same = fs::read(&dll).ok().zip(fs::read(&ours).ok()).is_some_and(|(a, b)| a == b);
        if same {
            let _ = fs::remove_file(&dll);
        }
        let _ = fs::remove_file(mods.join("Kerosene.asi"));
        // ViceHook stays for the other mods that need it ([`sync_hooks`]).
        if !crate::mods::wants_vicehook(root) {
            let _ = fs::remove_file(mods.join("ViceHook.dll"));
        }
        let _ = fs::remove_dir_all(mods.join("Kerosene"));
        let _ = fs::remove_file(&mark);
        return Some("Kerosene: desligado (tirado da pasta do jogo).".into());
    }
    if !ours.is_file() {
        return Some("Kerosene: ligado, mas falta a pasta kerosene ao lado do vodka.exe (a atualização pelo launcher até a 1.16.28 não a trazia). Clique em \"Completar instalação\" no aviso do launcher, ou extraia o zip completo desta versão por cima da pasta.".into());
    }
    // Kerosene's own loader of an earlier start goes when the engine loads it (never another mod's).
    if !loader && dll.is_file() && fs::read(&dll).ok() == fs::read(&ours).ok() {
        let _ = fs::remove_file(&dll);
    }
    let installed = mark.is_file()
        && mods.join("Kerosene.asi").is_file()
        && (!loader || (dll.is_file() && fs::read(&dll).ok() == fs::read(&ours).ok()));
    if installed {
        return None;
    }
    if loader && dll.is_file() && !mark.is_file() && fs::read(&dll).ok() != fs::read(&ours).ok() {
        let backup = root.join("kerosene-backup");
        let _ = fs::create_dir_all(&backup);
        let _ = fs::rename(&dll, backup.join("xinput1_4.dll"));
    }
    let copied = (!loader || fs::copy(&ours, &dll).is_ok()) && copy_tree(&source.join("mods"), &mods).is_ok();
    if !copied {
        return Some("Kerosene: não deu para copiar para a pasta do jogo (feche o jogo e tente de novo).".into());
    }
    let _ = fs::write(&mark, "Kerosene posto pelo launcher do Sherex AMD (opção Kerosene). Desligue a opção para tirar.\r\n");
    Some("Kerosene: ligado (menu no jogo: controle RB + seta esquerda, teclado F4).".into())
}

/// ViceHook's host for Lua mods (`mods\scripts\<mod>\main.lua`), compiled with our ViceHook 0.20.0.
const LUA_HOST: &str = "ViceLua.asi";
/// VISE's loader of the models a mod brings (`mods\stream\`).
const STREAM_LOADER: &str = "vise-vfs.asi";

/// Sherex AMD 3.0.28: the hooks only some mods of the store need, there only while one of those is on: ViceHook with
/// Kerosene off, its Lua host ([`crate::mods::wants_lua`]) and VISE's model loader ([`crate::mods::wants_stream`]).
/// After [`sync_lafy`] and [`sync_kerosene_with`]. What went in, for the launcher's log.
fn sync_hooks(root: &Path, kerosene: bool) -> Option<String> {
    let same = |a: &Path, b: &Path| fs::read(a).ok().zip(fs::read(b).ok()).is_some_and(|(x, y)| x == y);
    let (package, mods) = (root.join(KEROSENE_DIR), root.join("mods"));
    let hook = crate::mods::wants_vicehook(root);
    let mut notes = Vec::new();
    for (wanted, optional, from, to, name) in [
        (hook, !kerosene, package.join("mods").join("ViceHook.dll"), mods.join("ViceHook.dll"), "ViceHook"),
        (crate::mods::wants_lua(root), true, package.join("lua").join(LUA_HOST), mods.join(LUA_HOST), "ViceHook Lua"),
        (
            crate::mods::wants_stream(root),
            true,
            root.join(LAFY_DIR).join("plugins").join(".disabled").join(STREAM_LOADER),
            root.join("plugins").join(STREAM_LOADER),
            "VISE VFS",
        ),
    ] {
        if wanted && !same(&from, &to) {
            let done = to.parent().is_none_or(|dir| fs::create_dir_all(dir).is_ok()) && fs::copy(&from, &to).is_ok();
            notes.push(if done { format!("{name} ligado") } else { format!("falta o {name} no pacote (\"Completar instalação\")") });
        } else if !wanted && optional && same(&from, &to) {
            let _ = fs::remove_file(&to);
        }
    }
    (!notes.is_empty()).then(|| format!("Para os mods da loja: {}.", notes.join(", ")))
}

/// Sherex AMD 1.17: the Lafy Music radio and VISE the package carries (`lafy\`). Since 2.7.28 (teste 134):
/// VISE 0.9.1 compiled from its code (`xinput1_4.dll`, `vise_core.dll`, `profiles\`, `plugins\vise-luau.asi`
/// for the Luau scripts, `plugins\vise-menu.asi`, the rest in `plugins\.disabled\`), phone-kit 0.3.0
/// (`plugins\phone-kit.asi`, `plugins\PhoneKit\`, `scripts\phone_kit\`: apps on the game's phone) and
/// Lafy Music 1.3.5 under its own name (`plugins\lafy-custom-radio.asi`; up to 1.3.4 it took the name
/// `vise-luau.asi`, so no Luau script ran), its data in `plugins\lafy-custom-radio\` and `scripts\lafy\`.
const LAFY_DIR: &str = "lafy";
const LAFY_MARK: &str = "plugins\\Lafy-pelo-launcher.txt";
/// VISE's files the launcher puts over what is there (an older VISE's), and takes away when VISE goes.
const VISE_FILES: &[&str] = &[
    "xinput1_4.dll",
    "vise_core.dll",
    "vise-bundle.json",
    "profiles\\1.0.2.1.json",
    "profiles\\natives.1.0.2.1.json",
    "plugins\\vise-luau.asi",
    "plugins\\vise-menu.asi",
    "plugins\\phone-kit.asi",
    "plugins\\PhoneKit\\phone-kit-host.exe",
];
/// The radio itself: only with the Lafy Music option on.
const LAFY_RADIO: &str = "plugins\\lafy-custom-radio.asi";
/// What of [`LAFY_DIR`] goes back out when nothing needs VISE (the radio's settings, the player's
/// links and songs in `plugins\lafy-custom-radio\` stay).
const LAFY_FILES: &[&str] = &[
    "xinput1_4.dll",
    "vise_core.dll",
    "vise-bundle.json",
    "profiles\\1.0.2.1.json",
    "profiles\\natives.1.0.2.1.json",
    "plugins\\vise-luau.asi",
    "plugins\\vise-menu.asi",
    "plugins\\phone-kit.asi",
    "plugins\\PhoneKit\\phone-kit-host.exe",
    LAFY_RADIO,
];
/// The plugins of VISE 0.5.0 the Moon's package brought: they refused the older VISE (`abi_mismatch`) and
/// nothing uses them (VODKA has its own mouse and keyboard: VICEHUSTLING's README asks for `vise-mnk.asi` out).
const VISE_OFF_BY_DEFAULT: &[&str] = &["vise-mnk.asi", "vise-vfs.asi", "vise-textures.asi"];

/// Sherex AMD 1.17 / 2.7.28: puts the package's VISE beside vodka.exe (in `root`) when `vise` (Lafy Music
/// on, or a VISE mod installed: [`crate::mods::wants_vise`]) and Lafy Music's radio when `lafy` too; takes
/// away what the launcher put there when nothing needs it. Kerosene's loader of the same name is replaced
/// (Kerosene then goes by the engine's mod loader, [`sync_kerosene_with`]); another mod's is moved to
/// `lafy-backup\`. The radio's own files (`radio.ini`, `youtube.txt`, the songs) are never written over.
fn sync_lafy(root: &Path, lafy: bool) -> Option<String> {
    sync_vise(root, lafy, lafy || crate::mods::wants_vise(root) || crate::mods::wants_stream(root))
}

fn sync_vise(root: &Path, lafy: bool, vise: bool) -> Option<String> {
    let source = root.join(LAFY_DIR);
    let mark = root.join(LAFY_MARK);
    let dll = root.join("xinput1_4.dll");
    let ours = source.join("xinput1_4.dll");
    let same = |a: &Path, b: &Path| fs::read(a).ok().zip(fs::read(b).ok()).is_some_and(|(x, y)| x == y);
    if !vise {
        if !mark.is_file() {
            return None;
        }
        for file in LAFY_FILES {
            let at = root.join(file);
            if same(&at, &source.join(file)) {
                let _ = fs::remove_file(&at);
            }
        }
        let _ = fs::remove_file(&mark);
        return Some("Lafy Music e VISE: desligados (tirados da pasta do jogo; as suas músicas e links ficam).".into());
    }
    if !ours.is_file() {
        return Some("Lafy Music / VISE: falta a pasta lafy ao lado do vodka.exe. Clique em \"Completar instalação\" no aviso do launcher, ou extraia o zip completo desta versão por cima da pasta.".into());
    }
    let radio = root.join(LAFY_RADIO);
    let radio_ok = if lafy { same(&radio, &source.join(LAFY_RADIO)) } else { !radio.is_file() };
    let installed =
        mark.is_file() && VISE_FILES.iter().all(|f| same(&root.join(f), &source.join(f))) && radio_ok && vise_lib_whole(&source, root);
    if installed {
        ensure_vise_ini(root);
        return None;
    }
    let kerosene_loader = root.join(KEROSENE_DIR).join("bin").join("xinput1_4.dll");
    if dll.is_file() && !same(&dll, &ours) && !same(&dll, &kerosene_loader) && !mark.is_file() {
        let backup = root.join("lafy-backup");
        let _ = fs::create_dir_all(&backup);
        let _ = fs::rename(&dll, backup.join("xinput1_4.dll"));
    }
    // Sherex AMD 2.0: Lafy Music 1.3.3 on keeps its data in `plugins\lafy-custom-radio\`.
    crate::lafy::migrate(root);
    retire_old_vise(root);
    let copied = VISE_FILES.iter().all(|f| {
        let to = root.join(f);
        to.parent().is_none_or(|p| fs::create_dir_all(p).is_ok()) && fs::copy(source.join(f), &to).is_ok()
    }) && {
        let lib = Path::new("scripts").join("lib");
        vise_lib_given(root) || !source.join(&lib).is_dir() || copy_tree(&source.join(&lib), &root.join(&lib)).is_ok()
    } && copy_missing(&source, root).is_ok();
    if !copied {
        return Some("Lafy Music / VISE: não deu para copiar para a pasta do jogo (feche o jogo e tente de novo).".into());
    }
    if lafy {
        if fs::copy(source.join(LAFY_RADIO), &radio).is_err() {
            return Some("Lafy Music: não deu para copiar a rádio para a pasta do jogo (feche o jogo e tente de novo).".into());
        }
    } else if same(&radio, &source.join(LAFY_RADIO)) {
        let _ = fs::remove_file(&radio);
    }
    ensure_vise_ini(root);
    vise_menu_keys(root);
    let _ = fs::write(&mark, format!("Lafy Music e VISE postos pelo launcher do Sherex AMD (opção Lafy Music, ou um mod do VISE na aba Mods), com as {VISE_LIB}.\r\n"));
    Some(if lafy {
        "Lafy Music e VISE 0.9.1: ligados (rádio: no carro, segure a seta para a esquerda e escolha Lafy Music; menu do VISE: F5 ou LB + seta para a direita).".into()
    } else {
        "VISE 0.9.1: ligado para os mods do VISE da aba Mods (menu do VISE: F5 ou LB + seta para a direita).".into()
    })
}

/// Sherex AMD 3.0.28: every library of VISE's scripts the package has (`scripts\lib\`: menus, prompts, pages of the
/// phone) is there too: over half of the store's scripts ask for one and stop without it. One a mod brought stays.
fn vise_lib_whole(source: &Path, root: &Path) -> bool {
    let lib = Path::new("scripts").join("lib");
    if !source.join(&lib).is_dir() {
        return true;
    }
    vise_lib_given(root)
        && fs::read_dir(source.join(&lib)).is_ok_and(|read| read.flatten().all(|e| root.join(&lib).join(e.file_name()).is_file()))
}

/// The libraries of this VISE were put over an older one's (the 2.5.28 brought 0.5.0's), once: said in [`LAFY_MARK`].
const VISE_LIB: &str = "bibliotecas do VISE 0.9.1";
fn vise_lib_given(root: &Path) -> bool {
    fs::read_to_string(root.join(LAFY_MARK)).is_ok_and(|text| text.contains(VISE_LIB))
}

/// Sherex AMD 2.7.28: what an older VISE left beside vodka.exe that the new one must not meet: Lafy Music
/// 1.3.4's radio under VISE's Luau plugin's name (replaced by the real one in [`VISE_FILES`]), the 0.5.0
/// plugins that refused the older core (`plugins\.disabled\`), and VISE 0.5.0's own ViceHook bridge at the
/// root while Kerosene's ViceHook is in `mods\` (two DLLs of that name: the bridge goes to `lafy-backup\`).
fn retire_old_vise(root: &Path) {
    let plugins = root.join("plugins");
    for name in VISE_OFF_BY_DEFAULT {
        let at = plugins.join(name);
        if at.is_file() {
            let off = plugins.join(".disabled");
            let _ = fs::create_dir_all(&off);
            let _ = fs::remove_file(off.join(name));
            let _ = fs::rename(&at, off.join(name));
        }
    }
    let bridge = root.join("ViceHook.dll");
    if bridge.is_file() && root.join("mods").join("ViceHook.dll").is_file() {
        let backup = root.join("lafy-backup");
        let _ = fs::create_dir_all(&backup);
        let _ = fs::remove_file(backup.join("ViceHook.dll"));
        let _ = fs::rename(&bridge, backup.join("ViceHook.dll"));
    }
}

/// Sherex AMD 2.7.28: `vise.ini` as the mods need it: the overlay on (VISE mods draw on it), up to 128 Luau
/// scripts (VISE loads 32 unless told; VICEHUSTLING alone brings 13) and scripts of up to 256 KB (its
/// `drug_dealer.luau` is over VISE's default 64 KB). Only raised, never lowered; the rest is the player's.
fn ensure_vise_ini(root: &Path) {
    let path = root.join("vise.ini");
    let text = fs::read_to_string(&path).unwrap_or_else(|_| "[vise]\r\n".to_owned());
    let fixed = vise_ini_fixed(&text);
    if fixed != text {
        let _ = fs::write(&path, fixed);
    }
}

/// [`ensure_vise_ini`]'s text: `enable_overlay = true`, `max_scripts` >= 128, `max_source_bytes` >= 262144.
fn vise_ini_fixed(text: &str) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if !lines.iter().any(|l| l.trim().eq_ignore_ascii_case("[vise]")) {
        lines.insert(0, "[vise]".into());
    }
    let want: [(&str, &str, Option<u64>); 3] =
        [("enable_overlay", "true", None), ("max_scripts", "128", Some(128)), ("max_source_bytes", "262144", Some(262_144))];
    for (key, value, floor) in want {
        let at = lines.iter().position(|l| {
            let t = l.trim_start_matches([';', '#', ' ', '\t']);
            t.split_once('=').is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key))
        });
        let line = format!("{key} = {value}");
        match at {
            Some(i) => {
                let active = !lines[i].trim_start().starts_with([';', '#']);
                let current = lines[i].split_once('=').map(|(_, v)| v.trim().to_ascii_lowercase()).unwrap_or_default();
                let fine = active
                    && match floor {
                        Some(min) => current.parse::<u64>().is_ok_and(|v| v >= min),
                        None => matches!(current.as_str(), "true" | "1" | "on" | "yes"),
                    };
                if !fine {
                    lines[i] = line;
                }
            }
            None => {
                let head = lines.iter().position(|l| l.trim().eq_ignore_ascii_case("[vise]")).unwrap_or(0);
                lines.insert(head + 1, line);
            }
        }
    }
    let mut out = lines.join(nl);
    out.push_str(nl);
    out
}

/// Sherex AMD 2.7.28: VISE's menu opened with F4 or Insert and RB + d-pad left by default: F4 and RB + left are
/// Kerosene's, and Insert reloads ViceHook's plugins. A settings file still on those untouched defaults (its menu
/// never loaded before VISE 0.9.1) moves to F5 and LB + d-pad right, in Portuguese; one the player changed stays.
fn vise_menu_keys(root: &Path) {
    let path = root.join("plugins").join("vise-menu-settings.json");
    let Ok(text) = fs::read_to_string(&path) else { return };
    let Ok(mut json) = serde_json::from_str::<serde_json::Value>(&text) else { return };
    let Some(ui) = json.get_mut("ui").and_then(|u| u.as_object_mut()) else { return };
    let untouched = ui.get("toggle_vk").and_then(|v| v.as_i64()).is_none_or(|v| v == 115 || v == 45 || v == 0)
        && ui.get("gamepad_combo").and_then(|v| v.as_i64()).is_none_or(|v| v == 0)
        && ui.get("language").and_then(|v| v.as_str()).is_none_or(|v| v == "en");
    if !untouched {
        return;
    }
    ui.insert("toggle_vk".into(), 116.into());
    ui.insert("gamepad_combo".into(), 3.into());
    ui.insert("language".into(), "pt-BR".into());
    if let Ok(out) = serde_json::to_string_pretty(&json) {
        let _ = fs::write(&path, out);
    }
}

/// Sherex AMD 1.17: copies the folder `from` into `to`, file by file, only what is not there yet.
pub(crate) fn copy_missing(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_missing(&entry.path(), &target)?;
        } else if !target.exists() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Sherex AMD 1.16.28: copies the folder `from` into `to`, file by file, over what is there.
fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Sherex AMD: `SCAN <done>/<total>`, the bytes of game files read before the count.
fn scan(text: &str) -> Option<(u64, u64)> {
    let (done, total) = text.trim().strip_prefix("SCAN ")?.split_whitespace().next()?.split_once('/')?;
    let (done, total): (u64, u64) = (done.parse().ok()?, total.parse().ok()?);
    (total > 0).then_some((done.min(total), total))
}

/// Sherex AMD: `PIPELINES <made>/<of>`, the game's pipelines made after its shaders.
fn pipelines(text: &str) -> Option<(u64, u64)> {
    let (done, total) = text.trim().strip_prefix("PIPELINES ")?.split_whitespace().next()?.split_once('/')?;
    let (done, total): (u64, u64) = (done.parse().ok()?, total.parse().ok()?);
    (total > 0).then_some((done.min(total), total))
}

fn progress(text: &str) -> Option<(u64, u64)> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix("PROGRESS ") {
        let (done, total) = rest.split_whitespace().next()?.split_once('/')?;
        let (done, total): (u64, u64) = (done.parse().ok()?, total.parse().ok()?);
        return (total > 0).then_some((done.min(total), total));
    }
    if let Some(rest) = text.strip_prefix("programs ") {
        let (done, total) = rest.trim().split_once(" translated of ")?;
        let (done, total): (u64, u64) = (
            done.parse().ok()?,
            total.split_whitespace().next()?.parse().ok()?,
        );
        return (total > 0).then_some((done.min(total), total));
    }
    None
}

fn read_lines(stream: impl Read, source: &'static str, output: mpsc::Sender<Line>) {
    let mut reader = BufReader::new(stream);
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        match reader.read_until(b'\n', &mut bytes) {
            Ok(0) => break,
            Ok(_) => {
                let text = String::from_utf8_lossy(&bytes)
                    .trim_end_matches(['\n', '\r'])
                    .to_owned();
                if output.send(Line { source, text }).is_err() {
                    break;
                }
            }
            Err(error) => {
                let _ = output.send(Line {
                    source,
                    text: format!("Reading process output: {error}"),
                });
                break;
            }
        }
    }
}

struct RunReport {
    exit: ExitStatus,
    unknown_prepare: bool,
    compatibility_mode: bool,
    /// The first Rust panic VODKA printed (`panicked at <file>:<line>`), if any.
    panic: Option<String>,
    /// VODKA's own crash report lines (`larp: unhandled exception …` and the
    /// `title said:` lines after it), when the run ended on a fault.
    fault: Vec<String>,
}

struct Output {
    app: AppHandle,
    log: File,
    /// Sherex AMD: this session's own log (`logshare`).
    session: Option<File>,
    status: Status,
}

impl Output {
    fn message(&mut self, message: impl Into<String>) {
        self.status.message = message.into();
        let _ = self.app.emit("process-status", &self.status);
    }

    fn lines(&mut self, lines: &[Line]) {
        for line in lines {
            let _ = writeln!(self.log, "[{}] {}", line.source, line.text);
            if let Some(session) = self.session.as_mut() {
                let _ = writeln!(session, "[{}] {}", line.source, line.text);
            }
        }
        let _ = self.app.emit("process-log", lines);
    }

    fn note(&mut self, text: impl Into<String>) {
        self.lines(&[Line {
            source: "launcher",
            text: text.into(),
        }]);
    }
}

impl Runner {
    pub fn busy(&self) -> bool {
        self.active.lock().unwrap().kind.is_some()
    }

    pub fn stop(&self) -> Result<()> {
        let mut active = self.active.lock().unwrap();
        if active.kind.is_some() {
            active.cancelled = true;
            if let Some(child) = active.child.as_mut()
                && child.try_wait()?.is_none()
            {
                child.kill().context("Stopping vodka.exe")?;
            }
        }
        Ok(())
    }

    pub fn start(
        &self,
        app: AppHandle,
        base: &Path,
        config: Config,
        kind: Kind,
        changes: Values,
        lang: Option<&str>,
    ) -> Result<()> {
        let mut active = self.active.lock().unwrap();
        ensure!(active.kind.is_none(), "An operation is already running");
        config.validate()?;
        let root = runtime_dir(&config.paths.larp_exe)?;
        // Save any pending F10/launcher settings BEFORE `prepare_command` reads `settings.ini`
        // (for LARP_XESS_FG, Series S native-mode guard, etc.) so changes apply on this launch.
        if kind == Kind::Play && !changes.is_empty() {
            settings::save(&config.paths.data_dir, &changes)?;
        }
        let mut first = prepare_command(&config, &root, kind)?;
        // Sherex AMD 2.0.29: TrueKeys in the game folder while its option is on, out while off. On,
        // the engine's own keyboard and mouse, its raw-input thread (TrueKeys reads the raw mouse at
        // the game's window) and its prompt icons (TrueKeys puts keycaps in) stay off. A failure is
        // said in the session's log and the game starts with the engine's own.
        let truekeys = (kind == Kind::Play).then(|| {
            let done = crate::truekeys::sync(&config.paths.game_dir, &root, crate::config::GAME_EXE, config.launch.true_keys);
            if config.launch.true_keys && done.is_ok() {
                first.env("LARP_MNK", "0").env("LARP_MOUSE_RAW_THREAD", "0").env("LARP_PROMPTS", "xbox");
            }
            match done {
                Ok(what) => format!("TrueKeys: {what}"),
                Err(why) => format!("TrueKeys: not installed: {why:#}"),
            }
        });
        // Sherex AMD: the settings menu over the game (F10) speaks the launcher's language.
        if let Some(lang) = lang.and_then(menu_lang) {
            first.env("LARP_MENU_LANG", lang);
        }
        let logs = base.join("logs");
        fs::create_dir_all(&logs)?;
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(logs.join("launcher.log"))?;
        let what = match kind {
            Kind::Play => "jogo",
            Kind::Shaders => "shaders",
            Kind::Profile => "perfil",
        };
        let (session_path, session) = crate::logshare::begin(&logs, what).unzip();
        let base = base.to_owned();
        let mut output = Output {
            app,
            log,
            session,
            status: Status {
                kind,
                active: true,
                message: String::new(),
                done: None,
                total: None,
                scanned: None,
                scan_total: None,
                pipelines: None,
                pipelines_total: None,
                failed: false,
            },
        };
        *active = Active {
            kind: Some(kind),
            child: None,
            cancelled: false,
        };
        drop(active);
        let runner = self.clone();
        output.message(format!("Starting {}", kind.label()));
        let started = Instant::now();
        thread::spawn(move || {
            output.note(format!(
                "{} • {}",
                kind.label(),
                config.paths.larp_exe.display()
            ));
            if let Some(line) = truekeys {
                output.note(line);
            }
            let result = runner.run(first, &config, &root, &mut output);
            let mut active = runner.active.lock().unwrap();
            if kind == Kind::Shaders
                && !active.cancelled
                && result.as_ref().is_ok_and(|r| r.exit.success() && !r.compatibility_mode)
            {
                mark_shaders_prepared(&config, &root);
            }
            output.status.active = false;
            let code = result.as_ref().ok().and_then(|report| report.exit.code());
            let message = if active.cancelled {
                if kind == Kind::Play {
                    "Game stopped".into()
                } else {
                    "Operation canceled".into()
                }
            } else {
                match result {
                    Ok(report) if report.exit.success() && report.compatibility_mode => {
                        "Shader translation finished in compatibility mode".into()
                    }
                    Ok(report) if report.exit.success() => format!("{} finished", kind.label()),
                    Ok(report) if kind == Kind::Profile && report.exit.code() == Some(3) => {
                        "NVIDIA shader profile needs no changes".into()
                    }
                    Ok(report) => {
                        output.status.failed = true;
                        if kind == Kind::Profile && report.exit.code() == Some(2) {
                            "NVIDIA shader profile requires administrator rights".into()
                        } else {
                            diagnose_exit(kind, &report, &root, &config.paths.data_dir)
                        }
                    }
                    Err(error) => {
                        output.status.failed = true;
                        format!("{error:#}")
                    }
                }
            };
            output.note(&message);
            // Sherex AMD: the session's log, closed, goes to the developer (where sharing is on).
            drop(output.session.take());
            // Sherex AMD: a game or preparation that ended on an error leaves a crash report
            // (`crashreport`), and the console shows it.
            if output.status.failed && kind != Kind::Profile {
                let crash_tail = read_recent_crash_tail(&root, &config.paths.data_dir);
                let crash = crate::crashreport::Crash {
                    what: kind.label(),
                    game: kind == Kind::Play,
                    message: &message,
                    code,
                    ran: started.elapsed(),
                    crash_tail: &crash_tail,
                };
                if let Some(lines) = crate::crashreport::write(&base, session_path.as_deref(), &crash) {
                    let lines: Vec<Line> = lines.into_iter().map(|text| Line { source: "launcher", text }).collect();
                    output.lines(&lines);
                }
            }
            if let Some(path) = session_path
                && kind != Kind::Profile
            {
                // Sherex AMD 1.17: the game's pipelines a game added go with its log (`pipeshare`); a
                // preparation's additions came from the package's list and are taken as sent.
                let list = config.paths.cache_dir.join("pipelines").join("created-pipelines.bin");
                if kind == Kind::Shaders {
                    crate::pipeshare::mark_prepared(&base, &list);
                }
                crate::logshare::share(
                    base,
                    config.launch.share_logs,
                    path,
                    kind.label().to_owned(),
                    message.clone(),
                    output.status.failed,
                    (kind == Kind::Play).then_some(list),
                );
            }
            output.message(message);
            *active = Active::default();
        });
        Ok(())
    }

    fn run(
        &self,
        mut first: Command,
        config: &Config,
        root: &Path,
        output: &mut Output,
    ) -> Result<RunReport> {
        let kind = output.status.kind;
        match kind {
            Kind::Play => {
                warn_foreign_shaders(config, root, output);
                ensure_nvprofile(&config.paths.larp_exe, root, output);
                // Sherex AMD 2.7.28 (22/12): a mod turned off before its scripts went with it is off for good now.
                let settled = crate::mods::settle(root);
                if !settled.is_empty() {
                    output.message(format!("Mods desligados que ainda rodavam os scripts: agora desligados por inteiro ({}).", settled.join(", ")));
                }
                if let Some(text) = sync_lafy(root, config.launch.lafy_music) {
                    output.message(&text);
                }
                if let Some(text) = sync_kerosene_with(root, config.launch.kerosene, false) {
                    output.message(&text);
                }
                if let Some(text) = sync_hooks(root, config.launch.kerosene) {
                    output.message(&text);
                }
                // Sherex AMD 2.7.28 (21/12): whatever loads it (this option, or the engine's loader beside VISE).
                // 22/12: and VISE's menu, which kept its own cheats (no police, endless ammo).
                if config.launch.kerosene_fresh {
                    let fresh = [crate::modclean::kerosene_fresh(root), crate::modclean::vise_fresh(root)];
                    fresh.iter().flatten().for_each(|text| output.message(text));
                }
                if let Some(text) = coop_note(root, &config.launch) {
                    output.message(&text);
                }
            }
            Kind::Shaders => {
                warn_foreign_shaders(config, root, output);
                // Sherex AMD 1.17: the package's list of the game's pipelines, merged into this PC's
                // by the preparation, so a first start has them made before the game.
                let seed = root.join(PIPELINE_SEED);
                if seed.is_file() {
                    first.env("LARP_PIPELINE_SEED", &seed);
                }
                first.arg("prepare-shaders").arg(&config.paths.game_dir).arg("--pipelines");
            }
            Kind::Profile => {
                first.arg("nvprofile");
            }
        };
        let report = self.execute(first, kind == Kind::Play && config.launch.discord_status, output)?;
        if kind == Kind::Profile
            && report.exit.code() == Some(2)
            && !self.active.lock().unwrap().cancelled
        {
            output.message("Applying NVIDIA shader profile (UAC prompt)…");
            if run_nvprofile_elevated(&config.paths.larp_exe, root) {
                let mut recheck = prepare_command(config, root, kind)?;
                recheck.arg("nvprofile");
                return self.execute(recheck, false, output);
            }
        }
        if kind == Kind::Shaders
            && !report.exit.success()
            && report.unknown_prepare
            && !self.active.lock().unwrap().cancelled
        {
            output.status.done = None;
            output.status.total = None;
            output.status.scanned = None;
            output.status.scan_total = None;
            output.status.pipelines = None;
            output.status.pipelines_total = None;
            output.message("Translating shaders in compatibility mode");
            output.note("This LARP build uses translate --pipelines. Compatibility mode reports shader and pipeline results, and may leave the gameplay cache unchanged.");
            let mut fallback = prepare_command(config, root, kind)?;
            fallback
                .arg("translate")
                .arg(&config.paths.game_dir)
                .arg("--pipelines");
            let mut report = self.execute(fallback, false, output)?;
            report.compatibility_mode = true;
            return Ok(report);
        }
        Ok(report)
    }

    /// Runs `command` to its end, telling Discord about it when `discord`.
    fn execute(&self, mut command: Command, discord: bool, output: &mut Output) -> Result<RunReport> {
        let mut active = self.active.lock().unwrap();
        ensure!(!active.cancelled, "Operation canceled");
        let mut child = command.spawn().context("Starting vodka.exe")?;
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        let _status = discord.then(|| crate::presence::start(child.id()));
        active.child = Some(child);
        drop(active);

        if output.status.kind == Kind::Play {
            output.message("Game running");
        } else if output.status.kind == Kind::Profile {
            output.message("Applying NVIDIA shader profile");
        } else if !output.status.message.starts_with("Translating") {
            output.message("Preparing shaders");
        }
        let (send, receive) = mpsc::channel();
        let error_send = send.clone();
        thread::spawn(move || read_lines(stdout, "stdout", send));
        thread::spawn(move || read_lines(stderr, "stderr", error_send));
        let mut unknown_prepare = false;
        let mut panic: Option<String> = None;
        let mut fault: Vec<String> = Vec::new();
        let mut exit = None;
        let mut disconnected = false;
        let mut exited_at = None;
        while exit.is_none() || !disconnected {
            let mut lines = Vec::new();
            match receive.recv_timeout(Duration::from_millis(60)) {
                Ok(line) => lines.push(line),
                Err(mpsc::RecvTimeoutError::Disconnected) => disconnected = true,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
            for _ in 0..255 {
                match receive.try_recv() {
                    Ok(line) => lines.push(line),
                    Err(mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }
            let mut update = None;
            for line in &lines {
                let lower = line.text.to_ascii_lowercase();
                if panic.is_none()
                    && let Some(at) = lower.find("panicked at ")
                {
                    panic = Some(line.text[at..].trim().to_owned());
                }
                if (fault.is_empty() && lower.contains("larp: unhandled exception"))
                    || (!fault.is_empty() && fault.len() < 4 && lower.trim_start().starts_with("title said:"))
                {
                    fault.push(line.text.trim().trim_start_matches("larp: ").to_owned());
                }
                unknown_prepare |= lower.contains("prepare-shaders")
                    && (lower.contains("unrecognized subcommand")
                        || lower.contains("unknown command")
                        || lower.contains("unexpected argument")
                        || lower.contains("unknown subcommand"));
                if output.status.kind == Kind::Shaders {
                    if let Some((done, total)) = scan(&line.text) {
                        output.status.scanned = Some(done);
                        output.status.scan_total = Some(total);
                        update = Some(line.text.clone());
                    } else if let Some((done, total)) = pipelines(&line.text) {
                        output.status.pipelines = Some(done);
                        output.status.pipelines_total = Some(total);
                        update = Some(line.text.clone());
                    } else if let Some((done, total)) = progress(&line.text) {
                        output.status.done = Some(done);
                        output.status.total = Some(total);
                        update = Some(line.text.clone());
                    } else if lower.starts_with("containers ") || lower.starts_with("programs ") {
                        update = Some(line.text.clone());
                    }
                }
            }
            if !lines.is_empty() {
                output.lines(&lines);
            }
            if let Some(message) = update {
                output.message(message);
            }
            if exit.is_none() {
                exit = self
                    .active
                    .lock()
                    .unwrap()
                    .child
                    .as_mut()
                    .unwrap()
                    .try_wait()?;
                if exit.is_some() {
                    exited_at = Some(Instant::now());
                }
            }
            if exited_at.is_some_and(|time| time.elapsed() > Duration::from_secs(1)) {
                break;
            }
            if disconnected && exit.is_none() {
                thread::sleep(Duration::from_millis(60));
            }
        }
        self.active.lock().unwrap().child = None;
        Ok(RunReport {
            exit: exit.unwrap(),
            unknown_prepare,
            compatibility_mode: false,
            panic,
            fault,
        })
    }
}

fn read_recent_crash_tail(root: &Path, data_dir: &Path) -> String {
    let mut candidates = Vec::new();
    if !data_dir.as_os_str().is_empty() {
        candidates.push(data_dir.join("7952987A").join("crashes.log"));
    }
    if let Ok(default_dir) = config::data_dir(root) {
        candidates.push(default_dir.join("7952987A").join("crashes.log"));
    }
    let Some(path) = candidates.into_iter().find(|p| p.is_file()) else {
        return String::new();
    };
    let Ok(meta) = fs::metadata(&path) else {
        return String::new();
    };
    if let Ok(modified) = meta.modified()
        && modified.elapsed().is_ok_and(|age| age > Duration::from_secs(120))
    {
        return String::new();
    }
    let Ok(text) = fs::read_to_string(&path) else {
        return String::new();
    };
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(24);
    lines[start..].join("\n")
}

fn diagnose_exit(kind: Kind, report: &RunReport, root: &Path, data_dir: &Path) -> String {
    if let Some(panic) = &report.panic {
        return diagnose_panic(kind, report.exit.code(), panic);
    }
    let mut tail = read_recent_crash_tail(root, data_dir);
    for line in &report.fault {
        tail.push('\n');
        tail.push_str(line);
    }
    // Sherex AMD (teste 134): an access violation names its module in Windows' own report (Application Error, event
    // 1000), which the game's log never has: the 134 crash was in mods\ViceHook.dll, and the hint blamed the MFG Unlocker.
    if report.exit.code().is_some_and(|c| c as u32 == 0xC000_0005) {
        if let Some(event) = windows_fault_event() {
            tail.push('\n');
            tail.push_str(&event);
        }
    }
    diagnose_exit_code(kind, report.exit.code(), &tail)
}

/// Sherex AMD: the newest "Application Error" report (event 1000) of the last two minutes, as text (it names the
/// faulting module and its path, in the system's language), `None` when there is none or it could not be read.
fn windows_fault_event() -> Option<String> {
    let out = command("wevtutil")
        .args([
            "qe",
            "Application",
            "/q:*[System[Provider[@Name='Application Error'] and (EventID=1000) and TimeCreated[timediff(@SystemTime) <= 120000]]]",
            "/c:1",
            "/rd:true",
            "/f:text",
        ])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    (out.status.success() && text.to_ascii_lowercase().contains("vodka.exe")).then_some(text)
}

/// Sherex AMD: the mod a crash report's text names as the faulting module (a file under `mods\` or `plugins\`, or
/// one of the mod loaders), by its file name.
fn faulting_mod(text: &str) -> Option<String> {
    const LOADERS: &[&str] = &["vicehook.dll", "vise_core.dll", "shvi_core.dll", "xinput1_4.dll", "truekeys.dll"];
    for token in text.split(|c: char| c.is_whitespace() || c == '"' || c == '\'') {
        let token = token.trim_end_matches([',', ';', ')']);
        // The game's own line ("larp: unhandled exception 0xc0000005 at ExtendedShops.asi+0x24217e") names the file
        // with no folder and with the offset: the game answers the exception itself, so Windows writes no report.
        // An .asi is always a mod.
        let (token, offset) = match token.split_once("+0x") {
            Some((file, _)) => (file, true),
            None => (token, false),
        };
        let lower = token.to_ascii_lowercase().replace('/', "\\");
        let file = lower.rsplit('\\').next().unwrap_or("");
        if offset && file.ends_with(".asi") {
            return Some(token[token.len() - file.len()..].to_string());
        }
        let in_mods = lower.contains("\\mods\\") || lower.contains("\\plugins\\") || lower.contains("\\shvi\\");
        // Windows' own xinput1_4.dll (System32) is no mod.
        let windows = lower.contains("\\windows\\");
        if !windows && ((in_mods && (file.ends_with(".asi") || file.ends_with(".dll"))) || LOADERS.contains(&file)) {
            let start = token.len() - file.len();
            return Some(token[start..].to_string());
        }
    }
    None
}

/// VODKA stopped on an internal error of its own (a Rust panic). Those also
/// end with 0xC0000409 (a panic on a thread that cannot unwind) or exit code
/// 101, which must not be reported as a VRAM, pagefile or GPU problem.
fn diagnose_panic(kind: Kind, code: Option<i32>, panic: &str) -> String {
    let code = code.map(|raw| format!(" ({:#010x})", raw as u32)).unwrap_or_default();
    let mut at: String = panic.chars().take(160).collect();
    if at.len() < panic.len() {
        at.push('…');
    }
    format!(
        "{} stopped on an internal engine error{code}: {at}. Update Sherex to the latest version; if it still happens, report it on GitHub with your logs (Console → Open Logs Folder).",
        kind.label()
    )
}

/// A card that hung (`DXGI_ERROR_DEVICE_HUNG`); the window shows it as it is (`refineFailureNotice`).
const CARD_HUNG: &str = "A placa de vídeo travou no meio do jogo (0x887A0006) e o Windows a reiniciou. Reinicie o PC antes de \
     jogar de novo: aberto logo em seguida, o jogo pode ficar com a tela preta. Se repetir, mande os logs: eles dizem o que \
     a placa estava fazendo.";

fn diagnose_exit_code(kind: Kind, code: Option<i32>, crash_tail: &str) -> String {
    let Some(raw) = code else {
        return format!("{} ended unexpectedly", kind.label());
    };
    let hex = raw as u32;
    let lower = crash_tail.to_ascii_lowercase();
    if lower.contains("os error 1455")
        || lower.contains("paging file is too small")
        || lower.contains("llvm error: out of memory")
    {
        return "Windows ran out of virtual memory / pagefile (os error 1455): Your Windows commit limit was exhausted. Set Windows pagefile to System Managed in PC Setup (with 20+ GB free on your Windows drive), close heavy background apps, and restart Windows.".into();
    }
    // Sherex AMD: a card or driver without what the engine's barriers need (D3D12 enhanced
    // barriers): older AMD cards on the legacy driver (RX 400/500, Vega).
    if lower.contains("enhanced barriers") {
        return "Your card or its driver has no DirectX 12 enhanced barriers, which Sherex needs: update the AMD Adrenalin driver. Older cards (RX 400/500, Vega) may not have them on their driver yet; Sherex RDNA (Versions) is the version for them, in test.".into();
    }
    match hex {
        0xC000_0005 if kind == Kind::Shaders => {
            "Shader preparation crashed (0xC0000005). Click Prepare Shaders again: finished shaders are kept, so it continues where it stopped. If it keeps crashing, update your GPU driver, set your Windows pagefile to System Managed, and close other heavy apps.".into()
        }
        0xC000_0005 if faulting_mod(crash_tail).is_some() => {
            let file = faulting_mod(crash_tail).unwrap_or_default();
            format!(
                "O jogo caiu dentro de um mod: {file} (0xC0000005). Desligue esse mod na aba Mods (Kerosene, Lafy Music/VISE \
                 e o co-op têm opção própria) e abra de novo; se parar de cair, o defeito é desse mod. O MFG Unlocker não tem a ver."
            )
        }
        0xC000_0005 => {
            if lower.contains("+0x2215c35") || lower.contains("+0x23cf683") {
                "30-Second Hang Watchdog (0xC0000005): A game frame or shader/pipeline compile stalled for over 30s. Click Play again — compiled shaders are already saved. If it happens mid-game, close heavy background apps and check crashes.log.".into()
            } else if lower.contains("amdxc64.dll") {
                "Crash (0xC0000005 in AMD shader compiler): Update your AMD Radeon driver, delete the cache folder, and try Series S.".into()
            } else if lower.contains("nvwgf2umx.dll") || lower.contains("sl.interposer") || lower.contains("mfgunlocker") {
                "Crash (0xC0000005 in NVIDIA / Frame Gen driver): Try turning off Built-in MFG-Unlocker or Frame Generation, and update your NVIDIA driver.".into()
            } else if lower.contains("larp-image-") {
                "Crash (0xC0000005 inside game code): Check that your Windows pagefile is System Managed (at least 2x RAM) and verify your game .rpf files are not corrupted.".into()
            } else {
                "Crash (0xC0000005 access violation): Try disabling Built-in MFG-Unlocker in Settings -> Upscaling, ensure Windows pagefile is System Managed, and check crashes.log in Open Logs Folder.".into()
            }
        }
        // Sherex (test 145): the card stopped answering, which is neither the NVIDIA profile nor the card's memory.
        0x887A_0005 | 0x887A_0006 if hex == 0x887A_0006 || lower.contains("0x887a0006") => CARD_HUNG.into(),
        0x887A_0005 | 0x887A_0006 => {
            "GPU Driver Reset / Device Removed (0x887A0005): On NVIDIA, run Apply NVIDIA Profile in Settings -> Advanced (sets 2 GB shader heap). On 8 GB GPUs, use Series S and close browsers/overlays.".into()
        }
        0xC000_0409 => {
            "Out of VRAM / Pagefile or Integrated GPU selected (0xC0000409): Set vodka.exe to High Performance GPU in Windows Graphics Settings, use Series S, and ensure Windows Virtual Memory (pagefile) is System Managed.".into()
        }
        0x8000_0003 => {
            if lower.contains("+0x3e42541") {
                "Game Assertion (0x80000003): Missing data\\ttdb\\graphics\\ttdb_graphics.ttpf in your game folder. Re-verify your game dump.".into()
            } else if lower.contains("+0x2237178") || lower.contains("+0x2237320") {
                "Game Assertion (0x80000003): Missing or corrupted appdata0.rpf. Ensure game_scarlett_master.exe is in the same folder as your .rpf files.".into()
            } else if lower.contains("+0x2219650") {
                "Game Assertion (0x80000003): Series S does not support Native/DLAA upscaler mode. Set Upscaler Mode to Quality or Performance.".into()
            } else if lower.contains("+0x1ce6e13") || lower.contains("+0x29defb1") {
                "Game Assertion (0x80000003): Corrupted or truncated .rpf archive in your game folder. Re-copy your game files.".into()
            } else if lower.contains("+0x19f4f58") {
                "Game Assertion (0x80000003): Windows ran out of memory while the game was starting (its pagefile was full). Set the Windows pagefile to System Managed in PC Setup (with 20+ GB free on that drive), close browsers and heavy apps, then click Play again. Your game files are fine.".into()
            } else if lower.contains("+0x2215c35") || lower.contains("+0x23cf683") {
                "30-Second Hang Watchdog (0x80000003): First-time shader/pipeline compile took over 30s. Simply click Play again — compiled shaders are already saved!".into()
            } else {
                "Game Assertion / Breakpoint (0x80000003): Check data\\7952987A\\crashes.log for the +0x offset, or verify your game files.".into()
            }
        }
        0xE06D_7363 => diagnose_cpp_exception(kind, crash_tail),
        78 => {
            "Unsupported GPU (exit 78): Your GPU does not support DirectX 12 Hardware Ray Tracing (DXR), which GTA VI requires (RTX 20-series / RX 6000-series or newer).".into()
        }
        _ => format!("{} ended with exit code {raw} ({hex:#010x})", kind.label()),
    }
}

/// An unhandled C++ exception (0xE06D7363): thrown by the game or by a graphics
/// component (driver, Streamline, frame generation). VODKA's crash line names
/// what was thrown; it is shown, with a hint for the causes it points to.
fn diagnose_cpp_exception(kind: Kind, crash_tail: &str) -> String {
    let lower = crash_tail.to_ascii_lowercase();
    let thrown = crash_tail
        .lines()
        .find(|l| l.contains("0xe06d7363") || l.contains("0xE06D7363"))
        .and_then(|l| l.split_once("(C++ "))
        .map(|(_, rest)| rest.trim_end_matches(')').trim_end_matches(" thrown").to_owned());
    let said = crash_tail
        .lines()
        .filter_map(|l| l.trim().strip_prefix("title said:"))
        .map(str::trim)
        .find(|l| !l.is_empty());
    let mut message = format!(
        "{} stopped on an error the game or a graphics component did not handle (0xE06D7363)",
        kind.label()
    );
    if let Some(said) = said {
        let said: String = said.chars().take(140).collect();
        message.push_str(&format!(": the game said \"{said}\""));
    } else if let Some(thrown) = thrown {
        message.push_str(&format!(" ({thrown})"));
    }
    message.push_str(". ");
    let hint = if lower.contains("887a0005") || lower.contains("887a0006") || lower.contains("887a0007") {
        "The GPU driver reset: run Apply NVIDIA Profile in Settings -> Advanced, use Series S on 8 GB cards, and close browsers and overlays."
    } else if lower.contains("d3d12 xdxr error") || lower.contains("887e0003") {
        "D3D12 / Agility SDK initialization failed: open Runtimes -> verify Direct3D 12 Agility SDK, set vodka.exe to High Performance NVIDIA GPU in Windows Graphics Settings, and close overlays (RivaTuner/MSI Afterburner)."
    } else if lower.contains("8007000e") || lower.contains("bad_alloc") || lower.contains("out of memory") {
        "Windows ran out of memory: set your pagefile to System Managed and close other heavy apps."
    } else if lower.contains("sl.") || lower.contains("mfgunlocker") || lower.contains("nvngx") {
        "It came from DLSS / Frame Generation: turn off Built-in MFG-Unlocker or Frame Generation and update your NVIDIA driver."
    } else {
        "Update your GPU driver, try with Frame Generation and Built-in MFG-Unlocker off, and click Play again. If it keeps happening, report it on GitHub with your logs (Console -> Open Logs Folder)."
    };
    message.push_str(hint);
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaders_mark_follows_the_install_and_the_game() {
        let dir = tempfile::tempdir().unwrap();
        let install = dir.path().join("Sherex");
        let game = dir.path().join("Jogo");
        fs::create_dir_all(install.join("shader-replace-amd-wide")).unwrap();
        fs::create_dir_all(&game).unwrap();
        fs::write(install.join("vodka.exe"), b"core").unwrap();
        fs::write(install.join("shader-replace-amd-wide").join("a.compute.dxil"), b"s").unwrap();
        fs::write(game.join(GAME_EXE), b"game").unwrap();
        let mut config = Config::initial(dir.path());
        config.paths.larp_exe = install.join("vodka.exe");
        config.paths.game_dir = game.clone();
        config.paths.cache_dir = dir.path().join("cache");
        config.paths.shader_replace = PathBuf::new();

        assert!(!shaders_prepared(&config), "nothing prepared yet");
        mark_shaders_prepared(&config, &install);
        assert!(shaders_prepared(&config));

        // A new game executable (a game update) asks for a new preparation.
        fs::write(game.join(GAME_EXE), b"game v2").unwrap();
        assert!(!shaders_prepared(&config));
        mark_shaders_prepared(&config, &install);
        assert!(shaders_prepared(&config));

        // So does a new AMD shader set (a Sherex update).
        fs::write(install.join("shader-replace-amd-wide").join("b.compute.dxil"), b"t").unwrap();
        assert!(!shaders_prepared(&config));
    }

    #[test]
    fn cpp_exceptions_show_what_was_thrown() {
        let tail = "unhandled exception 0xe06d7363 at KERNELBASE.dll+0xc569a (C++ .J = 0x887e0003 thrown)\ntitle said: D3D12 XDXR Error:";
        let message = diagnose_exit_code(Kind::Play, Some(0xE06D_7363_u32 as i32), tail);
        assert!(message.contains("0xE06D7363"), "{message}");
        assert!(message.contains("D3D12 XDXR Error:"), "{message}");
        let message = diagnose_exit_code(Kind::Play, Some(0xE06D_7363_u32 as i32), "");
        assert!(message.contains("Update your GPU driver"), "{message}");
        assert!(!message.contains("exit code"), "{message}");
    }

    #[test]
    fn shader_prepare_crashes_get_their_own_advice() {
        let message = diagnose_exit_code(Kind::Shaders, Some(0xC000_0005_u32 as i32), "");
        assert!(message.contains("Prepare Shaders again"), "{message}");
        assert!(!message.contains("MFG"), "{message}");
    }

    #[test]
    fn panics_are_not_reported_as_vram_problems() {
        let text = diagnose_panic(
            Kind::Shaders,
            Some(101),
            "panicked at crates\\larp-shader\\src\\emit\\bitcode\\opt.rs:4211:27:",
        );
        assert!(text.contains("internal engine error (0x00000065)"));
        assert!(text.contains("opt.rs:4211"));
        assert!(!text.contains("VRAM"));
    }

    #[test]
    fn shader_progress_accepts_both_cli_formats() {
        assert_eq!(progress("PROGRESS 4/12 compiling"), Some((4, 12)));
        assert_eq!(
            progress("programs     59 translated of 60 (600 IR instructions)"),
            Some((59, 60))
        );
        assert_eq!(progress("PROGRESS 0/0"), None);
        assert_eq!(scan("SCAN 512/2048"), Some((512, 2048)));
        assert_eq!(scan("SCAN 0/0"), None);
        assert_eq!(progress("SCAN 512/2048"), None);
        assert_eq!(pipelines("PIPELINES 36576/96230"), Some((36576, 96230)));
        assert_eq!(progress("PIPELINES 36576/96230"), None);
        assert_eq!(pipelines("PIPELINES 0/0"), None);
        assert_eq!(progress("containers   10 (1 duplicates skipped)"), None);
    }

    #[test]
    fn play_sets_dlss_int8_environment_only_when_enabled() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        // Sherex AMD: the AMD replacement shaders' folder a launch needs beside vodka.exe.
        fs::create_dir_all(root.join("shader-replace-amd-wide")).unwrap();
        let game = temp.path().join("game");
        let runtime = game.join("bin").join("dlss-int8");
        fs::create_dir_all(&runtime).unwrap();
        fs::write(runtime.join("dlssg_sm86.dll"), b"marker").unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };

        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert!(child.get_envs().all(|(key, value)| {
            !key.to_string_lossy().starts_with("LARP_DLSS_INT8") || value.is_none()
        }));

        config.launch.dlss_int8 = "m-int8".into();
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        let env: std::collections::HashMap<_, _> = child.get_envs().collect();
        assert_eq!(
            env[std::ffi::OsStr::new("LARP_DLSS_INT8")],
            Some(std::ffi::OsStr::new("m-int8"))
        );
        assert_eq!(
            env[std::ffi::OsStr::new("LARP_DLSS_INT8_DIR")],
            Some(runtime.as_os_str())
        );
    }

    #[test]
    fn mfg_first_launch_menu_is_marked_seen() {
        assert_eq!(mfg_menu_marked_seen("").unwrap(), "[Overlay]\r\nFirstLaunchMenuShown=1\r\n");
        assert_eq!(
            mfg_menu_marked_seen("[Overlay]\nLayoutScale=1.5\n[Diagnostics]\nLogging=0\n").unwrap(),
            "[Overlay]\r\nLayoutScale=1.5\r\nFirstLaunchMenuShown=1\r\n[Diagnostics]\r\nLogging=0\r\n"
        );
        assert_eq!(
            mfg_menu_marked_seen("[Overlay]\r\nFirstLaunchMenuShown=0\r\n").unwrap(),
            "[Overlay]\r\nFirstLaunchMenuShown=1\r\n"
        );
        assert_eq!(mfg_menu_marked_seen("[overlay]\nFirstLaunchMenuShown = 1\n"), None);
        assert_eq!(
            mfg_menu_marked_seen("[Diagnostics]\nLogging=0").unwrap(),
            "[Diagnostics]\r\nLogging=0\r\n\r\n[Overlay]\r\nFirstLaunchMenuShown=1\r\n"
        );
    }

    #[test]
    fn xess_past_2x_goes_by_the_card_and_the_choice() {
        let set = |generator: &str, times: &str| {
            crate::settings::Values::from([
                ("frame_generator".to_owned(), generator.to_owned()),
                ("frame_generation".to_owned(), times.to_owned()),
            ])
        };
        let mut launch = config::LaunchOptions::default();
        // AMD: what was picked with XeSS, in the launcher or in F10; 2x needs no unlocker, nor does FSR.
        assert_eq!(xess_unlocked_frames("amd", &launch, &set("xess", "3x")), Some(3));
        assert_eq!(xess_unlocked_frames("amd", &launch, &set("xess", "4x")), Some(4));
        assert_eq!(xess_unlocked_frames("amd", &launch, &set("xess", "2x")), None);
        assert_eq!(xess_unlocked_frames("amd", &launch, &set("fsr", "4x")), None);
        assert_eq!(xess_unlocked_frames("amd", &launch, &crate::settings::Values::new()), None);
        // 5x and 6x are the launcher's own, over the 4x of settings.ini.
        launch.use_mfg_unlocker = true;
        launch.xemfg_frames = 6;
        assert_eq!(xess_unlocked_frames("amd", &launch, &set("xess", "4x")), Some(6));
        assert_eq!(xess_unlocked_frames("amd", &launch, &set("xess", "3x")), Some(3));
        // Intel's cards have their own up to 4x; NVIDIA has its own switch.
        assert_eq!(xess_unlocked_frames("intel", &launch, &set("xess", "4x")), None);
        assert_eq!(xess_unlocked_frames("nvidia", &launch, &set("xess", "4x")), None);
        launch.xemfg_nvidia = true;
        assert_eq!(xess_unlocked_frames("nvidia", &launch, &set("dlss", "2x")), Some(6));
    }

    #[test]
    fn xemfg_config_writes_multiplier_and_disables_backspace_hotkey() {
        let ini = mfg_ui_ini_for_xemfg("[Overlay]\nLayoutScale=1.0\nToggleKey=8\n");
        assert!(ini.contains("FirstLaunchMenuShown=1\r\n"));
        assert!(ini.contains("ToggleKey=252\r\n"));
        assert!(ini.contains("LayoutScale=1.0\r\n"));
        assert!(ini.contains("[XeMFG]\r\nProxyBackBuffers=1\r\n"));

        // OptiScaler SDK route disables standalone mode while recording the chosen multiplier.
        let json = mfg_universal_json_for_xemfg(r#"{"xemfgStandalone":1,"xemfgFrames":4,"customKey":7}"#, 6, false);
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["xemfgStandalone"], 0);
        assert_eq!(parsed["xemfgFrames"], 6);
        assert_eq!(parsed["customKey"], 7);

        // Standalone fallback sets xemfgStandalone=1.
        let standalone: serde_json::Value =
            serde_json::from_str(&mfg_universal_json_for_xemfg("", 3, true)).unwrap();
        assert_eq!(standalone["xemfgStandalone"], 1);
        assert_eq!(standalone["xemfgFrames"], 3);

        // Out-of-range values clamp to 2..=6.
        let low: serde_json::Value = serde_json::from_str(&mfg_universal_json_for_xemfg("", 1, false)).unwrap();
        assert_eq!(low["xemfgFrames"], 2);
        let high: serde_json::Value = serde_json::from_str(&mfg_universal_json_for_xemfg("", 9, false)).unwrap();
        assert_eq!(high["xemfgFrames"], 6);

        // OptiScaler.ini uses zero-overhead ASI plugin host mode and shares xess\ DLLs.
        let opti = optiscaler_ini_for_xemfg(Path::new(r"C:\game\xess"));
        assert!(opti.contains("FGInput=nofg\r\n"));
        assert!(opti.contains("OverlayMenu=false\r\n"));
        assert!(opti.contains("Dxgi=false\r\n"));
        assert!(opti.contains("LoadAsiPlugins=true\r\n"));
        assert!(opti.contains("[FSR]\r\nFsr4DoNotLoadAmdxc64=true\r\n"));
        assert!(opti.contains(r"XeFGPath=C:\game\xess\libxess_fg.dll"));
        assert!(opti.contains(r"XeLLPath=C:\game\xess\libxell.dll"));
        assert!(is_managed_larp_env("LARP_OPTISCALER"));
    }

    #[test]
    fn mfg_unlocker_auto_resolves_and_requires_streamline() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("bin");
        let game = temp.path().join("game");
        let mfg = root.join("mfg").join("MFGUnlocker.dll");
        fs::create_dir_all(mfg.parent().unwrap()).unwrap();
        fs::write(&mfg, b"dll").unwrap();

        let mut launch = config::LaunchOptions::default();
        // Sherex AMD: the MFG-Unlocker (NVIDIA frame generation) is off by default on AMD; the
        // resolver is checked as VODKA's default (on) has it.
        assert!(!launch.use_mfg_unlocker);
        launch.use_mfg_unlocker = true;
        assert_eq!(
            resolve_mfg_unlocker(&root, &game, &launch, false).unwrap(),
            None
        );
        assert_eq!(
            resolve_mfg_unlocker(&root, &game, &launch, true).unwrap(),
            Some(mfg.clone())
        );

        launch.use_mfg_unlocker = false;
        assert_eq!(
            resolve_mfg_unlocker(&root, &game, &launch, true).unwrap(),
            None
        );
    }

    /// Every `"LARP_*"` key literal in `prepare_command`'s source, so a key added there later
    /// without adding it to [`MANAGED_LARP_ENV_KEYS`] fails this test.
    fn prepare_command_literal_keys() -> Vec<String> {
        let source = include_str!("process.rs");
        let start = source.find("fn prepare_command(").expect("prepare_command in process.rs");
        // (up to its closing brace, the first line that is only `}`, whatever the line endings)
        let mut keys = Vec::new();
        let mut closed = false;
        for line in source[start..].lines() {
            if line.trim_end() == "}" {
                closed = true;
                break;
            }
            let mut rest = line;
            while let Some(at) = rest.find("\"LARP_") {
                let tail = &rest[at + 1..];
                let end = tail.find('"').expect("closing quote");
                keys.push(tail[..end].to_owned());
                rest = &tail[end + 1..];
            }
        }
        assert!(closed, "end of prepare_command");
        keys
    }

    #[test]
    fn every_key_prepare_command_sets_is_managed() {
        let literals = prepare_command_literal_keys();
        // (a sanity check that the scan found the body: these are set on every launch)
        for key in ["LARP_LOG", "LARP_GAME_DIR", "LARP_RT", "LARP_NO_TEARING", "LARP_XESS_FG", "LARP_XESS_PATH"] {
            assert!(literals.iter().any(|k| k == key), "{key} not found in prepare_command");
        }
        for key in &literals {
            assert!(is_managed_larp_env(key), "{key} is set by prepare_command but not managed");
        }
        for def in SETTINGS {
            if let Some(key) = def.env {
                assert!(is_managed_larp_env(&key.to_ascii_uppercase()), "SETTINGS env key {key} not managed");
            }
        }

        // And what a launch with every optional key turned on really sets.
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        // Sherex AMD: the AMD replacement shaders' folder a launch needs beside vodka.exe.
        fs::create_dir_all(root.join("shader-replace-amd-wide")).unwrap();
        let game = temp.path().join("game");
        let runtime = game.join("bin").join("dlss-int8");
        fs::create_dir_all(&runtime).unwrap();
        fs::write(runtime.join("dlssg_sm86.dll"), b"marker").unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };
        let launch = &mut config.launch;
        launch.resolution = "1920x1080".into();
        launch.dlss_preset = "k".into();
        launch.dlss_int8 = "m-int8".into();
        launch.ultimate_edition = true;
        launch.allow_tearing = false;
        launch.ds_triggers = false;
        launch.ds_haptics = false;
        launch.ds_trigger_strength = "weak".into();
        launch.ds_lightbar = "off".into();
        launch.mip_bias = Some(-0.5);
        launch.dstorage_cache_gb = Some(4);
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        let set: Vec<String> = child
            .get_envs()
            .filter(|(_, value)| value.is_some())
            .map(|(key, _)| key.to_string_lossy().to_ascii_uppercase())
            .filter(|key| key.starts_with("LARP_"))
            .collect();
        for key in ["LARP_RESOLUTION", "LARP_NO_TEARING", "LARP_MIP_BIAS", "LARP_DSTORAGE_CACHE_GB"] {
            assert!(set.iter().any(|k| k == key), "{key} not set by the test launch");
        }
        for key in &set {
            assert!(is_managed_larp_env(key), "{key} is set by prepare_command but not managed");
        }
    }

    #[test]
    fn the_1_16_28_defaults_for_small_cards() {
        const GIB: usize = 1 << 30;
        assert_eq!(stream_budget(None, 8 * GIB - (200 << 20), true), Some(3200));
        assert_eq!(stream_budget(None, 8 * GIB - (200 << 20), false), Some(2800));
        assert_eq!(stream_budget(Some(3000), 8 * GIB, true), Some(3000));
        assert_eq!(stream_budget(None, 16 * GIB, true), None);
        assert_eq!(card_budget(None, 8 * GIB - (200 << 20), true), Some(7000));
        assert_eq!(card_budget(None, 8 * GIB - (200 << 20), false), Some(6500));
        assert_eq!(card_budget(None, 6 * GIB, true), None);
        assert_eq!(card_budget(None, 12 * GIB, true), None);
        assert_eq!(card_budget(Some(6000), 8 * GIB, true), Some(6000));
        assert_eq!(fsr_version_for("auto", 8 * GIB - (200 << 20), true), "3", "a slow card of 8 GB");
        assert_eq!(rt_hold_frames(None, "AMD Radeon RX 6600"), 60);
        assert_eq!(rt_hold_frames(None, "AMD Radeon RX 6650 XT"), 60);
        assert_eq!(rt_hold_frames(None, "AMD Radeon RX 7600"), 300);
        assert_eq!(rt_hold_frames(Some(120), "AMD Radeon RX 6600"), 120);
        assert_eq!(dstorage_workers(12), 6);
        assert_eq!(dstorage_workers(4), 2);
        assert_eq!(dstorage_workers(32), 8);
        assert_eq!(prompts_style("auto"), None);
        assert!(!alias_limit_off(16 * GIB - (200 << 20), false, true), "a 16 GB card keeps the limit with the saver on");
        assert!(!alias_limit_off(16 * GIB - (200 << 20), false, false));
        assert!(alias_limit_off(8 * GIB - (200 << 20), false, false), "8 GB: off unless the water fix");
        assert!(!alias_limit_off(8 * GIB - (200 << 20), true, false));
        assert!(alias_limit_off(8 * GIB - (200 << 20), true, true), "8 GB: the saver wins over the water fix");
        assert!(alias_limit_off(10 * GIB, false, true), "10 GB: the saver still counts");
        assert_eq!(stream_budget(None, 4 * GIB - (200 << 20), true), Some(1200));
        assert_eq!(stream_budget(None, 6 * GIB - (200 << 20), true), Some(2000));
        assert_eq!(stream_budget(None, 16 * GIB - (200 << 20), true), None);
        assert_eq!(stream_budget(Some(900), 4 * GIB, true), Some(900));
        assert_eq!(fsr_version(4 * GIB - (200 << 20), false), "3");
        assert_eq!(fsr_version(8 * GIB - (200 << 20), false), "4");
        assert_eq!(fsr_version(0, false), "4");
        assert_eq!(fsr_version_for("auto", 8 * GIB - (200 << 20), false), "4");
        assert_eq!(fsr_version_for("auto", 4 * GIB - (200 << 20), false), "3");
        assert_eq!(fsr_version_for("4", 4 * GIB - (200 << 20), false), "4");
        assert_eq!(fsr_version_for("3", 8 * GIB - (200 << 20), false), "3");
        assert_eq!(fsr_version_for("", 8 * GIB - (200 << 20), false), "4");
        assert_eq!(kept_mips_mb(4 * GIB), "128");
        assert_eq!(kept_mips_mb(8 * GIB - (200 << 20)), "256");
        assert_eq!(kept_mips_mb(12 * GIB - (200 << 20)), "512");
        assert_eq!(kept_mips_mb(16 * GIB - (200 << 20)), "1024");
        assert_eq!(kept_mips_mb(0), "256");
        assert_eq!(ps_pad_mode("auto"), None);
        assert_eq!(ps_pad_mode(""), None);
        assert_eq!(ps_pad_mode("direct"), Some("native"));
        assert_eq!(ps_pad_mode("remapper"), Some("0"));
        assert_eq!(vram_hold_mode("auto", 8 * GIB - (200 << 20)), Some("1"));
        assert_eq!(vram_hold_mode("auto", 4 * GIB), Some("1"));
        assert_eq!(vram_hold_mode("auto", 0), Some("1"));
        assert!(governor_on("auto", 8 * GIB - (200 << 20)));
        assert!(!governor_on("auto", 16 * GIB));
        assert!(governor_on("on", 16 * GIB));
        assert!(!governor_on("off", 8 * GIB));
        assert_eq!(vram_hold_mode("auto", 10 * GIB - (50 << 20)), None);
        assert_eq!(vram_hold_mode("auto", 16 * GIB), None);
        assert_eq!(vram_hold_mode("off", 8 * GIB), None);
        assert_eq!(vram_hold_mode("scenes", 16 * GIB), Some("cenas"));
        assert_eq!(vram_hold_mode("game", 16 * GIB), Some("1"));
        assert_eq!(vram_hold_mode("total", 8 * GIB), Some("total"));
        assert_eq!(prompts_style("PlayStation"), Some("playstation"));
        assert_eq!(prompts_style("xbox"), Some("xbox"));
        assert_eq!(prompts_style("keys"), Some("keys"));
    }

    /// Sherex AMD 2.7.28 (teste 138): "Economia de VRAM (pipelines)" wins over the new engine's forced full replay.
    #[test]
    fn the_pipelines_vram_saver_asks_for_the_drawn_ones_only() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        fs::create_dir_all(root.join("shader-replace-amd-wide")).unwrap();
        fs::write(root.join("sherex-076.marker"), b"").unwrap();
        let game = temp.path().join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(env_of(&child, "LARP_LAZY_PIPELINES"), Some(Some("0".into())));
        assert_eq!(env_of(&child, "LARP_LAZY_DRAWN_REPLAY"), None);
        config.launch.pipelines_drawn_only = true;
        // A PC with no game behind it yet still makes them all.
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(env_of(&child, "LARP_LAZY_PIPELINES"), Some(Some("0".into())));
        fs::create_dir_all(config.paths.cache_dir.join("pipelines")).unwrap();
        let drawn = config.paths.cache_dir.join("pipelines").join("drawn-pipelines.txt");
        fs::write(&drawn, "1b1a66a9f74087d3e80be848d64cb94e\n".repeat(200)).unwrap();
        assert!(!drawn_before(&config.paths.cache_dir), "a minute of play is not enough");
        fs::write(&drawn, "1b1a66a9f74087d3e80be848d64cb94e\n".repeat(4000)).unwrap();
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(env_of(&child, "LARP_LAZY_PIPELINES"), Some(Some("1".into())));
        assert_eq!(env_of(&child, "LARP_LAZY_DRAWN_REPLAY"), Some(Some("1".into())));
    }

    #[test]
    fn the_render_targets_are_protected_unless_turned_off() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("launcher");
        fs::create_dir_all(root.join("shader-replace-amd-wide")).unwrap();
        let game = temp.path().join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join(GAME_EXE), b"exe").unwrap();
        let mut config = Config {
            paths: config::Paths {
                game_dir: game,
                larp_exe: root.join("vodka.exe"),
                data_dir: temp.path().join("data"),
                cache_dir: temp.path().join("cache"),
                ..Default::default()
            },
            ..Default::default()
        };
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(env_of(&child, "LARP_RESIDENCY_ALIAS_POOL"), Some(Some("1".into())));
        config.launch.protect_targets = false;
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(env_of(&child, "LARP_RESIDENCY_ALIAS_POOL"), Some(Some("0".into())));
        for key in ["SHEREX_SMALL_HEAPS", "SHEREX_TEXTURES_YIELD", "SHEREX_DRIVER_PRIORITY"] {
            assert_eq!(env_of(&child, key), Some(Some("1".into())), "{key}");
        }
        config.launch.small_heaps = false;
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(env_of(&child, "SHEREX_SMALL_HEAPS"), Some(Some("0".into())));
        assert_eq!(env_of(&child, "SHEREX_TEXTURES_YIELD"), Some(Some("1".into())));
        config.launch.textures_yield = false;
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(env_of(&child, "SHEREX_TEXTURES_YIELD"), Some(Some("0".into())));
        assert_eq!(env_of(&child, "SHEREX_DRIVER_PRIORITY"), Some(Some("1".into())));
        config.launch.driver_priority = false;
        let child = prepare_command(&config, &root, Kind::Play).unwrap();
        assert_eq!(env_of(&child, "SHEREX_DRIVER_PRIORITY"), Some(Some("0".into())));
    }

    /// The value `coop_env` left for `key` on `child`: `Some(None)` taken out, `None` not touched.
    fn env_of(child: &Command, key: &str) -> Option<Option<String>> {
        child
            .get_envs()
            .find(|(k, _)| *k == std::ffi::OsStr::new(key))
            .map(|(_, v)| v.map(|v| v.to_string_lossy().into_owned()))
    }

    #[test]
    fn a_hung_card_asks_for_a_restart_and_not_for_the_nvidia_profile() {
        let tail = "larp: host GPU failure: device removed while checking relay fences; device removed: O GPU não \
                    responderá a mais comandos. (0x887A0006)";
        for code in [0x887A_0005_u32, 0x887A_0006] {
            let said = diagnose_exit_code(Kind::Play, Some(code as i32), tail);
            assert!(said.contains("0x887A0006") && said.contains("Reinicie o PC") && !said.contains("NVIDIA"), "{said}");
        }
        assert!(diagnose_exit_code(Kind::Play, Some(0x887A_0005_u32 as i32), "").contains("NVIDIA"));
    }

    #[test]
    fn a_crash_in_a_mod_names_the_mod_and_not_the_mfg_unlocker() {
        let event = "Nome do aplicativo com falha: vodka.exe, versão: 0.0.0.0\r\nNome do módulo com falha: ViceHook.dll, versão: 0.26.0.0\r\n\
                     Caminho do módulo com falha: C:\\Jogo\\pacote\\mods\\ViceHook.dll";
        assert_eq!(faulting_mod(event).as_deref(), Some("ViceHook.dll"));
        let hint = diagnose_exit_code(Kind::Play, Some(0xC000_0005u32 as i32), event);
        assert!(hint.contains("ViceHook.dll") && hint.contains("aba Mods") && !hint.contains("Try disabling"), "{hint}");
        assert_eq!(faulting_mod("Faulting module path: C:\\Jogo\\plugins\\ExtendedShops.asi").as_deref(), Some("ExtendedShops.asi"));
        // The game's own report (teste 143): the file with no folder, and the title's image in the stack below it.
        let own = "unhandled exception 0xc0000005 at ExtendedShops.asi+0x24217e (read 0x12625affdc: reserved, never committed)\n\
                   #1  ExtendedShops.asi+0x498f02\n#2  larp-image-b99f876b74d4a77f.dll+0x100af56";
        assert_eq!(faulting_mod(own).as_deref(), Some("ExtendedShops.asi"));
        let hint = diagnose_exit_code(Kind::Play, Some(0xC000_0005u32 as i32), own);
        assert!(hint.contains("ExtendedShops.asi") && !hint.contains("pagefile"), "{hint}");
        // Under the game's own code the mod only called in: a crash there is not laid on it by the first line.
        assert_eq!(faulting_mod("unhandled exception 0xc0000005 at larp-image-b99f876b74d4a77f.dll+0x100af56"), None);
        assert_eq!(faulting_mod("Faulting module path: C:\\Windows\\System32\\ntdll.dll"), None);
        assert_eq!(faulting_mod("Faulting module path: C:\\Windows\\System32\\xinput1_4.dll"), None);
        assert!(diagnose_exit_code(Kind::Play, Some(0xC000_0005u32 as i32), "").contains("Try disabling"));
    }

    #[test]
    fn coop_turns_scripthook_on_only_when_asked_and_carried() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        // Off: the switches are taken out.
        let mut child = Command::new("vodka.exe");
        coop_env(&mut child, root, false);
        assert_eq!(env_of(&child, "VICTORY_SCRIPTHOOK"), Some(None));
        assert_eq!(env_of(&child, "LARP_COOP_MENU_OPEN"), Some(None));
        // On, but the package has no co-op: still off.
        let mut child = Command::new("vodka.exe");
        coop_env(&mut child, root, true);
        assert_eq!(env_of(&child, "VICTORY_SCRIPTHOOK"), Some(None));
        // On with coop\shvi\shvi_core.dll: ScriptHook VI from the package's coop folder.
        fs::create_dir_all(root.join(COOP_DIR).join("shvi")).unwrap();
        fs::write(root.join(COOP_DIR).join("shvi").join("shvi_core.dll"), b"core").unwrap();
        let mut child = Command::new("vodka.exe");
        coop_env(&mut child, root, true);
        assert_eq!(env_of(&child, "VICTORY_SCRIPTHOOK").flatten().as_deref(), Some("1"));
        assert_eq!(
            env_of(&child, "VICTORY_SCRIPTHOOK_DIR").flatten(),
            Some(root.join(COOP_DIR).to_string_lossy().into_owned())
        );
    }

    #[test]
    fn coop_note_says_the_shared_keys() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut launch = config::LaunchOptions::default();
        assert!(!launch.coop, "the co-op is off by default");
        assert_eq!(coop_note(root, &launch), None);
        launch.coop = true;
        assert!(coop_note(root, &launch).unwrap().contains("ainda não foi baixado"));
        fs::create_dir_all(root.join(COOP_DIR).join("shvi")).unwrap();
        fs::write(root.join(COOP_DIR).join("shvi").join("shvi_core.dll"), b"core").unwrap();
        assert!(coop_note(root, &launch).unwrap().contains("P2"));
        launch.kerosene = true;
        launch.lafy_music = true;
        launch.true_keys = true;
        let note = coop_note(root, &launch).unwrap();
        assert!(note.contains("TrueKeys") && note.contains("LB + seta"), "{note}");
        assert!(!note.contains("Kerosene"), "2.1.0's menu is LB + d-pad left, not Kerosene's RB: {note}");
        assert!(!note.contains("Lafy"), "Lafy Music has no F8 any more: {note}");
    }

    /// Not a test of a rule: the start of the game and the mods' reset run on a copy of a real package
    /// (`SHEREX_PACKAGE_COPY`), to see what is left in its folders. `cargo test -- --ignored package_copy --nocapture`.
    #[test]
    #[ignore = "needs SHEREX_PACKAGE_COPY, a copy of a package's folder"]
    fn package_copy_start_and_reset() {
        let root = std::path::PathBuf::from(std::env::var("SHEREX_PACKAGE_COPY").expect("SHEREX_PACKAGE_COPY"));
        let lafy = std::env::var("SHEREX_PACKAGE_LAFY").is_ok_and(|v| v == "1");
        println!("settled: {:?}", crate::mods::settle(&root));
        println!("vise: {:?}", sync_lafy(&root, lafy));
        println!("kerosene: {:?}", sync_kerosene_with(&root, true, false));
        for item in crate::mods::list(&root).unwrap().items {
            println!("{} {}{}", if item.enabled { "ON " } else { "off" }, item.name, if item.managed { " (launcher)" } else { "" });
        }
        let report = crate::modclean::reset(&root, "ensaio").unwrap();
        println!("reset: {} removed, {} failed {:?}, copy {:?}", report.removed.len(), report.failed.len(), report.failed, report.copy);
        println!("still written: {:?}", crate::mods::written_since(&root));
    }

    #[test]
    fn kerosene_goes_in_and_out_and_a_hand_install_stays() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let src = root.join(KEROSENE_DIR);
        fs::create_dir_all(src.join("bin")).unwrap();
        fs::create_dir_all(src.join("mods").join("Kerosene")).unwrap();
        fs::write(src.join("bin").join("xinput1_4.dll"), b"kerosene loader").unwrap();
        fs::write(src.join("mods").join("Kerosene.asi"), b"asi").unwrap();
        fs::write(src.join("mods").join("ViceHook.dll"), b"hook").unwrap();
        fs::write(src.join("mods").join("Kerosene").join("peds.txt"), b"peds").unwrap();
        // Off with nothing there: nothing happens.
        assert_eq!(sync_kerosene(root, false), None);
        // Another mod's loader: moved aside, then ours goes in.
        fs::write(root.join("xinput1_4.dll"), b"other mod").unwrap();
        assert!(sync_kerosene(root, true).is_some());
        assert_eq!(fs::read(root.join("xinput1_4.dll")).unwrap(), b"kerosene loader");
        assert_eq!(fs::read(root.join("kerosene-backup").join("xinput1_4.dll")).unwrap(), b"other mod");
        assert!(root.join("mods").join("Kerosene").join("peds.txt").is_file());
        // On again: already there.
        assert_eq!(sync_kerosene(root, true), None);
        // Off: what the launcher put there goes.
        assert!(sync_kerosene(root, false).is_some());
        assert!(!root.join("xinput1_4.dll").exists());
        assert!(!root.join("mods").join("Kerosene.asi").exists());
        // A Kerosene put there by hand (no mark) stays when the option is off.
        fs::write(root.join("xinput1_4.dll"), b"kerosene loader").unwrap();
        fs::write(root.join("mods").join("Kerosene.asi"), b"asi").unwrap();
        assert_eq!(sync_kerosene(root, false), None);
        assert!(root.join("xinput1_4.dll").is_file());
    }

    #[test]
    fn vise_comes_for_its_mods_without_the_radio_and_replaces_the_old_one() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let l = root.join(LAFY_DIR);
        for f in VISE_FILES {
            let at = l.join(f);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, f.as_bytes()).unwrap();
        }
        fs::write(l.join(LAFY_RADIO), b"lafy radio").unwrap();
        // The libraries of the scripts: VISE 0.5.0's there already, and one a mod brought.
        for (dir, name, text) in [(&l, "ui_kit.luau", "0.9.1"), (&l, "menu_bridge.luau", "0.9.1"), (&root.to_owned(), "ui_kit.luau", "0.5.0"), (&root.to_owned(), "drug_map.luau", "mod")] {
            fs::create_dir_all(dir.join("scripts\\lib")).unwrap();
            fs::write(dir.join("scripts\\lib").join(name), text).unwrap();
        }
        // What Lafy Music 1.3.4 and the Moon's VISE 0.5.0 left: the radio as vise-luau.asi, plugins that
        // refused the old core, VISE's ViceHook bridge at the root beside Kerosene's in mods.
        fs::create_dir_all(root.join("plugins")).unwrap();
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::write(root.join("plugins").join("vise-luau.asi"), b"old lafy radio").unwrap();
        fs::write(root.join("plugins").join("vise-mnk.asi"), b"mnk 0.5").unwrap();
        fs::write(root.join("ViceHook.dll"), b"vise 0.5 bridge").unwrap();
        fs::write(root.join("mods").join("ViceHook.dll"), b"kerosene vicehook").unwrap();
        fs::write(root.join("plugins").join("vise-menu-settings.json"), br#"{"version":1,"ui":{"toggle_vk":115,"gamepad_combo":0,"language":"en"}}"#).unwrap();
        fs::write(root.join(LAFY_MARK), b"mark").unwrap();
        // VISE for a mod, Lafy off: VISE's files, no radio.
        assert!(sync_vise(root, false, true).is_some());
        assert_eq!(fs::read(root.join("plugins").join("vise-luau.asi")).unwrap(), b"plugins\\vise-luau.asi");
        assert!(!root.join(LAFY_RADIO).exists());
        assert!(root.join("plugins").join(".disabled").join("vise-mnk.asi").is_file() && !root.join("plugins").join("vise-mnk.asi").exists());
        assert!(!root.join("ViceHook.dll").exists() && root.join("lafy-backup").join("ViceHook.dll").is_file());
        assert_eq!(fs::read(root.join("mods").join("ViceHook.dll")).unwrap(), b"kerosene vicehook");
        let menu = fs::read_to_string(root.join("plugins").join("vise-menu-settings.json")).unwrap();
        assert!(menu.contains("116") && menu.contains("pt-BR"), "{menu}");
        assert!(sync_vise(root, false, true).is_none(), "nothing left to do");
        let lib = |name: &str| fs::read_to_string(root.join("scripts\\lib").join(name)).unwrap_or_default();
        assert_eq!((lib("ui_kit.luau"), lib("menu_bridge.luau"), lib("drug_map.luau")), ("0.9.1".into(), "0.9.1".into(), "mod".into()));
        // One a mod changes after that stays; one that goes missing comes back.
        fs::write(root.join("scripts\\lib\\ui_kit.luau"), "0.9.5").unwrap();
        fs::remove_file(root.join("scripts\\lib\\menu_bridge.luau")).unwrap();
        assert!(sync_vise(root, false, true).is_some());
        assert_eq!((lib("ui_kit.luau"), lib("menu_bridge.luau")), ("0.9.5".into(), "0.9.1".into()));
        // The radio comes with Lafy on, and goes with it while a mod still needs VISE.
        assert!(sync_vise(root, true, true).is_some());
        assert_eq!(fs::read(root.join(LAFY_RADIO)).unwrap(), b"lafy radio");
        assert!(sync_vise(root, false, true).is_some());
        assert!(!root.join(LAFY_RADIO).exists() && root.join("vise_core.dll").is_file());
        // A menu key the player chose stays.
        fs::write(root.join("plugins").join("vise-menu-settings.json"), br#"{"version":1,"ui":{"toggle_vk":120,"gamepad_combo":0,"language":"en"}}"#).unwrap();
        vise_menu_keys(root);
        assert!(fs::read_to_string(root.join("plugins").join("vise-menu-settings.json")).unwrap().contains("120"));
    }

    #[test]
    fn vise_ini_is_raised_for_the_mods_and_never_lowered() {
        let fixed = vise_ini_fixed("[vise]\r\ntick_hz = 60\r\n;enable_overlay = false\r\nmax_scripts = 16\r\n");
        assert!(fixed.contains("enable_overlay = true") && fixed.contains("max_scripts = 128"), "{fixed}");
        assert!(fixed.contains("max_source_bytes = 262144") && fixed.contains("tick_hz = 60") && fixed.contains("\r\n"));
        let kept = vise_ini_fixed("[vise]\nenable_overlay = on\nmax_scripts = 500\nmax_source_bytes = 262144\n");
        assert_eq!(kept, "[vise]\nenable_overlay = on\nmax_scripts = 500\nmax_source_bytes = 262144\n");
        assert!(vise_ini_fixed("").starts_with("[vise]"));
    }

    #[test]
    fn lafy_takes_the_loader_and_kerosene_goes_by_the_engine() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let k = root.join(KEROSENE_DIR);
        fs::create_dir_all(k.join("bin")).unwrap();
        fs::create_dir_all(k.join("mods")).unwrap();
        fs::write(k.join("bin").join("xinput1_4.dll"), b"kerosene loader").unwrap();
        fs::write(k.join("mods").join("Kerosene.asi"), b"asi").unwrap();
        fs::write(k.join("mods").join("ViceHook.dll"), b"hook").unwrap();
        let l = root.join(LAFY_DIR);
        fs::create_dir_all(l.join("plugins").join("lafy-custom-radio")).unwrap();
        for f in VISE_FILES {
            let at = l.join(f);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, f.as_bytes()).unwrap();
        }
        fs::write(l.join("xinput1_4.dll"), b"vise loader").unwrap();
        fs::write(l.join(LAFY_RADIO), b"lafy radio").unwrap();
        fs::write(l.join("plugins").join("lafy-custom-radio").join("radio.ini"), b"spotify=1").unwrap();
        // Kerosene alone: its loader.
        assert!(sync_lafy(root, false).is_none());
        assert!(sync_kerosene_with(root, true, true).is_some());
        assert_eq!(fs::read(root.join("xinput1_4.dll")).unwrap(), b"kerosene loader");
        // Lafy on: VISE's loader in its place, Kerosene stays in mods without one.
        assert!(sync_lafy(root, true).is_some());
        assert!(sync_kerosene_with(root, true, false).is_none());
        assert_eq!(fs::read(root.join("xinput1_4.dll")).unwrap(), b"vise loader");
        assert!(root.join("mods").join("Kerosene.asi").is_file());
        assert!(root.join("vise_core.dll").is_file() && root.join("plugins").join("vise-luau.asi").is_file());
        assert_eq!(fs::read(root.join(LAFY_RADIO)).unwrap(), b"lafy radio");
        assert!(!root.join("kerosene-backup").exists() && !root.join("lafy-backup").exists());
        let ini = fs::read_to_string(root.join("vise.ini")).unwrap();
        assert!(ini.contains("enable_overlay = true") && ini.contains("max_scripts = 128") && ini.contains("max_source_bytes = 262144"));
        // The player's radio settings are never written over.
        fs::write(root.join("plugins").join("lafy-custom-radio").join("radio.ini"), b"spotify=0").unwrap();
        assert!(sync_lafy(root, true).is_none());
        assert_eq!(fs::read(root.join("plugins").join("lafy-custom-radio").join("radio.ini")).unwrap(), b"spotify=0");
        // Lafy off: VISE goes, the radio's files stay, Kerosene gets its loader back.
        assert!(sync_lafy(root, false).is_some());
        assert!(!root.join("vise_core.dll").exists() && !root.join("plugins").join("vise-luau.asi").exists());
        assert!(!root.join(LAFY_RADIO).exists());
        assert!(root.join("plugins").join("lafy-custom-radio").join("radio.ini").is_file());
        assert!(sync_kerosene_with(root, true, true).is_some());
        assert_eq!(fs::read(root.join("xinput1_4.dll")).unwrap(), b"kerosene loader");
    }

    #[test]
    fn the_menu_takes_the_launchers_language() {
        assert_eq!(menu_lang("pt"), Some("pt"));
        assert_eq!(menu_lang(" pt-BR "), Some("pt"));
        assert_eq!(menu_lang("en"), Some("en"));
        assert_eq!(menu_lang("de"), None);
        assert!(is_managed_larp_env("LARP_MENU_LANG"));
    }

    #[test]
    fn recommended_preset_is_seeded_once_and_never_overwrites_later_f10_edits() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path();
        let launch = config::LaunchOptions::default();

        // First launch: seeds the recommended preset and writes the marker.
        apply_sherex_settings(data, &launch);
        assert!(data.join(PRESET_APPLIED_MARK).is_file());
        let first = crate::settings::load(data).unwrap();
        assert!(first.contains_key("upscaler"), "first launch should seed preset keys");

        // Player later turns off / resets options to `default` (removing them from settings.ini)
        // and customizes another option.
        let edits = crate::settings::Values::from([
            ("depth_of_field".into(), DEFAULT.into()),
            ("frame_generation".into(), "off".into()),
            ("upscaler_mode".into(), "performance".into()),
        ]);
        crate::settings::save(data, &edits).unwrap();

        // Second launch: MUST preserve every player choice, including options reset to `default`.
        apply_sherex_settings(data, &launch);
        let after = crate::settings::load(data).unwrap();
        assert!(!after.contains_key("depth_of_field"), "option reset to default must stay default");
        assert_eq!(after.get("frame_generation").map(String::as_str), Some("off"));
        assert_eq!(after.get("upscaler_mode").map(String::as_str), Some("performance"));
    }

    #[test]
    fn unmanaged_larp_overrides_pass_through() {
        // Sherex AMD: LARP_RT_FAST_TRACE and LARP_NO_MODS are set on every launch (the
        // configuration tested on AMD), so they are the launcher's there ([`SHEREX_LARP_ENV_KEYS`]).
        for key in ["LARP_PIPELINE_WORKERS", "LARP_SL_BUFFERS", "LARP_SLFG_NO_CAMERA", "LARP_SHADER_OPT"] {
            assert!(!is_managed_larp_env(key), "{key} is a user override and must not be cleared");
        }
        // (a managed key matches whatever case the variable was set in)
        assert!(is_managed_larp_env("LARP_RESOLUTION"));
        assert!(is_managed_larp_env("LARP_CACHE_DIR"));
    }
}

/// SHEREXXX 3.0.28: what a launch of the configuration in `SHEREX_DUMP_CONFIG` gives the game (variables and arguments), written
/// to `SHEREX_DUMP_OUT`: to compare two launchers without opening the game. With `SHEREX_DUMP_NEW=<card>` the options are a
/// new install's on that card. `cargo test dump_the_launch -- --ignored`.
#[cfg(test)]
#[test]
#[ignore = "a tool: needs SHEREX_DUMP_CONFIG and SHEREX_DUMP_OUT"]
fn dump_the_launch() {
    let text = std::fs::read_to_string(std::env::var("SHEREX_DUMP_CONFIG").unwrap()).unwrap();
    let mut config: Config = serde_json::from_str(&text).unwrap();
    if let Ok(gpu) = std::env::var("SHEREX_DUMP_NEW") {
        config.launch = crate::presets::first_launch(config::LaunchOptions::default(), crate::hardware::detect().vram(), &gpu);
    }
    let root = runtime_dir(&config.paths.larp_exe).unwrap();
    let child = prepare_command(&config, &root, Kind::Play).unwrap();
    let mut lines: Vec<String> = child
        .get_envs()
        .map(|(k, v)| format!("{}={}", k.to_string_lossy(), v.map_or("(removed)".into(), |v| v.to_string_lossy().into_owned())))
        .collect();
    lines.sort();
    lines.extend(child.get_args().map(|a| format!("arg {}", a.to_string_lossy())));
    std::fs::write(std::env::var("SHEREX_DUMP_OUT").unwrap(), lines.join("\n") + "\n").unwrap();
}
