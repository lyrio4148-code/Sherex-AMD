//! Sherex AMD 1.17: the Lafy Music radio's own settings, read and written by the launcher's Lafy Music
//! page: Local Music's folder, the YouTube links, the source Custom starts on, and the Spotify and
//! YouTube switches. Lafy Music (dukezaummm, from kunaiss's GTA 6 Custom Radio Station) keeps them
//! beside its plugin, in `plugins\lafy-custom-radio\` next to vodka.exe (`plugins\gta6-custom-radio\`
//! up to 1.3.2, moved over by [`migrate`] as the plugin does): `radio.ini`
//! (only the keys below change; every other line and comment stays), `youtube.txt` (one link a
//! line, `Name=link` names one; its `#` lines stay) and `state.ini` (`custom_source`, which the
//! plugin writes itself as the player switches sources).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// The radio's data folder under vodka.exe's folder (Lafy Music 1.3.3 on), and its name before.
const DATA: &str = "plugins\\lafy-custom-radio";
const OLD_DATA: &str = "plugins\\gta6-custom-radio";

/// Sherex AMD 2.0: the data folder of a Lafy Music before 1.3.3 (the player's songs, links and
/// settings) becomes the new one where that is not there yet, as the plugin itself does at its
/// start: the launcher's page reads and writes the new one before the game has run.
pub fn migrate(root: &Path) {
    let (old, new) = (root.join(OLD_DATA), root.join(DATA));
    if old.is_dir() && !new.exists() {
        let _ = fs::rename(&old, &new);
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LafySettings {
    /// The package carries Lafy Music (`lafy\` beside vodka.exe): the option can put it in.
    pub available: bool,
    /// Its data folder is there (it was put in at least once).
    pub installed: bool,
    pub data_dir: String,
    /// Local Music's folder; empty: `music\` in the data folder ([`LafySettings::default_music_dir`]).
    pub music_dir: String,
    pub default_music_dir: String,
    /// The YouTube links, one a line (`Name=link` or a link).
    pub links: String,
    /// The source Custom starts on: empty (the last one played), `Local Music`, `Spotify`, or a
    /// named link's name.
    pub start: String,
    pub spotify: bool,
    pub spotify_launch: bool,
    pub youtube_auto_download: bool,
    /// The sound (Sherex): the volume 0..100, the extra volume and the equalizer in dB, the paredão
    /// (0..10, in the car; `paredao_always`: also on the portable speakers), how loud (0..100) and how
    /// far (metres) the open trunk lets the sound out for the street, the remote control and whether
    /// the button names follow what you play with (`auto`) or stay `keyboard` / `controller`. The
    /// remote changes the first ones in the game too: the plugin writes them back to `radio.ini`.
    pub volume: i32,
    pub boost: i32,
    pub eq_bass: i32,
    pub eq_mid: i32,
    pub eq_treble: i32,
    pub paredao: i32,
    pub paredao_always: bool,
    pub street_volume: i32,
    pub street_range: i32,
    /// How much the paredão is felt (0..10) and what shakes with it.
    pub shake: i32,
    pub shake_car: bool,
    pub shake_camera: bool,
    pub shake_pad: bool,
    /// How much the bass blows the hair near the car (0..20), whether the scene's wind takes part, and
    /// how much it pulls the clothes (0..20).
    pub wind: i32,
    pub wind_scene: bool,
    pub wind_clothes: i32,
    /// How much the place you are in echoes the car's sound (0..10).
    pub echo: i32,
    /// The neighbours call the police: 0 never, 1 patient .. 3 short of patience.
    pub police: i32,
    /// People in the street who like the sound come and dance: 0 nobody .. 3 many.
    pub crowd: i32,
    /// The speakers in the open trunk: 0 none, 1 what fits, 2..13 one model; and whether they are turned around.
    pub speaker_box: i32,
    pub speaker_turn: bool,
    pub remote: bool,
    pub key_icons: String,
    /// The keys, by their names in `radio.ini` ([`KEYS`]); empty: none.
    pub keys: BTreeMap<String, String>,
}

/// The keys the launcher shows, and what each one is when nobody chose. Up to 146 they were others, which
/// many keyboards don't have; the plugin (`renew_ini_keys`) and [`keys_of`] change those the same way.
const KEYS: [(&str, &str); 16] = [
    ("key_remote", "Y"),
    ("key_windows", "\\"),
    ("key_trunk", "DELETE"),
    ("key_pause", ";"),
    ("key_prev_track", "["),
    ("key_next_track", "]"),
    ("key_vol_down", "-"),
    ("key_vol_up", "="),
    ("key_next_source", "/"),
    ("key_prev_source", ""),
    ("key_card_up", "I"),
    ("key_card_down", "K"),
    ("key_card_prev", "J"),
    ("key_card_next", "L"),
    ("key_card_pause", "U"),
    ("key_card_radio", "O"),
];
const RENEWED: [(&str, &str); 7] = [
    ("key_pause", "PAUSE"),
    ("key_next_track", "END"),
    ("key_prev_track", "HOME"),
    ("key_vol_up", "]"),
    ("key_vol_down", "["),
    ("key_next_source", "PGDN"),
    ("key_prev_source", "PGUP"),
];

fn default_key(key: &str) -> &'static str {
    KEYS.iter().find(|(k, _)| *k == key).map_or("", |(_, v)| v)
}

/// The keys an ini holds. One from before they could be chosen (no `keys_v`) gives the new defaults in the
/// place of the old ones nobody changed.
fn keys_of(ini: &str) -> BTreeMap<String, String> {
    let old = ini_get(ini, "keys_v").is_none();
    KEYS.iter()
        .map(|(key, default)| {
            let value = ini_get(ini, key).unwrap_or_else(|| (*default).to_owned());
            let untouched = old && RENEWED.iter().any(|(k, was)| k == key && value.eq_ignore_ascii_case(was));
            ((*key).to_owned(), if untouched { (*default).to_owned() } else { value })
        })
        .collect()
}

/// A key as `radio.ini` takes it: one letter, digit or sign, a name, or `0x` and its number. Nothing that
/// would break the file's line.
fn key_ok(value: &str) -> bool {
    value.len() <= 10 && value.chars().all(|c| c.is_ascii_graphic()) && (value.len() < 2 || value.chars().all(|c| c.is_ascii_alphanumeric()))
}

fn data_dir(root: &Path) -> PathBuf {
    migrate(root);
    root.join(DATA)
}

/// The value of `key` in an ini text (`key=value`, case ignored, `;` lines skipped), if set.
fn ini_get(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let line = line.trim();
        if line.starts_with(';') || line.starts_with('#') {
            return None;
        }
        let (k, v) = line.split_once('=')?;
        k.trim().eq_ignore_ascii_case(key).then(|| v.trim().trim_matches('"').to_owned())
    })
}

