//! Samplers as the host describes them, from the console's sampler
//! description (`CreateSamplerX`), which names the hardware's sampler
//! fields. (Immediate samplers in shader code come decoded with the
//! translation.)

use windows::Win32::Graphics::Direct3D12::*;

/// The fields both forms share.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fields {
    /// Point 0, bilinear 1, anisotropic point 2, anisotropic bilinear 3.
    mag: u32,
    min: u32,
    /// None 0, point 1, linear 2.
    mip: u32,
    /// Plain 0, minimum 1, maximum 2.
    mode: u32,
    /// Host address modes.
    address: [u32; 3],
    anisotropy: u32,
    /// Host comparison function.
    compare: u32,
    min_lod: f32,
    max_lod: f32,
    bias: f32,
    border: [f32; 4],
}

impl Fields {
    fn host(&self, af: ExtraAf) -> D3D12_SAMPLER_DESC {
        let linear = |f: u32| u32::from(f == 1 || f == 3);
        let aniso = self.mag >= 2 || self.min >= 2;
        // The console compares when the instruction says so, with the
        // sampler's function; the host needs a comparison sampler for that.
        // A sampler given a real test (less ... greater-or-equal) is one;
        // never, always and none are plain samplers.
        const LESS: u32 = 2;
        const GREATER_EQUAL: u32 = 7;
        let compares = (LESS..=GREATER_EQUAL).contains(&self.compare);
        let reduction = match self.mode {
            1 => 2,
            2 => 3,
            _ => u32::from(compares),
        };
        // Restrict the 2x fallback to ordinary trilinear wrapping samplers.
        // Point, depth/shadow, clamped surfaces and reduction filters keep
        // the console sampler. An already anisotropic sampler keeps its level.
        let af2 = af.trilinear >= 2
            && self.mag == 1 && self.min == 1 && self.mip == 2
            && reduction == 0 && self.max_lod > self.min_lod
            && self.address[0] == D3D12_TEXTURE_ADDRESS_MODE_WRAP.0 as u32
            && self.address[1] == D3D12_TEXTURE_ADDRESS_MODE_WRAP.0 as u32;
        // Sherex AMD (teste 112): the floor raises only the samplers that filter plainly, as Clancy 1.9.9's
        // does: not comparison (shadows), minimum or maximum (depth reductions) samplers, and not the
        // console's anisotropic point at 1x, which is a point filter. The teste 110/111 floor raised them
        // all to 16x and the card hung at the world's first frame (0x887A0006), three times.
        let plain_aniso = aniso && reduction == 0 && !(self.mag == 2 && self.min == 2 && self.anisotropy <= 1);
        let filter = if aniso || af2 {
            0x55
        } else {
            linear(self.min) << 4 | linear(self.mag) << 2 | u32::from(self.mip == 2)
        };
        D3D12_SAMPLER_DESC {
            Filter: D3D12_FILTER((reduction << 7 | filter) as i32),
            AddressU: D3D12_TEXTURE_ADDRESS_MODE(self.address[0] as i32),
            AddressV: D3D12_TEXTURE_ADDRESS_MODE(self.address[1] as i32),
            AddressW: D3D12_TEXTURE_ADDRESS_MODE(self.address[2] as i32),
            // Tequila 94e3ef8: leave LARP_MIP_BIAS to the shared host policy.
            MipLODBias: self.bias,
            MaxAnisotropy: if aniso {
                // Sherex AMD: the floor of the title's plain anisotropic samplers (`ExtraAf::floor`).
                if plain_aniso { self.anisotropy.max(af.floor) } else { self.anisotropy }.clamp(1, 16)
            } else if af2 {
                af.trilinear.clamp(2, 16)
            } else {
                1
            },
            ComparisonFunc: D3D12_COMPARISON_FUNC(self.compare.max(1) as i32),
            BorderColor: self.border,
            MinLOD: self.min_lod,
            // Without a mip filter the console samples mip 0 only.
            MaxLOD: if self.mip == 0 {
                self.min_lod
            } else {
                self.max_lod
            },
        }
    }
}

