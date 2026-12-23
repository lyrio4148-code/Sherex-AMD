//! Sherex AMD: graphics presets (Máximo to Mínimo) of the title's F10 settings, and what each PC gets by its card.
//!
//! SHEREXXX 3.0.28 (23/12/2026) redid them for every card, from 4,166 games in the players' logs and from the owner's
//! own game: **Médio is, option by option, what the owner plays with on an RX 6600 8 GB** (the settings.ini of
//! 23/12). Never change it without them. The rest step from it by what the logs showed, on the same PC and version:
//! on 8 GB, ray tracing low -> medium cost 5.4 fps and 1 GB, full textures 4.1, shadows medium 2.9, volumetrics
//! medium 3.5, grass at half 4.8; on 10-12 GB, ray tracing medium 1.8 to 3.0 and 1.5 GB. Above 12 GB the processor
//! holds the game, not the card. No RX 400/500/5000, Vega or GTX 1650 reached the world in those logs (the engine
//! asks for what their drivers have not got): their presets are a guess at the lightest.
//!
//! How they reach the game: "Personalizado" fills the options the player has not set, once
//! (`process::apply_sherex_settings`); "Padrão Sherex" the same on a card of 8 GB or less, and on a bigger one leaves
//! the title's own (28.4 fps against 21.9 with the old Alto); a preset picked in the launcher writes all of its own.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Maximo,
    Ultra,
    Alto,
    Medio,
    Baixo,
    Minimo,
    /// Sherex 2.5.28: os perfis do Radeon City 0.6.0 (Motatech2009, feitos numa RX 7600 8 GB), no F10 daqui.
    Cidade,
    Cidade30,
}

impl Tier {
    pub const ALL: [Tier; 8] =
        [Tier::Maximo, Tier::Ultra, Tier::Alto, Tier::Medio, Tier::Baixo, Tier::Minimo, Tier::Cidade, Tier::Cidade30];

    /// The preset's options, in the title's settings.ini names and values, as on a Radeon ([`for_card`] for the rest).
    pub fn settings(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Tier::Maximo => MAXIMO,
            Tier::Ultra => ULTRA,
            Tier::Alto => ALTO,
            Tier::Medio => MEDIO,
            Tier::Baixo => BAIXO,
            Tier::Minimo => MINIMO,
            Tier::Cidade => CIDADE,
            Tier::Cidade30 => CIDADE30,
        }
    }
}

/// The top cards (RX 6800 XT to 6950 XT, RX 7900 XT/XTX, RX 9070; RTX 3090, 4080/4090, 5080/5090): drawn at 77% of the
/// output instead of 67% ("ultra quality"). The processor and the game's 30 fps cap hold such a PC well before the
/// card: what it has to spare goes to a sharper picture, which costs the card only.
const MAXIMO: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "ultra quality"),
    ("texture_detail", "full"),
    // The frame generation Sherex plays with (XeSS 2x; FSR's was uglier and gave nothing, 11-12/12).
    ("frame_generation", "2x"),
    ("frame_generator", "xess"),
    ("reflex", "off"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "high"),
    ("mirror_quality", "high"),
    ("particle_quality", "high"),
    ("reflection_quality", "high"),
    ("volumetrics_quality", "high"),
    ("water_quality", "high"),
    ("alpha_transmission", "high"),
    ("decal_quality", "high"),
    ("deepsurface_quality", "high"),
    ("grass_lod", "1"),
    ("lod_scale", "1"),
    ("rt_directional_shadows", "high"),
    ("rt_local_shadows", "high"),
    ("rt_lod_light_shadows", "on"),
    ("rt_dynamic_shadows", "on"),
    ("bvh_quality", "high"),
];

/// The other cards of 16 GB (RX 6800, RX 7800 XT, RX 7900 GRE, RTX 4070 Ti SUPER, RTX 5070 Ti): the picture high, ray
/// tracing at medium, and the title's own object distance (at 1 it is the processor that pays).
const ULTRA: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "quality"),
    ("texture_detail", "full"),
    ("frame_generation", "2x"),
    ("frame_generator", "xess"),
    ("reflex", "off"),
    ("directional_shadow_quality", "high"),
    ("local_shadow_quality", "high"),
    ("mirror_quality", "high"),
    ("particle_quality", "high"),
    ("reflection_quality", "high"),
    ("volumetrics_quality", "high"),
    ("water_quality", "high"),
    ("alpha_transmission", "high"),
    ("decal_quality", "high"),
    ("deepsurface_quality", "high"),
    ("grass_lod", "0.75"),
    ("rt_directional_shadows", "medium"),
    ("rt_local_shadows", "medium"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "on"),
    ("bvh_quality", "medium"),
];

