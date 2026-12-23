//! SHEREXXX: the launcher's Appearance page, worn by F9 and F10. On top of the theme the launcher sends the colours that
//! move (`sherex/launcher/src/cores.ts`: the same list, the same beat, the same sliding), the glow at the corners and
//! the shape of the corners. A [`Look`] is what was sent; a [`Paint`] is what it gives at one instant.
//!
//! The colours cross the panel from the top left to the bottom right as one wave: the accent is at one end and the
//! colour that comes after it at the other, as the launcher has it. Everything that carries the accent takes its
//! colour from that wave, by where it is.

use crate::theme::{Rgb, Theme};

/// Samples of the wave across the panel.
const WAVE: usize = 256;
/// Samples of the loop for each of its colours.
const FINE: usize = 128;
/// Two colours never swap more than three times a second (`beatOf` in cores.ts): faster flashes can be dangerous for
/// who has epilepsy. Kept here too, whatever the file says.
const BEAT_MIN: f32 = 0.34;

#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub theme: Theme,
    /// Once around the colours, [`FINE`] samples each. Empty: the accent stays still.
    turn: Vec<Rgb>,
    colours: Vec<Rgb>,
    /// Seconds on each colour, and how much of them stands still on it.
    beat: f32,
    hold: f32,
    /// The accent's share at the heart of a corner's glow.
    glow: f32,
    square: bool,
    /// The launcher sent a look: without one the panels are drawn as VODKA draws them.
    dressed: bool,
}

/// A [`Look`] at one instant, for one opacity.
#[derive(Debug, Clone, PartialEq)]
pub struct Paint {
    pub theme: Theme,
    /// The accent from the top left to the bottom right; empty while it stands still.
    pub(crate) wave: Vec<Rgb>,
    pub(crate) glow: f32,
    pub(crate) radius: f32,
    pub(crate) dressed: bool,
    /// The colours the accent goes through, for what must stay apart from all of them.
    pub(crate) colours: Vec<Rgb>,
}

impl Paint {
    /// The theme alone, as the panels were before the launcher sent a look.
    pub fn plain(theme: Theme) -> Self {
        Self { theme, wave: Vec::new(), glow: 0.0, radius: 10.0, dressed: false, colours: vec![theme.accent] }
    }

    /// The accent at the top left and at the bottom right.
    pub(crate) fn ends(&self) -> (Rgb, Rgb) {
        (self.wave.first().copied().unwrap_or(self.theme.accent), self.wave.last().copied().unwrap_or(self.theme.accent))
    }
}

/// The text of a `;`-separated look after its last `;file=`: the file the launcher keeps up to date while the game
/// runs. It ends the text, so that a folder's name may hold a `;`.
pub fn split_file(spec: &str) -> (&str, Option<&str>) {
    match spec.split_once(";file=") {
        Some((spec, file)) if !file.trim().is_empty() => (spec, Some(file.trim())),
        Some((spec, _)) => (spec, None),
        None => (spec, None),
    }
}

impl Look {
    /// `ember;accent=#f97316;move=#ff3b3b,#ffb020;beat=1.6;hold=0.3;glow=soft;corners=round`, on one line or several.
    /// What is unknown or malformed is skipped, as [`Theme::parse`] does.
    pub fn parse(spec: &str) -> Self {
        let spec = spec.replace(['\r', '\n'], ";");
        let mut look = Self {
            theme: Theme::parse(&spec), turn: Vec::new(), colours: Vec::new(), beat: 2.0, hold: 0.0,
            glow: 0.0, square: false, dressed: false,
        };
        for (key, value) in spec.split(';').filter_map(|part| part.split_once('=')) {
            let value = value.trim();
            let number = || value.parse::<f32>().ok().filter(|n| n.is_finite());
            match key.trim().to_ascii_lowercase().as_str() {
                "move" => look.colours = value.split(',').filter_map(|c| Rgb::parse(c.trim())).take(12).collect(),
                "beat" => look.beat = number().unwrap_or(look.beat).clamp(BEAT_MIN, 60.0),
                "hold" => look.hold = number().unwrap_or(look.hold).clamp(0.0, 0.9),
                "glow" => {
                    // `--glow` in sherexxx.css.
                    let strength = match value {
                        "strong" => 0.30,
                        "soft" => 0.15,
                        "off" => 0.0,
                        _ => continue,
                    };
                    (look.glow, look.dressed) = (strength, true);
                }
                "corners" => look.square = value == "square",
                _ => {}
            }
        }
        if look.dressed && look.colours.len() >= 2 {
            let labs: Vec<_> = look.colours.iter().map(|&c| to_lab(c)).collect();
            look.turn = (0..labs.len() * FINE).map(|i| colour_at(&labs, i as f32 / FINE as f32, look.hold)).collect();
        } else {
            look.colours = vec![look.theme.accent];
        }
        look
    }