/// `LARP_SECONDARY_MIP_BIAS`: include the console's secondary sampler LOD bias
/// (word 12) when building host samplers. Off unless set to `1`, `on`,
/// `true` or `yes`: added
/// to the title's own (already negative) bias it made fine repeating textures
/// alias into moire in motion (#3849), and what the console does with the
/// field is not confirmed yet.
fn secondary_bias_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    crate::perf_flags::env_opt_in(&ON, SECONDARY_MIP_BIAS, "secondary sampler mip bias")
}

/// The switch [`secondary_bias_enabled`] reads.
const SECONDARY_MIP_BIAS: &str = "LARP_SECONDARY_MIP_BIAS";

/// The distinct secondary biases the title has asked for, each logged once
/// with the primary bias it came with, so a log shows how far word 12 moves
/// the samplers whether or not it is applied. The title makes its samplers
/// once at start; past [`SEEN_MOST`] distinct values the rest go unlogged.
const SEEN_MOST: usize = 32;

fn note_secondary(primary: f32, secondary: f32, applied: bool) {
    static SEEN: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());
    if secondary == 0.0 {
        return;
    }
    let mut seen = SEEN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let bits = secondary.to_bits();
    if seen.len() >= SEEN_MOST || seen.contains(&bits) {
        return;
    }
    seen.push(bits);
    tracing::info!(
        primary,
        secondary,
        applied,
        result = level_bias(primary, secondary, applied),
        "sampler: the title gave a secondary LOD bias (word 12)"
    );
}

/// Secondary bias is signed 1.4. Combine the title fields before the
/// shared host policy runs, preserving a lone primary (including -0).
fn level_bias(primary: f32, secondary: f32, use_secondary: bool) -> f32 {
    let finite = |v: f32| if v.is_finite() { v } else { 0.0 };
    let primary = finite(primary);
    let secondary = if use_secondary {
        finite(secondary).clamp(-2.0, 31.0 / 16.0)
    } else {
        0.0
    };
    let sum = if secondary == 0.0 { primary } else { primary + secondary };
    sum.clamp(D3D12_MIP_LOD_BIAS_MIN, D3D12_MIP_LOD_BIAS_MAX)
}

/// The console's sampler description (27 words): flags, magnification,
/// minification, mip and depth filters, filter mode, three address modes,
/// minimum and maximum LOD, LOD bias, secondary bias, anisotropy, its bias
/// and threshold, comparison, border color, then tuning words.
pub(crate) fn console(words: &[u32; 27]) -> D3D12_SAMPLER_DESC {
    console_with_af(words, extra_af(), secondary_bias_enabled())
}

/// Sherex AMD: the anisotropic filtering added to the title's samplers (teste 110, after Clancy 1.9.9's
/// 16x): `floor`, the least anisotropy of the samplers the title makes anisotropic (`SHEREX_TEXTURE_AF`,
/// unset 16: roads and ground at an angle stay sharp); `trilinear`, the level given to plain trilinear
/// wrapping colour samplers (`SHEREX_TEXTURE_AF_TRILINEAR`, unset 2, the 2x of before). `0`, `1`, `off`
/// or `title` leave the title's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExtraAf {
    pub floor: u32,
    pub trilinear: u32,
}

impl ExtraAf {
    #[cfg(test)]
    const NONE: ExtraAf = ExtraAf { floor: 0, trilinear: 0 };
}

fn extra_af() -> ExtraAf {
    static AF: std::sync::OnceLock<ExtraAf> = std::sync::OnceLock::new();
    *AF.get_or_init(|| {
        let floor = std::env::var("SHEREX_TEXTURE_AF").ok();
        let trilinear = std::env::var("SHEREX_TEXTURE_AF_TRILINEAR").ok();
        let af = ExtraAf { floor: af_level(floor.as_deref(), 16), trilinear: af_level(trilinear.as_deref(), 2) };
        tracing::info!(
            floor = af.floor,
            trilinear = af.trilinear,
            "samplers: extra anisotropic filtering (SHEREX_TEXTURE_AF, unset 16; SHEREX_TEXTURE_AF_TRILINEAR, unset 2; 0 or title: the title's)"
        );
        af
    })
}