/// Cards of 11-12 GB (RX 6700 XT, RX 6750 XT, RX 7700 XT, RTX 3060 12 GB, RTX 4070) and the modest ones of 16 GB
/// (RX 7600 XT, RX 9060 XT, RTX 4060 Ti, RTX 5060 Ti, Arc A770): full textures, the costly passes at medium, ray
/// tracing low (until 3.0.28 it was medium with the object distance at 1: 21.9 fps against 28.4).
const ALTO: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "quality"),
    ("texture_detail", "full"),
    ("frame_generation", "2x"),
    ("frame_generator", "xess"),
    // Aiming turns the depth-of-field blur on: its passes cost fps and hitch the first aims.
    ("depth_of_field", "off"),
    ("reflex", "off"),
    ("directional_shadow_quality", "medium"),
    ("local_shadow_quality", "medium"),
    ("mirror_quality", "medium"),
    ("particle_quality", "medium"),
    ("reflection_quality", "medium"),
    ("volumetrics_quality", "medium"),
    ("water_quality", "high"),
    ("alpha_transmission", "medium"),
    ("decal_quality", "high"),
    ("deepsurface_quality", "medium"),
    ("grass_lod", "0.5"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("bvh_quality", "low"),
];

/// Cards of 8 GB (RX 6600, RX 6650 XT, RX 7600, RX 9060; RTX 3060 Ti, 4060, 5060) and the RX 6700 of 10 GB: **the
/// owner's own game on an RX 6600, copied whole on 23/12/2026** (settings.ini, less what is personal: the first-person
/// camera, the size of the F10 panel, the lights without ray tracing). `medio_is_the_owners_game` holds it.
const MEDIO: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "quality"),
    ("upscaler_sharpener", "rcas"),
    ("upscaler_sharpening", "0.9"),
    ("texture_detail", "1 level down"),
    ("frame_generation", "2x"),
    ("frame_generator", "xess"),
    ("depth_of_field", "off"),
    ("reflex", "off"),
    ("directional_shadow_quality", "low"),
    ("mirror_quality", "low"),
    ("particle_quality", "low"),
    ("reflection_quality", "low"),
    ("volumetrics_quality", "low"),
    ("water_quality", "low"),
    ("alpha_transmission", "low"),
    ("decal_quality", "low"),
    ("deepsurface_quality", "low"),
    ("grass_lod", "0.25"),
    ("water_tessellation_quality", "low"),
    ("weapon_max_texture_quality", "low"),
    ("water_simulation_quality", "low"),
    ("water_surface_wave_sim_quality", "low"),
    ("tessellation", "medium"),
    ("texture_quality", "medium"),
    ("directional_screen_space_shadow_quality", "3"),
    ("fur_display_quality", "low"),
    ("hair_gpu_memory_budget", "ultra"),
    ("hair_simulation_quality", "ultra"),
    ("tex_lod_scale_mat_med", "1"),
    ("tex_lod_scale_mat_high", "0.5"),
    ("tex_lod_scale_mat_low", "2"),
    ("tex_lod_scale_buildings", "2"),
    ("tex_lod_scale_objects", "2"),
    ("tex_lod_scale_hd", "2"),
    ("tex_lod_scale_orphan_hd", "2"),
    ("tex_lod_scale_lod", "4"),
    ("tex_lod_scale_slod1", "8"),
    ("tex_lod_scale_slod2", "16"),
    ("tex_lod_scale_slod3", "32"),
    ("tex_lod_scale_slod4", "64"),
    ("small_cull_threshold", "1"),
    ("texture_streaming_quality", "medium"),
    ("pom_quality", "low"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_grass_shadows", "low"),
    ("shadow_long_shadows", "off"),
    ("tree_tessellation_enabled", "off"),
    ("tree_quality", "high"),
    ("bvh_quality", "low"),
    ("rt_directional_shadows", "low"),
    ("rt_dynamic_shadows", "off"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("lens_flares_screen_res_div_exponent", "1"),
    ("shadow_soft_shadows", "high"),
    ("local_shadow_quality", "low"),
    ("lod_scale", "0.75"),
];

/// Sherex 2.5.28: "Cidade · Texturas próximas" do Radeon City 0.6.0: o Médio com a cidade (pedestres e tráfego) em
/// 75%, a distância de desenho em 80% (o F10 não tem 75), a textura um nível abaixo com a faixa perto da câmera inteira
/// enquanto há folga (o motor, `LARP_RC_NEAR_TEXTURES`) e sem geração de quadros (a meta dele é 30 fps de verdade).
const CIDADE: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "quality"),
    ("texture_detail", "1 level down"),
    ("directional_shadow_quality", "medium"),
    ("mirror_quality", "low"),
    ("particle_quality", "low"),
    ("reflection_quality", "low"),
    ("volumetrics_quality", "medium"),
    ("water_quality", "medium"),
    ("alpha_transmission", "medium"),
    ("decal_quality", "medium"),
    ("deepsurface_quality", "medium"),
    ("grass_lod", "0.5"),
    ("depth_of_field", "off"),
    ("reflex", "off"),
    ("draw_scale", "80%"),
    ("crowd_density", "75%"),
    ("traffic_density", "75%"),
    ("frame_generation", "off"),
];