    /// The colours go round: the panel has to be drawn again as time passes.
    pub fn moves(&self) -> bool {
        !self.turn.is_empty()
    }

    /// The look `seconds` after any fixed moment, for panels at `opacity` percent.
    pub fn paint(&self, seconds: f64, opacity: u32) -> Paint {
        let mut theme = self.theme;
        let mut wave = Vec::new();
        if self.moves() {
            let count = self.colours.len() as f64;
            let turn = (seconds / f64::from(self.beat)).rem_euclid(count) as f32;
            // One colour across the panel, as the launcher's two corners; two of the longer loops.
            let across = (self.colours.len() as f32 / 3.0).clamp(1.0, 2.0);
            wave = (0..WAVE).map(|i| self.at(turn + across * i as f32 / (WAVE - 1) as f32)).collect();
            theme.accent = wave[0];
            theme.on_accent = theme.on_accent.readable_on(theme.accent);
        }
        Paint {
            theme: theme.for_opacity(opacity),
            wave,
            glow: self.glow,
            radius: if self.square { 3.0 } else { 10.0 },
            dressed: self.dressed,
            colours: self.colours.clone(),
        }
    }

    fn at(&self, turn: f32) -> Rgb {
        self.turn[(turn * FINE as f32) as usize % self.turn.len()]
    }
}

type Lab = [f32; 3];