/// An anisotropic level asked as `asked` (`2`..`16`, an `x` after it taken; off words 0); unset, empty or
/// another word: `default`.
fn af_level(asked: Option<&str>, default: u32) -> u32 {
    let Some(raw) = asked.map(str::trim).filter(|v| !v.is_empty()) else { return default };
    let raw = raw.to_ascii_lowercase();
    if matches!(raw.as_str(), "0" | "1" | "off" | "false" | "no" | "title") {
        return 0;
    }
    match raw.trim_end_matches('x').parse::<u32>() {
        Ok(n) if n >= 2 => n.min(16).next_power_of_two().min(16),
        _ => default,
    }
}

/// [`console`] with the extra anisotropic filtering and the secondary bias switch given, so tests don't
/// depend on the environment they run in.
fn console_with_af(words: &[u32; 27], af: ExtraAf, use_secondary: bool) -> D3D12_SAMPLER_DESC {
    let f = |i: usize| f32::from_bits(words[i]);
    Fields {
        mag: words[1],
        min: words[2],
        mip: words[3],
        mode: words[5],
        address: [words[6], words[7], words[8]],
        min_lod: f(9),
        max_lod: f(10),
        bias: {
            note_secondary(f(11), f(12), use_secondary);
            level_bias(f(11), f(12), use_secondary)
        },
        anisotropy: words[13],
        compare: words[16],
        border: [f(17), f(18), f(19), f(20)],
    }
    .host(af)
}