/// Sherex 2.5.28: "Cidade · Meta de 30 FPS" do Radeon City 0.6.0: o de cima com o FSR em equilibrado (58% no dele).
const CIDADE30: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "balanced"),
    ("texture_detail", "1 level down"),
    ("directional_shadow_quality", "medium"),
    ("mirror_quality", "low"),
    ("particle_quality", "low"),
    ("reflection_quality", "low"),
    ("volumetrics_quality", "medium"),
    ("water_quality", "medium"),
    ("alpha_transmission", "medium"),
    ("decal_quality", "medium"),
    ("deepsurface_quality", "medium"),
    ("grass_lod", "0.5"),
    ("depth_of_field", "off"),
    ("reflex", "off"),
    ("draw_scale", "80%"),
    ("crowd_density", "75%"),
    ("traffic_density", "75%"),
    ("frame_generation", "off"),
];

/// Cards of 6 GB, and the slow or old ones of any size (RX 6500 XT, RX 5000, RX 400/500, GTX, RTX 3050): Médio's light
/// passes with the picture drawn at half ("performance") and no frame generation, whose memory and milliseconds such
/// a card has not got. The textures two levels down so a 6 GB card stays inside its memory; one on 8 GB ([`for_card`]).
const BAIXO: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "performance"),
    ("texture_detail", "2 levels down"),
    ("frame_generation", "off"),
    ("depth_of_field", "off"),
    ("reflex", "off"),
    ("directional_shadow_quality", "low"),
    ("local_shadow_quality", "low"),
    ("mirror_quality", "low"),
    ("particle_quality", "low"),
    ("reflection_quality", "low"),
    ("volumetrics_quality", "low"),
    ("water_quality", "low"),
    ("alpha_transmission", "low"),
    ("decal_quality", "low"),
    ("deepsurface_quality", "low"),
    ("grass_lod", "0.25"),
    ("lod_scale", "0.75"),
    ("water_tessellation_quality", "low"),
    ("water_simulation_quality", "low"),
    ("water_surface_wave_sim_quality", "low"),
    ("weapon_max_texture_quality", "low"),
    ("texture_quality", "medium"),
    ("texture_streaming_quality", "medium"),
    ("fur_display_quality", "low"),
    ("pom_quality", "low"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_grass_shadows", "low"),
    ("shadow_long_shadows", "off"),
    ("tree_tessellation_enabled", "off"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("bvh_quality", "low"),
];

/// Cards of 4 GB (RX 6500 XT, RX 5500 XT 4 GB, GTX 1650) and the graphics inside a processor (740M, 780M, Vega): Baixo
/// drawn at a third ("ultra performance"), with the nearer object detail and half the people and cars. On an RX 6500 XT
/// what spills from the card crosses a narrow link and stalls everything: 4.7 fps in the players' logs, 10 on a 740M.
/// The launcher also gives such a card a 1,200 MB streaming budget, FSR 3.1 and the automatic texture levels
/// (`process`). Not played here on such a card.
const MINIMO: &[(&str, &str)] = &[
    ("upscaler", "fsr"),
    ("upscaler_mode", "ultra performance"),
    ("texture_detail", "2 levels down"),
    ("frame_generation", "off"),
    // `process::stable_light` gives 40% to 4-9 GiB, and a 4 GB card reports a little under 4.
    ("draw_scale", "40%"),
    ("crowd_density", "50%"),
    ("traffic_density", "50%"),
    ("depth_of_field", "off"),
    ("reflex", "off"),
    ("directional_shadow_quality", "low"),
    ("local_shadow_quality", "low"),
    ("mirror_quality", "low"),
    ("particle_quality", "low"),
    ("reflection_quality", "low"),
    ("volumetrics_quality", "low"),
    ("water_quality", "low"),
    ("alpha_transmission", "low"),
    ("decal_quality", "low"),
    ("deepsurface_quality", "low"),
    ("grass_lod", "0.25"),
    ("lod_scale", "0.5"),
    ("water_tessellation_quality", "low"),
    ("water_simulation_quality", "low"),
    ("water_surface_wave_sim_quality", "low"),
    ("weapon_max_texture_quality", "low"),
    ("texture_quality", "medium"),
    ("texture_streaming_quality", "medium"),
    ("fur_display_quality", "low"),
    ("pom_quality", "low"),
    ("shadow_alpha_tinted_shadows", "off"),
    ("shadow_grass_shadows", "low"),
    ("shadow_long_shadows", "off"),
    ("tree_tessellation_enabled", "off"),
    ("rt_directional_shadows", "low"),
    ("rt_local_shadows", "low"),
    ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"),
    ("bvh_quality", "low"),
];

const GIB: usize = 1 << 30;

/// What a card is beside its memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    /// The fastest of each family.
    Top,
    /// Much memory on a modest chip.
    Modest,
    /// Slow or old at any size.
    Weak,
    /// The graphics inside the processor.
    Integrated,
    Other,
}