/// `text` with `key` set to `value`: its line replaced in place, or one added at the end.
fn ini_set(text: &str, key: &str, value: &str) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut found = false;
    let mut out: Vec<String> = text
        .lines()
        .map(|line| {
            let t = line.trim();
            let hit = !t.starts_with(';')
                && !t.starts_with('#')
                && t.split_once('=').is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key));
            if hit && !found {
                found = true;
                format!("{key}={value}")
            } else {
                line.to_owned()
            }
        })
        .collect();
    if !found {
        out.push(format!("{key}={value}"));
    }
    let mut joined = out.join(newline);
    joined.push_str(newline);
    joined
}

fn flag(text: &str, key: &str, default: bool) -> bool {
    ini_get(text, key).map_or(default, |v| v.trim() != "0")
}

/// A number of the ini within `low..=high`, or `default` where it isn't one.
fn number(text: &str, key: &str, default: i32, low: i32, high: i32) -> i32 {
    let read = ini_get(text, key).and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite());
    read.map_or(default, |v| v.round() as i32).clamp(low, high)
}

fn icons_of(value: &str) -> &'static str {
    match value.trim().to_ascii_lowercase().as_str() {
        "keyboard" => "keyboard",
        "controller" => "controller",
        _ => "auto",
    }
}