/// Oklab, as `toLab` in cores.ts: the colours slide through the eye's own scale, with no muddy middle.
fn to_lab(colour: Rgb) -> Lab {
    let [r, g, b] = colour.0.map(|v| {
        let c = f32::from(v) / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    });
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

fn to_rgb([lightness, a, b]: Lab) -> Rgb {
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let linear = [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ];
    Rgb(linear.map(|c| {
        let v = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    }))
}

/// `colourAt` in cores.ts: 1 is one colour ahead, `hold` the share of each colour that stands still.
fn colour_at(labs: &[Lab], turn: f32, hold: f32) -> Rgb {
    let i = turn as usize % labs.len();
    let raw = ((turn.fract() - hold) / (1.0 - hold)).max(0.0);
    let k = raw * raw * (3.0 - 2.0 * raw);
    let (a, b) = (labs[i], labs[(i + 1) % labs.len()]);
    to_rgb(std::array::from_fn(|n| a[n] + (b[n] - a[n]) * k))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RGB: &str = "ember;accent=#22d3ee\nmove=#ff3b3b,#ffb020,#4ade40,#22d3ee,#5b7bff,#e04bff;beat=1.6;hold=0;glow=strong";

    #[test]
    fn a_theme_alone_leaves_f9_as_it_was() {
        for spec in ["", "ember", "paper;accent=#123456", "ember;move=#ff0000,#00ff00", "ember;glow=loud"] {
            let look = Look::parse(spec);
            assert!(!look.moves(), "{spec}");
            assert_eq!(look.paint(3.0, 80), Paint::plain(Theme::parse(spec).for_opacity(80)), "{spec}");
        }
    }

    #[test]
    fn the_file_is_the_rest_of_the_text_and_old_engines_read_the_theme_past_it() {
        let spec = r"zinc;accent=#abcdef;file=C:\Jogos;GTA 6\data\overlay-look.txt";
        let (theme, file) = split_file(spec);
        assert_eq!((theme, file), ("zinc;accent=#abcdef", Some(r"C:\Jogos;GTA 6\data\overlay-look.txt")));
        assert_eq!(Theme::parse(spec), Theme::parse(theme));
        assert_eq!(split_file("ember"), ("ember", None));
        assert_eq!(split_file("ember;file="), ("ember", None));
        // The engines before this one get the same text in the same variable.
        assert_eq!(Theme::parse(RGB.replace('\n', ";").as_str()), Theme::parse("ember;accent=#22d3ee"));
    }

    #[test]
    fn colours_come_home_and_match_the_launchers_own_arithmetic() {
        let look = Look::parse(RGB);
        assert!(look.moves());
        // Whole beats stand on the listed colours, and the loop closes.
        for (i, &colour) in look.colours.iter().enumerate() {
            let near = |a: Rgb| a.0.iter().zip(colour.0).all(|(a, b)| a.abs_diff(b) <= 1);
            assert!(near(look.paint(1.6 * i as f64 + 0.001, 100).theme.accent), "{i}");
            assert!(near(look.paint(1.6 * (i + 6) as f64 + 0.001, 100).theme.accent), "{i}, once around");
        }
        // What `colourAt(colours, turn, hold)` of cores.ts answers, run in the launcher's page.
        for (colours, hold, turn, launcher) in [
            ("#ff3b3b,#ffb020,#4ade40,#22d3ee,#5b7bff,#e04bff", 0.0, 0.25, 0xff5439),
            ("#ff3b3b,#ffb020,#4ade40,#22d3ee,#5b7bff,#e04bff", 0.0, 1.5, 0xbcca33),
            ("#ff3b3b,#ffb020,#4ade40,#22d3ee,#5b7bff,#e04bff", 0.0, 2.75, 0x25d6d8),
            ("#ff3b3b,#ffb020,#4ade40,#22d3ee,#5b7bff,#e04bff", 0.0, 5.9, 0xfe3d44),
            ("#ff2b3d,#2f6bff", 0.6, 0.5, 0xff2b3d),
            ("#ff2b3d,#2f6bff", 0.6, 0.7, 0xe54d66),
            ("#ff2b3d,#2f6bff", 0.6, 0.8, 0xa86aa9),
            ("#ff2b3d,#2f6bff", 0.6, 1.75, 0x846fc9),
            ("#ffb347,#ff7a3d,#ff4f7b,#a05cff", 0.1, 3.6, 0xd399ab),
            ("#ff3d9a,#ffd60a,#22d36b,#25a8ff,#ff6a1f", 0.7, 2.9, 0x15b6de),
            ("#ff3d9a,#ffd60a,#22d36b,#25a8ff,#ff6a1f", 0.7, 4.95, 0xff4294),
            ("#8b5cf6,#59f2a7,#6d5bff", 0.1, 2.5, 0x7a5cfb),
        ] {
            let labs: Vec<_> = colours.split(',').map(|c| to_lab(Rgb::parse(c).unwrap())).collect();
            let (here, there) = (colour_at(&labs, turn, hold), Rgb::hex(launcher));
            let apart = here.0.iter().zip(there.0).map(|(a, b)| a.abs_diff(b)).max().unwrap();
            assert!(apart <= 1, "{colours} at {turn}: {here:?}, the launcher {there:?}");
        }
    }

    #[test]
    fn hostile_numbers_never_flash_faster_than_three_times_a_second() {
        for beat in ["0", "-1", "NaN", "0.0001", "inf", "x"] {
            let look = Look::parse(&format!("ember;move=#ff0000,#0000ff;hold=7;glow=soft;beat={beat}"));
            assert!(look.beat >= BEAT_MIN, "{beat}");
            assert!(look.hold <= 0.9);
            let paint = look.paint(1e9, 40);
            assert_eq!(paint.wave.len(), WAVE);
        }
    }

    #[test]
    fn text_on_the_accent_stays_legible_all_the_way_round() {
        let look = Look::parse(RGB);
        for step in 0..200 {
            let theme = look.paint(f64::from(step) * 0.05, 100).theme;
            assert_eq!(theme.on_accent, theme.on_accent.readable_on(theme.accent));
        }
    }
}