/// The card's name in words, without the marks: `AMD Radeon(TM) RX 6600` -> `amd radeon rx 6600`.
fn words(gpu: &str) -> Vec<String> {
    let gpu = gpu.to_ascii_lowercase().replace("(tm)", " ").replace("(r)", " ");
    gpu.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_owned).collect()
}

/// `letters` digits then `tail`, as in the model names (`780m`: 3 digits and `m`).
fn model(word: &str, head: &str, digits: usize, tail: &str) -> bool {
    word.strip_prefix(head).and_then(|w| w.strip_suffix(tail)).is_some_and(|n| n.len() == digits && n.bytes().all(|b| b.is_ascii_digit()))
}

fn class(gpu: &str) -> Class {
    let list = words(gpu);
    let name = format!(" {} ", list.join(" "));
    // Whole words: "rx 6800" is not "rx 6800m".
    let has = |models: &[&str]| models.iter().any(|m| name.contains(&format!(" {m} ")));
    if name.contains(" intel ") {
        // Arc A310 to B580 are cards; "Arc Graphics", "Arc 140V", UHD and Iris sit in the processor.
        let card = list.iter().find(|w| ["a", "b"].iter().any(|h| model(w, h, 3, "") || model(w, h, 3, "m")));
        return match card {
            Some(w) if w.starts_with("a3") => Class::Weak,
            Some(w) if w.starts_with("a7") => Class::Modest,
            Some(_) => Class::Other,
            None => Class::Integrated,
        };
    }
    if has(&["rx"]) {
        let vega_in_processor = name.contains(" vega ") && name.contains(" graphics ");
        if vega_in_processor {
            return Class::Integrated;
        }
    } else if name.contains(" radeon ") {
        // Radeon 610M to 890M, "Radeon Graphics", "Vega 8 Graphics"; the Ryzen AI Max (8060S) is a real card's size.
        if list.iter().any(|w| model(w, "", 3, "m")) || name.ends_with(" radeon graphics ") || (name.contains(" vega ") && name.contains(" graphics ")) {
            return Class::Integrated;
        }
        if has(&["8040s", "8050s", "8060s"]) {
            return Class::Modest;
        }
    }
    if crate::updater::older_amd(gpu)
        || has(&["gtx", "rx 6300", "rx 6300m", "rx 6400", "rx 6450m", "rx 6500", "rx 6500m", "rx 6550m", "rx 6550s", "pro w6300", "pro w6400", "rtx 2050", "rtx 3050"])
    {
        return Class::Weak;
    }
    let laptop = has(&["laptop"]);
    if has(&["rx 7900 gre"]) {
        Class::Other
    } else if has(&["rx 9070", "rx 7900", "rx 6950", "rx 6900", "rx 6800 xt", "rtx 3090", "rtx 4080", "rtx 4090", "rtx 5080", "rtx 5090"]) {
        // A laptop's 4080 or 5090 runs at half the power of the desktop's.
        if laptop { Class::Other } else { Class::Top }
    } else if laptop || has(&["rx 7600 xt", "rx 9060", "rtx 4060 ti", "rtx 5060 ti", "rtx 3060"]) {
        Class::Modest
    } else {
        Class::Other
    }
}