/// [`console_with_af`] without extra anisotropic filtering (the secondary bias tests).
#[cfg(test)]
fn console_with(words: &[u32; 27], use_secondary: bool) -> D3D12_SAMPLER_DESC {
    console_with_af(words, ExtraAf::NONE, use_secondary)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opted in (`LARP_SECONDARY_MIP_BIAS=1`), the words are combined
    /// before the shared host policy; by default `console` keeps the
    /// title's primary bias alone.
    #[test]
    fn af2_only_upgrades_wrapping_trilinear_colour_samplers() {
        let mut w = [0u32; 27];
        w[1..=3].copy_from_slice(&[1, 1, 2]);
        w[6..=8].fill(1);
        w[10] = 8.0f32.to_bits();
        let native = console_with_af(&w, ExtraAf::NONE, false);
        let enhanced = console_with_af(&w, ExtraAf { floor: 0, trilinear: 2 }, false);
        assert_eq!(enhanced.MaxAnisotropy, 2);
        assert_eq!(enhanced.Filter.0, 0x55);
        assert_eq!(enhanced.MinLOD, native.MinLOD);
        assert_eq!(enhanced.MaxLOD, native.MaxLOD);
        for (word, other) in [(1, 0), (3, 0), (5, 1), (6, 3), (16, 2)] {
            let mut excluded = w;
            excluded[word] = other;
            assert_eq!(console_with_af(&excluded, ExtraAf { floor: 0, trilinear: 2 }, false).Filter, console_with_af(&excluded, ExtraAf::NONE, false).Filter);
        }
        w[1] = 3;
        w[13] = 8;
        assert_eq!(console_with_af(&w, ExtraAf { floor: 0, trilinear: 2 }, false).MaxAnisotropy, 8);
    }

    #[test]
    fn sherex_extra_af_raises_the_titles_anisotropic_samplers_and_reads_its_levels() {
        assert_eq!(af_level(None, 16), 16);
        assert_eq!(af_level(Some(""), 16), 16);
        assert_eq!(af_level(Some("2"), 16), 2);
        assert_eq!(af_level(Some("8x"), 16), 8);
        assert_eq!(af_level(Some("3"), 16), 4);
        assert_eq!(af_level(Some("64"), 16), 16);
        for off in ["0", "1", "off", "title", "OFF"] {
            assert_eq!(af_level(Some(off), 16), 0, "{off}");
        }
        assert_eq!(af_level(Some("junk"), 2), 2);
        let mut w = [0u32; 27];
        w[1..=3].copy_from_slice(&[3, 3, 2]);
        w[6..=8].fill(1);
        w[10] = 8.0f32.to_bits();
        w[13] = 4;
        let af = ExtraAf { floor: 16, trilinear: 2 };
        assert_eq!(console_with_af(&w, ExtraAf::NONE, false).MaxAnisotropy, 4);
        assert_eq!(console_with_af(&w, af, false).MaxAnisotropy, 16);
        w[13] = 16;
        assert_eq!(console_with_af(&w, ExtraAf { floor: 8, trilinear: 2 }, false).MaxAnisotropy, 16);
        // Comparison, minimum and maximum samplers keep the title's level (teste 110/111 hung the card).
        let mut cmp = w;
        cmp[16] = 2;
        assert_eq!(console_with_af(&cmp, af, false).MaxAnisotropy, 16.min(w[13].max(1)));
        let mut cmp4 = w;
        cmp4[13] = 4;
        cmp4[16] = 2;
        assert_eq!(console_with_af(&cmp4, af, false).MaxAnisotropy, 4);
        for mode in [1, 2] {
            let mut reduce = cmp4;
            reduce[16] = 0;
            reduce[5] = mode;
            assert_eq!(console_with_af(&reduce, af, false).MaxAnisotropy, 4, "mode {mode}");
        }
        // The console's anisotropic point at 1x is a point filter: not raised.
        let mut point = w;
        point[1..=3].copy_from_slice(&[2, 2, 2]);
        point[13] = 1;
        assert_eq!(console_with_af(&point, af, false).MaxAnisotropy, 1);
        point[13] = 4;
        assert_eq!(console_with_af(&point, af, false).MaxAnisotropy, 16);
        // A plain trilinear wrapping sampler takes the trilinear level, not the floor.
        w[1..=3].copy_from_slice(&[1, 1, 2]);
        w[13] = 0;
        assert_eq!(console_with_af(&w, af, false).MaxAnisotropy, 2);
        assert_eq!(console_with_af(&w, ExtraAf { floor: 16, trilinear: 8 }, false).MaxAnisotropy, 8);
    }

    #[test]
    fn combine_bias_words_before_host_policy() {
        let mut words = [0; 27];
        for (primary, secondary, expected) in [
            (0.0f32, -1.5f32, -1.5f32),
            (-0.25, -2.0, -2.25),
            (-0.0, -0.0, -0.0),
            (1.0, 31.0 / 16.0, 2.9375),
            (1.0, 3.0, 2.9375),
            (f32::NAN, -4.0, -2.0),
            (0.5, f32::INFINITY, 0.5),
            (f32::NEG_INFINITY, f32::NAN, 0.0),
            (15.0, 1.0, D3D12_MIP_LOD_BIAS_MAX),
            (-15.0, -2.0, D3D12_MIP_LOD_BIAS_MIN),
            (f32::MAX, 0.0, D3D12_MIP_LOD_BIAS_MAX),
        ] {
            words[11] = primary.to_bits();
            words[12] = secondary.to_bits();
            assert_eq!(console_with(&words, true).MipLODBias.to_bits(), expected.to_bits());
            assert_eq!(console_with(&words, false).MipLODBias.to_bits(), level_bias(primary, secondary, false).to_bits());
        }
    }

    #[test]
    fn the_secondary_bias_reads_its_documented_switch() {
        // The name the manifest's runtime-only list and the docs use.
        assert_eq!(SECONDARY_MIP_BIAS, "LARP_SECONDARY_MIP_BIAS");
    }

    #[test]
    fn disabled_secondary_bias_ignores_word_12_and_preserves_primary() {
        assert_eq!(level_bias(0.0, -1.5, false).to_bits(), 0.0f32.to_bits());
        assert_eq!(level_bias(-0.0, -1.5, false).to_bits(), (-0.0f32).to_bits());
        assert_eq!(level_bias(-0.25, -2.0, false).to_bits(), (-0.25f32).to_bits());
        assert_eq!(level_bias(f32::NAN, -2.0, false).to_bits(), 0.0f32.to_bits());
    }

    #[test]
    fn console_passes_title_bias_to_the_shared_policy_unchanged() {
        let mut words = [0; 27];
        words[10] = 8.0f32.to_bits();
        for filters in [[1, 1, 2], [3, 3, 2], [0, 0, 1], [1, 1, 0]] {
            words[1..=3].copy_from_slice(&filters);
            for bias in [-1.5f32, -0.0, 0.5] {
                words[11] = bias.to_bits();
                for secondary in [false, true] {
                    assert_eq!(console_with(&words, secondary).MipLODBias.to_bits(), words[11]);
                }
            }
        }
    }
}