/// The links of a `youtube.txt` (its lines that are neither empty nor `#`).
fn links_of(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A `youtube.txt` with the `#` lines of `old` (its explanation) and `links`, one a line.
fn youtube_text(old: &str, links: &str) -> String {
    let mut out: Vec<String> = old.lines().filter(|l| l.trim_start().starts_with('#')).map(str::to_owned).collect();
    if out.is_empty() {
        out.push("# YouTube / YouTube Music links, one a line (a playlist, an album or a video). Name=link names one.".into());
    }
    out.push(String::new());
    out.extend(links.lines().map(str::trim).filter(|l| !l.is_empty()).map(clean_link));
    out.join("\r\n") + "\r\n"
}

/// A YouTube link as the Lafy's yt-dlp reads it whole. A song opened from a playlist
/// (`watch?v=…&list=…`, what the browser's address bar gives) becomes the playlist's own link, and
/// what got stuck to the end of the playlist's id goes: on 12/12 a `…aQ9~` made yt-dlp find "1
/// song(s)" and the radio played that one song over and over. A mix (`list=RD…`) is no real
/// playlist and stays as it is, as does any line that is not a YouTube link with a `list=`.
fn clean_link(line: &str) -> String {
    let line = line.trim();
    // `Name=https://…`: a name is what comes before the first `=`, when a link follows it.
    let (name, url) = match line.find('=') {
        Some(i) if !line[..i].contains("://") && line[i + 1..].trim_start().starts_with("http") => {
            (Some(line[..i].trim()), line[i + 1..].trim())
        }
        _ => (None, line),
    };
    let lower = url.to_ascii_lowercase();
    if !(lower.contains("youtube.com/") || lower.contains("youtu.be/")) {
        return line.to_owned();
    }
    let Some(query) = url.split_once('?').map(|(_, q)| q) else {
        return line.to_owned();
    };
    let Some(raw) = query.split(['&', '#']).find_map(|p| p.strip_prefix("list=")) else {
        return line.to_owned();
    };
    let id: String = raw.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
    if id.is_empty() || id.starts_with("RD") {
        return line.to_owned();
    }
    let host = if lower.contains("music.youtube.com/") { "music.youtube.com" } else { "www.youtube.com" };
    let link = format!("https://{host}/playlist?list={id}");
    match name {
        Some(n) => format!("{n}={link}"),
        None => link,
    }
}

pub fn load(root: &Path) -> Result<LafySettings> {
    let dir = data_dir(root);
    let ini = fs::read_to_string(dir.join("radio.ini")).unwrap_or_default();
    let youtube = fs::read_to_string(dir.join("youtube.txt")).unwrap_or_default();
    let state = fs::read_to_string(dir.join("state.ini")).unwrap_or_default();
    Ok(LafySettings {
        available: root.join("lafy").join(DATA).is_dir(),
        installed: dir.join("radio.ini").is_file(),
        data_dir: dir.display().to_string(),
        music_dir: ini_get(&ini, "music_dir").unwrap_or_default(),
        default_music_dir: dir.join("music").display().to_string(),
        links: links_of(&youtube),
        start: ini_get(&state, "custom_source").unwrap_or_default(),
        spotify: flag(&ini, "spotify", true),
        spotify_launch: flag(&ini, "spotify_launch", true),
        youtube_auto_download: flag(&ini, "youtube_auto_download", true),
        volume: number(&ini, "volume", 90, 0, 100),
        boost: number(&ini, "music_boost", 6, 0, 15),
        eq_bass: number(&ini, "eq_bass", 0, -12, 12),
        eq_mid: number(&ini, "eq_mid", 0, -12, 12),
        eq_treble: number(&ini, "eq_treble", 0, -12, 12),
        paredao: number(&ini, "paredao", 7, 0, 10),
        paredao_always: flag(&ini, "paredao_always", false),
        street_volume: number(&ini, "street_volume", 65, 0, 100),
        street_range: number(&ini, "street_range", 120, 20, 300),
        shake: number(&ini, "shake", 6, 0, 10),
        shake_car: flag(&ini, "shake_car", true),
        shake_camera: flag(&ini, "shake_camera", true),
        shake_pad: flag(&ini, "shake_pad", true),
        wind: number(&ini, "wind", 8, 0, 20),
        wind_scene: flag(&ini, "wind_scene", true),
        wind_clothes: number(&ini, "wind_clothes", 10, 0, 20),
        echo: number(&ini, "echo", 6, 0, 10),
        police: number(&ini, "police", 2, 0, 3),
        crowd: number(&ini, "crowd", 2, 0, 3),
        speaker_box: number(&ini, "speaker_box", 1, 0, 13),
        speaker_turn: flag(&ini, "speaker_turn", false),
        remote: flag(&ini, "remote", true),
        key_icons: icons_of(&ini_get(&ini, "key_icons").unwrap_or_default()).to_owned(),
        keys: keys_of(&ini),
    })
}

/// Writes `s` into the radio's files, putting the package's defaults in first where the data folder
/// is not there yet; what is there afterwards.
pub fn save(root: &Path, s: &LafySettings) -> Result<LafySettings> {
    let dir = data_dir(root);
    if !dir.join("radio.ini").is_file() {
        let defaults = root.join("lafy").join(DATA);
        anyhow::ensure!(defaults.is_dir(), "esta versão não traz o Lafy Music (falta a pasta lafy ao lado do vodka.exe)");
        crate::process::copy_missing(&defaults, &dir).context("copiar os arquivos do Lafy Music")?;
    }
    let ini_path = dir.join("radio.ini");
    let mut ini = fs::read_to_string(&ini_path).unwrap_or_default();
    ini = ini_set(&ini, "music_dir", s.music_dir.trim());
    ini = ini_set(&ini, "spotify", if s.spotify { "1" } else { "0" });
    ini = ini_set(&ini, "spotify_launch", if s.spotify_launch { "1" } else { "0" });
    ini = ini_set(&ini, "youtube_auto_download", if s.youtube_auto_download { "1" } else { "0" });
    for (key, value, low, high) in [
        ("volume", s.volume, 0, 100),
        ("music_boost", s.boost, 0, 15),
        ("eq_bass", s.eq_bass, -12, 12),
        ("eq_mid", s.eq_mid, -12, 12),
        ("eq_treble", s.eq_treble, -12, 12),
        ("paredao", s.paredao, 0, 10),
        ("street_volume", s.street_volume, 0, 100),
        ("street_range", s.street_range, 20, 300),
        ("shake", s.shake, 0, 10),
        ("wind", s.wind, 0, 20),
        ("wind_clothes", s.wind_clothes, 0, 20),
        ("echo", s.echo, 0, 10),
        ("police", s.police, 0, 3),
        ("crowd", s.crowd, 0, 3),
        ("speaker_box", s.speaker_box, 0, 13),
    ] {
        ini = ini_set(&ini, key, &value.clamp(low, high).to_string());
    }
    ini = ini_set(&ini, "paredao_always", if s.paredao_always { "1" } else { "0" });
    for (key, on) in [
        ("shake_car", s.shake_car),
        ("shake_camera", s.shake_camera),
        ("shake_pad", s.shake_pad),
        ("wind_scene", s.wind_scene),
        ("speaker_turn", s.speaker_turn),
    ] {
        ini = ini_set(&ini, key, if on { "1" } else { "0" });
    }
    ini = ini_set(&ini, "remote", if s.remote { "1" } else { "0" });
    ini = ini_set(&ini, "key_icons", icons_of(&s.key_icons));
    let had = keys_of(&ini);
    for (key, _) in KEYS {
        let chosen = s.keys.get(key).map(|v| v.trim()).filter(|v| key_ok(v));
        let value = chosen.or(had.get(key).map(String::as_str)).unwrap_or(default_key(key)).to_owned();
        ini = ini_set(&ini, key, &value);
    }
    ini = ini_set(&ini, "keys_v", "2");
    fs::write(&ini_path, ini).context("gravar o radio.ini")?;
    let yt_path = dir.join("youtube.txt");
    let old = fs::read_to_string(&yt_path).unwrap_or_default();
    fs::write(&yt_path, youtube_text(&old, &s.links)).context("gravar o youtube.txt")?;
    if !s.start.trim().is_empty() {
        let state_path = dir.join("state.ini");
        let state = fs::read_to_string(&state_path)
            .unwrap_or_else(|_| "; GTA6 Custom Radio state (written by the plugin)\r\n".into());
        fs::write(&state_path, ini_set(&state, "custom_source", s.start.trim())).context("gravar o state.ini")?;
    }
    if !s.music_dir.trim().is_empty() {
        let _ = fs::create_dir_all(s.music_dir.trim());
    }
    load(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_keys_change_in_place_and_comments_stay() {
        let text = "; comment\r\nspotify=1\r\n; music_dir=old comment\r\nvolume=90\r\n";
        let out = ini_set(text, "spotify", "0");
        assert_eq!(out, "; comment\r\nspotify=0\r\n; music_dir=old comment\r\nvolume=90\r\n");
        let out = ini_set(&out, "music_dir", "D:\\Músicas");
        assert!(out.ends_with("volume=90\r\nmusic_dir=D:\\Músicas\r\n"));
        assert_eq!(ini_get(&out, "MUSIC_DIR").as_deref(), Some("D:\\Músicas"));
        assert!(!flag(&out, "spotify", true));
        assert!(flag(&out, "spotify_launch", true));
    }

    #[test]
    fn youtube_links_keep_the_explanation() {
        let old = "# one link a line\n# Name=link\n\nhttps://a\n";
        assert_eq!(links_of(old), "https://a");
        let new = youtube_text(old, "Chill=https://b\n\n https://c ");
        assert_eq!(new, "# one link a line\r\n# Name=link\r\n\r\nChill=https://b\r\nhttps://c\r\n");
        assert_eq!(links_of(&new), "Chill=https://b\nhttps://c");
    }

    #[test]
    fn playlist_links_become_the_playlist() {
        // The link of 12/12: a song opened from a playlist, with a `~` stuck to the playlist's id.
        assert_eq!(
            clean_link("https://www.youtube.com/watch?v=oY0GAfmtWgo&list=PL_xi2HDqqkUk-XPx_XHgwO6W3eUnA2aQ9~"),
            "https://www.youtube.com/playlist?list=PL_xi2HDqqkUk-XPx_XHgwO6W3eUnA2aQ9"
        );
        assert_eq!(
            clean_link(" Funk=https://music.youtube.com/watch?v=a1&list=OLAK5uy_abc-123&si=zz "),
            "Funk=https://music.youtube.com/playlist?list=OLAK5uy_abc-123"
        );
        assert_eq!(clean_link("https://youtu.be/abc?list=PLxyz12345"), "https://www.youtube.com/playlist?list=PLxyz12345");
        assert_eq!(
            clean_link("https://www.youtube.com/playlist?list=PLabc123"),
            "https://www.youtube.com/playlist?list=PLabc123"
        );
        // A mix, a lone video and what is not YouTube stay as they are.
        let mix = "https://www.youtube.com/watch?v=abc&list=RDabc&start_radio=1";
        assert_eq!(clean_link(mix), mix);
        assert_eq!(clean_link("Rock=https://www.youtube.com/watch?v=abc"), "Rock=https://www.youtube.com/watch?v=abc");
        assert_eq!(clean_link("https://example.com/?list=PLx"), "https://example.com/?list=PLx");
        let text = youtube_text("# x\n", "https://www.youtube.com/watch?v=v1&list=PLgood_id~");
        assert_eq!(links_of(&text), "https://www.youtube.com/playlist?list=PLgood_id");
    }

    #[test]
    fn save_puts_the_defaults_in_then_the_choices() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let defaults = root.join("lafy").join(DATA);
        fs::create_dir_all(defaults.join("music")).unwrap();
        fs::write(defaults.join("radio.ini"), "; settings\r\nspotify=1\r\nyoutube_auto_download=1\r\n").unwrap();
        fs::write(defaults.join("youtube.txt"), "# links\r\n").unwrap();
        let before = load(root).unwrap();
        assert!(before.available && !before.installed);
        let mut s = before.clone();
        s.music_dir = root.join("minhas").display().to_string();
        s.links = "Rock=https://x".into();
        s.start = "Local Music".into();
        s.spotify = false;
        s.youtube_auto_download = false;
        assert_eq!((s.volume, s.boost, s.eq_bass, s.paredao), (90, 6, 0, 7));
        assert!(s.remote && !s.paredao_always && s.key_icons == "auto");
        assert_eq!((s.street_volume, s.street_range), (65, 120));
        (s.street_volume, s.street_range) = (80, 999);
        assert_eq!((s.shake, s.shake_car, s.shake_camera, s.shake_pad), (6, true, true, true));
        (s.shake, s.shake_camera) = (12, false);
        assert_eq!((s.wind, s.wind_scene, s.speaker_box, s.speaker_turn), (8, true, 1, false));
        (s.wind, s.wind_scene, s.speaker_box, s.speaker_turn) = (-3, false, 99, true);
        (s.volume, s.eq_bass, s.eq_treble, s.paredao) = (75, 8, -40, 10);
        (s.remote, s.paredao_always) = (false, true);
        s.key_icons = "keyboard".into();
        assert_eq!((s.wind_clothes, s.echo, s.police, s.crowd), (10, 6, 2, 2));
        (s.wind_clothes, s.echo, s.police, s.crowd) = (99, 0, 7, 3);
        assert_eq!(s.keys["key_pause"], ";");
        s.keys.insert("key_pause".into(), "0x13".into());
        s.keys.insert("key_windows".into(), "a\r\nvolume=0".into());
        let after = save(root, &s).unwrap();
        assert!(after.installed);
        assert_eq!(after.music_dir, s.music_dir);
        assert_eq!(after.links, "Rock=https://x");
        assert_eq!(after.start, "Local Music");
        assert!(!after.spotify && !after.youtube_auto_download && after.spotify_launch);
        assert_eq!((after.volume, after.eq_bass, after.eq_treble, after.paredao), (75, 8, -12, 10));
        assert_eq!((after.street_volume, after.street_range), (80, 300));
        assert_eq!((after.shake, after.shake_car, after.shake_camera, after.shake_pad), (10, true, false, true));
        assert_eq!((after.wind, after.wind_scene, after.speaker_box, after.speaker_turn), (0, false, 13, true));
        assert!(!after.remote && after.paredao_always && after.key_icons == "keyboard");
        assert_eq!((after.wind_clothes, after.echo, after.police, after.crowd), (20, 0, 3, 3));
        assert_eq!(after.keys["key_trunk"], "DELETE");
        assert_eq!((after.keys["key_pause"].as_str(), after.keys["key_windows"].as_str()), ("0x13", "\\"));
        assert!(root.join("minhas").is_dir());
        // The package's own files are not touched.
        assert_eq!(fs::read_to_string(defaults.join("youtube.txt")).unwrap(), "# links\r\n");
    }

    #[test]
    fn keys_from_before_become_the_new_ones() {
        // The user's file of 22/12: nobody changed a key. And the signs that look like the file's own marks.
        let old = "key_pause=PAUSE\r\nkey_next_track=END\r\nkey_prev_track=HOME\r\nkey_vol_up=]\r\nkey_vol_down=[\r\nkey_next_source=PGDN\r\nkey_prev_source=PGUP\r\n";
        let k = keys_of(old);
        let of = |n: &str| k[n].as_str();
        assert_eq!((of("key_pause"), of("key_next_track"), of("key_prev_track")), (";", "]", "["));
        assert_eq!((of("key_vol_up"), of("key_vol_down"), of("key_next_source"), of("key_prev_source")), ("=", "-", "/", ""));
        let mine = keys_of("key_pause=P\r\nkey_vol_up=]\r\n");
        assert_eq!((mine["key_pause"].as_str(), mine["key_vol_up"].as_str()), ("P", "="));
        // Once renewed, an old name is a choice.
        let chosen = keys_of("keys_v=2\r\nkey_pause=PAUSE\r\nkey_vol_up==\r\nkey_next_source=;\r\n");
        assert_eq!((chosen["key_pause"].as_str(), chosen["key_vol_up"].as_str(), chosen["key_next_source"].as_str()), ("PAUSE", "=", ";"));
        let back = ini_set("key_vol_up==\r\n", "key_vol_up", ";");
        assert_eq!((back.as_str(), ini_get(&back, "key_vol_up").as_deref()), ("key_vol_up=;\r\n", Some(";")));
        assert!(key_ok("") && key_ok("=") && key_ok("0xBA") && !key_ok("a b") && !key_ok("==") && !key_ok("á"));
    }
}