/// The preset for a card with `vram` bytes of its own memory (0: unknown) named `gpu`. DXGI gives a little under the
/// card's size (an 8 GB card: ~7.9 GiB).
pub fn recommended(vram: usize, gpu: &str) -> Tier {
    let class = class(gpu);
    match vram {
        _ if class == Class::Integrated => Tier::Minimo,
        v if v != 0 && v < 5 * GIB => Tier::Minimo,
        _ if class == Class::Weak => Tier::Baixo,
        0 => Tier::Medio,
        v if v >= 15 * GIB => match class {
            Class::Top => Tier::Maximo,
            Class::Modest => Tier::Alto,
            _ => Tier::Ultra,
        },
        // A Radeon of 10 GB (RX 6700) spent 28% of its time past its memory, at the RX 6600's fps.
        v if v >= 11 * GIB || (v >= 9 * GIB && maker(gpu) != "amd") => Tier::Alto,
        v if v >= 7 * GIB => Tier::Medio,
        _ => Tier::Baixo,
    }
}

/// A slow or old card, or the graphics of a processor: FSR 4's network costs it milliseconds it has not got.
pub fn weak(gpu: &str) -> bool {
    matches!(class(gpu), Class::Weak | Class::Integrated)
}

/// The card's maker by its name alone.
pub fn maker(gpu: &str) -> &'static str {
    let gpu = gpu.to_ascii_lowercase();
    if gpu.contains("nvidia") || gpu.contains("geforce") {
        "nvidia"
    } else if gpu.contains("intel") {
        "intel"
    } else {
        "amd"
    }
}

/// An RTX's generation (20, 30, 40, 50) by its model, 0 for any other card.
fn rtx(gpu: &str) -> u32 {
    let list = words(gpu);
    let number = list.iter().position(|w| w == "rtx").and_then(|i| list.get(i + 1)).and_then(|w| w.parse::<u32>().ok()).unwrap_or(0);
    // 2050 to 5090: the workstation cards (RTX 4000, RTX A2000) go as an RTX without DLSS frame generation.
    if (2050..=5090).contains(&number) && number % 1000 >= 50 { number / 100 } else if list.iter().any(|w| w == "rtx") { 20 } else { 0 }
}

/// `tier` for the card `gpu` of `vram` bytes. On an RTX: DLSS in FSR's place, with NVIDIA's own frame generation and
/// Reflex on the 40 and 50 (XeSS's on the 20 and 30, which NVIDIA's leaves out). A GTX: no generated frames. The
/// sharpening of Médio is FSR's on a Radeon.
pub fn for_card(tier: Tier, vram: usize, gpu: &str) -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> = tier.settings().iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    let mut set = |key: &str, value: &str| {
        if let Some(entry) = list.iter_mut().find(|(k, _)| k == key) {
            entry.1 = value.to_owned();
        }
    };
    if tier == Tier::Baixo && vram >= 7 * GIB {
        set("texture_detail", "1 level down");
    }
    if maker(gpu) == "nvidia" {
        let generated = tier.settings().contains(&("frame_generation", "2x"));
        match rtx(gpu) {
            0 => set("frame_generation", "off"),
            generation => {
                set("upscaler", "dlss");
                if generation >= 40 {
                    set("reflex", "on");
                    if generated {
                        set("frame_generator", "dlss");
                    }
                }
            }
        }
    }
    if maker(gpu) != "amd" {
        list.retain(|(k, _)| k != "upscaler_sharpening" && k != "upscaler_sharpener");
    }
    list
}

/// The options that say how the picture is scaled and generated.
const PICTURE: [&str; 5] = ["upscaler", "upscaler_mode", "frame_generation", "frame_generator", "reflex"];

/// Whether "Padrão Sherex" is the engine's fixed profile on this card (1080p, FSR Quality, XeSS 2x, ray tracing low,
/// `SHEREX_PROFILE=standard`): the Radeons from 8 GB up it was made on, and a card not known. A weaker one would not
/// carry it, and another maker's has its own upscaler: there "Padrão Sherex" is the card's own preset.
pub fn standard_fits(vram: usize, gpu: &str) -> bool {
    maker(gpu) == "amd" && !matches!(recommended(vram, gpu), Tier::Baixo | Tier::Minimo)
}

