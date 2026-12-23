//! F9 and F10 in the launcher's look, without the game: `cargo run -p larp-overlay --example f9_look -- "<look>" <scale> <folder>
//! [frames] [seconds between them]` writes raw RGBA pictures and says how long each takes to draw.

use larp_overlay::perf::{Cpu, FrameGeneration, Full, Lows, Pipelines};
use larp_overlay::settings::{Control, Info, Row, Setting};
use larp_overlay::{KeyHint, Limiter, Look, Paint, PerfView, Picture, Pool, SettingsView, Vram};
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [look, scale, folder, rest @ ..] = args.as_slice() else { return Err("f9_look <look> <scale> <folder>".into()) };
    let look = Look::parse(look);
    let scale: f32 = scale.parse()?;
    let frames: usize = rest.first().map_or(Ok(1), |n| n.parse())?;
    let step: f64 = rest.get(1).map_or(Ok(0.1), |n| n.parse())?;
    std::fs::create_dir_all(folder)?;
    let mb = |n: u64| n << 20;
    let pools: Vec<_> = [("Streamed", 2458), ("Textures", 1536), ("Ray tracing", 1126), ("Geometry", 717), ("Other", 407)]
        .into_iter().map(|(name, size)| Pool { name: name.into(), bytes: mb(size) }).collect();
    let times = (0..480).map(|i| {
        let t = i as f32;
        if (300..304).contains(&i) { 92.0 } else { 48.0 + 3.0 * (t / 11.0).sin() + 2.0 * (t * 2.6).sin() }
    }).collect();
    let compact = PerfView {
        version: String::new(), fps: Some(20.3), frame_ms: Some(49.2), frames_ms: times,
        frame_generation: Some(FrameGeneration { backend: "XeSS".into(), ratio: 2.0, fps: 40.6 }),
        render: Some(([1280, 720], [1920, 1080])),
        lows: Some(Lows { one_percent_ms: 71.0, tenth_percent_ms: 92.0, longest_ms: 92.0 }),
        ..Default::default()
    };
    let full = PerfView {
        full: Some(Box::new(Full {
            gpu_percent: Some(97.0), copied_mb: Some(18.4),
            cpu: Some(Cpu { own: 81.0, pc: 90.0, busiest_thread: Some(93.0) }), ram: mb(12_400), ram_total: mb(16_384),
            vram: Some(Vram { used: pools.iter().map(|p| p.bytes).sum(), target: Some(mb(6900)), budget: mb(7373), pools }),
            pipelines: Pipelines { ready: 18_204, ..Default::default() }, ..Default::default()
        })),
        ..compact.clone()
    };
    let menu = menu(full.full.as_ref().and_then(|f| f.vram.clone()));
    let compact = |paint: &Paint| compact.draw_in(paint, scale, 80);
    let full = |paint: &Paint| full.draw_in(paint, scale, 80);
    let menu = |paint: &Paint| menu.draw_in(paint, scale, 80);
    let panels: [(&str, &dyn Fn(&Paint) -> Picture); 3] = [("compact", &compact), ("full", &full), ("f10", &menu)];
    for (name, draw) in panels {
        let mut took = Vec::new();
        for i in 0..frames.max(40) {
            let start = Instant::now();
            let picture = draw(&look.paint(i as f64 * step, 80));
            took.push(start.elapsed().as_secs_f64() * 1000.0);
            if i < frames {
                let raw: Vec<u8> = picture.pixels.iter().zip(&picture.alpha).flat_map(|(c, &a)| [c[0], c[1], c[2], a]).collect();
                std::fs::write(format!("{folder}/{name}-{i:03}-{}x{}.rgba", picture.width, picture.height), raw)?;
            }
        }
        took.sort_by(f64::total_cmp);
        println!("{name}: {:.2} ms to draw (median), {:.2} the slowest", took[took.len() / 2], took[took.len() - 1]);
    }
    Ok(())
}

fn menu(vram: Option<Vram>) -> SettingsView {
    let row = |label: &str, control, changed| Row::Setting(Setting { label: label.into(), control, changed, tag: None });
    let step = |value: &str, index, count| Control::Stepper { value: value.into(), index, count };
    SettingsView {
        version: "0.9.0".into(), tabs: ["Graphics", "Display", "Lights", "Controls", "Advanced"].map(String::from).into(),
        tab: 0, fps: Some(40.6), vram, selected: 2, scroll: 0.0, status: None, hover: None,
        limiter: Some(Limiter {
            headline: "The processor is the limit".into(), figure: Some("90% busy".into()),
            tip: Some("Lower the object distance".into()), urgent: false,
        }),
        rows: vec![
            Row::Heading { title: "Image quality".into(), note: None, major: false },
            row("Upscaling", step("FSR 4", 1, 4), false),
            row("Upscaling mode", step("Balanced", 2, 5), true),
            row("Sharpness", Control::Slider { value: "65%".into(), fraction: 0.65 }, true),
            row("Frame generation", step("XeSS 2x", 2, 6), false),
            row("HDR", Control::Switch(false), false),
            row("Ray tracing", Control::Switch(true), false),
            row("Sherex lights", Control::Switch(true), true),
            row("Object distance", Control::Slider { value: "75%".into(), fraction: 0.3 }, false),
            row("Performance panel", Control::Key { text: "F9".into(), listening: false }, false),
        ],
        info: Info {
            title: "Upscaling mode".into(), notice: None,
            about: "How much of the picture is drawn before the upscaler fills in the rest.".into(),
            facts: vec![("Applies".into(), "Now".into()), ("Default".into(), "Quality".into())], reset: true,
        },
        hints: vec![KeyHint { keys: vec!["Esc".into()], action: "Close".into() }],
    }
}
