//! SHEREXXX: the launcher's look on the panels, also when it changes with the game open.
//!
//! `LARP_OVERLAY_THEME` has the theme and, at its end, `;file=` with the text the launcher keeps up to date (theme,
//! moving colours, glow, corners: [`larp_overlay::Look::parse`]). The drawing worker looks at that file's date once a
//! second while a panel shows; the present only reads atomics. With F9 and F10 closed nothing here runs.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use larp_overlay::{Look, look::split_file};

/// How often the file's date is asked for.
const ASK: Duration = Duration::from_secs(1);
/// A redraw for the colours alone comes this often at most, as in the launcher; when drawing takes long (a large
/// panel, a busy processor) the redraws space out, so that F9 stays near 3% of one core. F10 is five times as large and
/// is open for a moment: it may take 10%.
const STEP_MS: u32 = 90;
const STEP_MAX_MS: u32 = 250;
const SHARE: [f32; 2] = [32.0, 10.0];

struct State {
    look: Arc<Look>,
    file: Option<PathBuf>,
    stamp: Option<(SystemTime, u64)>,
    asked: Option<Instant>,
}

/// Counts the looks, so that a panel drawn in an earlier one is drawn again.
static VERSION: AtomicU32 = AtomicU32::new(0);
static MOVES: AtomicBool = AtomicBool::new(false);
/// F9's and F10's.
static PACE_MS: [AtomicU32; 2] = [const { AtomicU32::new(STEP_MS) }; 2];

fn state() -> MutexGuard<'static, State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE
        .get_or_init(|| {
            let spec = std::env::var("LARP_OVERLAY_THEME").unwrap_or_default();
            Mutex::new(State::new(&spec))
        })
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

impl State {
    fn new(spec: &str) -> Self {
        let (theme, file) = split_file(spec);
        Self { look: Arc::new(Look::parse(theme)), file: file.map(PathBuf::from), stamp: None, asked: None }
    }

    /// Reads the file again if it changed; whether the look did. A file that is missing, empty or caught half
    /// written leaves the last look on, and is tried again.
    fn read(&mut self) -> bool {
        let Some(file) = &self.file else { return false };
        let Ok(about) = std::fs::metadata(file) else { return false };
        let stamp = (about.modified().unwrap_or(SystemTime::UNIX_EPOCH), about.len());
        // The launcher writes a few hundred bytes: anything large is not its file.
        if self.stamp == Some(stamp) || about.len() == 0 || about.len() > 16 * 1024 {
            return false;
        }
        let Ok(text) = std::fs::read_to_string(file) else { return false };
        self.stamp = Some(stamp);
        let look = Look::parse(&text);
        if *self.look == look {
            return false;
        }
        self.look = Arc::new(look);
        true
    }
}

/// The look the next panel is drawn in.
pub(super) fn now() -> Arc<Look> {
    state().look.clone()
}

/// From the drawing worker, never from a present: it reads a file.
pub(super) fn refresh() {
    let mut state = state();
    if state.asked.is_some_and(|at| at.elapsed() < ASK) {
        return;
    }
    state.asked = Some(Instant::now());
    if state.read() {
        MOVES.store(state.look.moves(), Ordering::Relaxed);
        VERSION.fetch_add(1, Ordering::Release);
        tracing::info!(moves = state.look.moves(), "overlay: the launcher's look was read");
    }
}

pub(super) fn version() -> u32 {
    VERSION.load(Ordering::Acquire)
}

/// A panel (F10's, if `menu`) with moving colours, asked for at `at`, is due again.
pub(super) fn due(menu: bool, at: Instant) -> bool {
    let pace = PACE_MS[usize::from(menu)].load(Ordering::Relaxed);
    MOVES.load(Ordering::Relaxed) && at.elapsed() >= Duration::from_millis(pace.into())
}

/// What the last drawing of the panel took sets the pace of the next ones.
pub(super) fn took(menu: bool, time: Duration) {
    PACE_MS[usize::from(menu)].store(pace(menu, time), Ordering::Relaxed);
}

fn pace(menu: bool, time: Duration) -> u32 {
    ((time.as_secs_f32() * 1000.0 * SHARE[usize::from(menu)]) as u32).clamp(STEP_MS, STEP_MAX_MS)
}

/// The clock the colours walk by.
pub(super) fn seconds() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_wins_over_the_start_and_is_read_again_only_when_it_changes() {
        let path = std::env::temp_dir().join(format!("sherex-look-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut state = State::new(&format!("zinc;accent=#112233;file={}", path.display()));
        assert_eq!(*state.look, Look::parse("zinc;accent=#112233"));
        assert!(!state.read(), "no file yet: the start's theme stays");
        std::fs::write(&path, "").unwrap();
        assert!(!state.read(), "empty: caught half written");
        std::fs::write(&path, "ember;accent=#445566\nmove=#ff0000,#0000ff;beat=1;hold=0;glow=soft").unwrap();
        assert!(state.read());
        assert!(state.look.moves());
        assert!(!state.read(), "the same file");
        std::fs::write(&path, "ember;accent=#445566\nglow=off").unwrap();
        assert!(state.read());
        assert!(!state.look.moves());
        std::fs::remove_file(&path).unwrap();
        assert!(!state.read(), "gone: the last look stays");
        assert_eq!(*state.look, Look::parse("ember;accent=#445566;glow=off"));
    }

    #[test]
    fn slow_drawings_space_out() {
        assert_eq!(pace(false, Duration::from_micros(900)), STEP_MS);
        assert_eq!(pace(false, Duration::from_millis(5)), 160);
        assert_eq!(pace(true, Duration::from_millis(5)), STEP_MS);
        assert_eq!(pace(true, Duration::from_millis(14)), 140);
        assert_eq!(pace(false, Duration::from_millis(80)), STEP_MAX_MS);
        assert_eq!(pace(true, Duration::from_millis(80)), STEP_MAX_MS);
    }
}