/// What fills the options the player has not set, once: the card's preset; under "Padrão Sherex" on a card of more than
/// 8 GB only how the picture is made, and nothing where the engine's profile sets that.
pub fn first_settings(vram: usize, gpu: &str, custom: bool) -> Vec<(String, String)> {
    let tier = recommended(vram, gpu);
    let mut list = for_card(tier, vram, gpu);
    if !custom && matches!(tier, Tier::Maximo | Tier::Ultra | Tier::Alto) {
        if standard_fits(vram, gpu) {
            list.clear();
        }
        list.retain(|(k, _)| PICTURE.contains(&k.as_str()));
    }
    list
}

/// The launcher's own options that go with a preset: the memory limits by the card, and with Médio on a Radeon the rest
/// of what the owner plays with. Nothing for the Radeon City ones.
pub fn launch_for(tier: Tier, vram: usize, gpu: &str) -> serde_json::Map<String, serde_json::Value> {
    use serde_json::{Value, json};
    let mut map = serde_json::Map::new();
    if matches!(tier, Tier::Cidade | Tier::Cidade30) {
        return map;
    }
    for key in ["streamBudget", "cardBudget", "rtHoldFrames"] {
        map.insert(key.into(), Value::Null);
    }
    map.insert("vramHold".into(), json!("auto"));
    map.insert("detailGovernor".into(), json!("auto"));
    let radeon = maker(gpu) == "amd";
    if maker(gpu) != "nvidia" {
        // The preset says how many frames: what makes 3x to 6x with XeSS goes off with the choice it was for.
        map.insert("useMfgUnlocker".into(), json!(false));
    }
    map.insert("pipelinesDrawnOnly".into(), json!(radeon && vram != 0 && vram < 9 * GIB));
    if tier == Tier::Medio && radeon {
        map.insert("antiLag".into(), json!(false));
        map.insert("weatherFix".into(), json!(true));
        map.insert("waterFix".into(), json!(false));
    }
    map
}

/// The options of a launcher that has never run: the card's preset's own, and the weather that changes.
pub fn first_launch(options: crate::config::LaunchOptions, vram: usize, gpu: &str) -> crate::config::LaunchOptions {
    let Ok(serde_json::Value::Object(mut all)) = serde_json::to_value(&options) else { return options };
    all.extend(launch_for(recommended(vram, gpu), vram, gpu));
    let mut filled = serde_json::from_value(serde_json::Value::Object(all)).unwrap_or(options);
    filled.weather_fix = true;
    filled
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Presets {
    pub recommended: Tier,
    pub presets: Vec<(Tier, Vec<(String, String)>)>,
    /// [`launch_for`] of each preset.
    pub launch: Vec<(Tier, serde_json::Map<String, serde_json::Value>)>,
    /// [`standard_fits`].
    pub standard_fits: bool,
}

/// Every preset as this PC gets it, and the one for it, for the launcher's Play page.
pub fn list() -> Presets {
    let hw = crate::hardware::detect();
    let (vram, gpu) = (hw.vram(), hw.gpu.as_deref().unwrap_or(""));
    Presets {
        recommended: recommended(vram, gpu),
        presets: Tier::ALL.iter().map(|t| (*t, for_card(*t, vram, gpu))).collect(),
        launch: Tier::ALL.iter().map(|t| (*t, launch_for(*t, vram, gpu))).collect(),
        standard_fits: standard_fits(vram, gpu),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card of `gb` GB as DXGI gives it.
    fn gb(gb: usize) -> usize {
        gb * GIB - (200 << 20)
    }

    #[test]
    fn each_card_gets_its_preset() {
        use Tier::*;
        for (tier, size, names) in [
            (Maximo, 16, &["AMD Radeon RX 6800 XT", "AMD Radeon RX 6900 XT", "AMD Radeon RX 6950 XT", "AMD Radeon RX 9070", "AMD Radeon RX 9070 XT", "NVIDIA GeForce RTX 4080 SUPER", "NVIDIA GeForce RTX 5080"][..]),
            (Maximo, 24, &["AMD Radeon RX 7900 XTX", "NVIDIA GeForce RTX 3090", "NVIDIA GeForce RTX 4090"]),
            (Ultra, 16, &["AMD Radeon RX 6800", "AMD Radeon RX 7800 XT", "AMD Radeon RX 7900 GRE", "AMD Radeon RX 7900M", "NVIDIA GeForce RTX 4070 Ti SUPER", "NVIDIA GeForce RTX 5070 Ti", "NVIDIA GeForce RTX 4090 Laptop GPU"]),
            (Alto, 16, &["AMD Radeon RX 7600 XT", "AMD Radeon RX 9060 XT", "NVIDIA GeForce RTX 4060 Ti", "NVIDIA GeForce RTX 5060 Ti", "Intel(R) Arc(TM) A770 Graphics", "NVIDIA GeForce RTX 3080 Laptop GPU", "AMD Radeon(TM) 8060S Graphics"]),
            (Alto, 12, &["AMD Radeon RX 6700 XT", "AMD Radeon RX 6750 XT", "AMD Radeon RX 6800M", "AMD Radeon RX 7700 XT", "AMD Radeon RX 9070 GRE", "NVIDIA GeForce RTX 3060", "NVIDIA GeForce RTX 4070", "NVIDIA GeForce RTX 5070", "Intel(R) Arc(TM) B580 Graphics"]),
            (Alto, 10, &["NVIDIA GeForce RTX 3080"]),
            (Medio, 10, &["AMD Radeon RX 6700", "AMD Radeon RX 6700M"]),
            (Medio, 8, &["AMD Radeon RX 6600", "AMD Radeon(TM) RX 6600", "AMD Radeon RX 6600 LE", "AMD Radeon RX 6600M", "AMD Radeon RX 6600 XT", "AMD Radeon RX 6650 XT", "AMD Radeon RX 7600", "AMD Radeon RX 7600S", "AMD Radeon RX 7600M XT", "AMD Radeon RX 9060", "AMD Radeon RX 9060 XT", "NVIDIA GeForce RTX 2060 SUPER", "NVIDIA GeForce RTX 2070", "NVIDIA GeForce RTX 3060 Ti", "NVIDIA GeForce RTX 4060", "NVIDIA GeForce RTX 4060 Laptop GPU", "NVIDIA GeForce RTX 5060", "Intel(R) Arc(TM) A750 Graphics"]),
            (Baixo, 8, &["AMD Radeon RX 6500 XT", "AMD Radeon RX 5700 XT", "AMD Radeon RX 5500 XT", "Radeon RX 580 Series", "AMD Radeon RX 580 2048SP", "Radeon RX Vega 56", "NVIDIA GeForce GTX 1080", "NVIDIA GeForce RTX 3050"]),
            (Baixo, 6, &["AMD Radeon RX 5600 XT", "AMD Radeon RX 5600 OEM", "NVIDIA GeForce GTX 1660 SUPER", "NVIDIA GeForce RTX 2060", "NVIDIA GeForce RTX 3050"]),
            (Minimo, 4, &["AMD Radeon RX 6500 XT", "AMD Radeon RX 6400", "AMD Radeon RX 5500 XT", "NVIDIA GeForce GTX 1650", "AMD Radeon 740M Graphics"]),
            (Minimo, 2, &["AMD Radeon(TM) Graphics", "AMD Radeon(TM) Vega 8 Graphics", "AMD Radeon RX Vega 11 Graphics", "AMD Radeon 780M Graphics", "Intel(R) UHD Graphics 770"]),
            // The processor's own graphics with a big share of the PC's memory set aside in the BIOS.
            (Minimo, 16, &["AMD Radeon 780M Graphics", "AMD Radeon(TM) Graphics"]),
        ] {
            for name in names {
                assert_eq!(recommended(gb(size), name), tier, "{name} {size} GB");
            }
        }
        assert_eq!(recommended(8146 << 20, "AMD Radeon RX 6600"), Tier::Medio);
        assert_eq!(recommended(0, ""), Tier::Medio);
        assert_eq!(recommended(0, "Intel(R) Iris(R) Xe Graphics"), Tier::Minimo);
    }

    /// The owner's rule of 23/12/2026: Médio stays exactly as their own game. Picked from their settings.ini that day.
    #[test]
    fn medio_is_the_owners_game() {
        let owner = include_str!("medio-do-dono-20261223.ini");
        let mut wanted: Vec<(String, String)> = owner
            .lines()
            .filter_map(|l| l.split_once('='))
            .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
            .collect();
        let mut got = for_card(Tier::Medio, 8573157376, "AMD Radeon RX 6600");
        wanted.sort();
        got.sort();
        assert_eq!(got, wanted);
        // And it is what a new Radeon of 8 GB starts with, in either profile.
        for custom in [false, true] {
            assert_eq!(first_settings(gb(8), "AMD Radeon RX 7600", custom).len(), wanted.len());
        }
        let launch = first_launch(crate::config::LaunchOptions::default(), 8573157376, "AMD Radeon RX 6600");
        assert!(!launch.anti_lag && launch.weather_fix && launch.pipelines_drawn_only && !launch.sherex_custom);
        assert_eq!((launch.stream_budget, launch.card_budget, launch.rt_hold_frames), (None, None, None));
    }

    #[test]
    fn each_maker_gets_its_own_scaling_and_frames() {
        let value = |tier, size, gpu: &str, key: &str| {
            for_card(tier, gb(size), gpu).into_iter().find(|(k, _)| k == key).map(|(_, v)| v).unwrap_or_default()
        };
        let all = |tier, size, gpu: &str| ["upscaler", "frame_generation", "frame_generator", "reflex", "upscaler_sharpening"].map(|k| value(tier, size, gpu, k));
        assert_eq!(all(Tier::Medio, 8, "NVIDIA GeForce RTX 4060"), ["dlss", "2x", "dlss", "on", ""]);
        assert_eq!(all(Tier::Medio, 8, "NVIDIA GeForce RTX 5060"), ["dlss", "2x", "dlss", "on", ""]);
        assert_eq!(all(Tier::Medio, 8, "NVIDIA GeForce RTX 3060 Ti"), ["dlss", "2x", "xess", "off", ""]);
        assert_eq!(all(Tier::Baixo, 6, "NVIDIA GeForce GTX 1660 SUPER"), ["fsr", "off", "", "off", ""]);
        assert_eq!(all(Tier::Medio, 8, "Intel(R) Arc(TM) A750 Graphics"), ["fsr", "2x", "xess", "off", ""]);
        assert_eq!(all(Tier::Medio, 8, "AMD Radeon RX 7600"), ["fsr", "2x", "xess", "off", "0.9"]);
        assert_eq!(value(Tier::Baixo, 8, "AMD Radeon RX 5700 XT", "texture_detail"), "1 level down");
        assert_eq!(value(Tier::Baixo, 6, "AMD Radeon RX 5600 XT", "texture_detail"), "2 levels down");
    }

    #[test]
    fn the_standard_profile_is_the_engines_only_where_it_fits() {
        for (size, gpu, fits, filled) in [
            (8, "AMD Radeon RX 6600", true, MEDIO.len()),
            // Above 8 GB a Radeon keeps the title's own values: the best fps in the players' logs.
            (12, "AMD Radeon RX 6700 XT", true, 0),
            (16, "AMD Radeon RX 9070 XT", true, 0),
            (4, "AMD Radeon RX 6500 XT", false, MINIMO.len()),
            (6, "AMD Radeon RX 5600 XT", false, BAIXO.len()),
            (12, "NVIDIA GeForce RTX 4070", false, PICTURE.len()),
        ] {
            assert_eq!(standard_fits(gb(size), gpu), fits, "{gpu}");
            assert_eq!(first_settings(gb(size), gpu, false).len(), filled, "{gpu}");
        }
        assert_eq!(first_settings(gb(12), "AMD Radeon RX 6700 XT", true).len(), ALTO.len());
        assert!(standard_fits(0, ""));
    }

    #[test]
    fn every_preset_uses_known_options_with_known_values() {
        let defs = larp_game_values();
        for tier in Tier::ALL {
            for gpu in ["AMD Radeon RX 6600", "NVIDIA GeForce RTX 4060", "NVIDIA GeForce RTX 3060", "NVIDIA GeForce GTX 1660", "Intel(R) Arc(TM) A750 Graphics"] {
                let list = for_card(tier, gb(8), gpu);
                for (i, (key, value)) in list.iter().enumerate() {
                    let choices = defs.iter().find(|(k, _)| k == key).map(|(_, c)| c.clone());
                    let choices = choices.unwrap_or_else(|| panic!("{tier:?}: {key} is no setting"));
                    assert!(choices.iter().any(|c| c == value), "{tier:?}: {key}={value} is no choice of {choices:?}");
                    assert!(list[..i].iter().all(|(k, _)| k != key), "{tier:?}: {key} twice");
                }
            }
        }
    }

    fn larp_game_values() -> Vec<(String, Vec<String>)> {
        crate::settings::definitions()
            .into_iter()
            .map(|d| (d.key.to_string(), d.choices.iter().map(|c| c.to_string()).collect()))
            .collect()
    }
}
