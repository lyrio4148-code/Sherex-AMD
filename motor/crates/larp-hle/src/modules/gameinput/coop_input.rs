//! In-process input page shared with the co-op plugin. The host owns the
//! hardware snapshot and the plugin chooses which source the title sees.

use super::{PADS, PadState};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

#[cfg(windows)]
const ADDRESS: usize = 0x5A52_434F_0000;
#[cfg(windows)]
const MAGIC: u32 = 0x504F_4F43;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Route {
    Keyboard,
    Muted,
    Controller(usize),
}

impl Route {
    fn decode(value: u32) -> Option<Self> {
        match value {
            1 => Some(Self::Keyboard),
            2 => Some(Self::Muted),
            3..=6 => Some(Self::Controller((value - 3) as usize)),
            _ => None,
        }
    }

    pub(super) fn apply(self, pads: &mut [Option<PadState>; PADS]) {
        let reading = match self {
            Self::Controller(slot) => pads[slot],
            Self::Keyboard | Self::Muted => None,
        };
        // Preserve the title's device even during a reassignment or disconnect.
        *pads = [Some(reading.unwrap_or_default()), None, None, None];
    }
}

#[repr(C)]
struct PadReading {
    buttons_and_sticks: AtomicU64,
    look: AtomicU32,
}

#[repr(C)]
struct Page {
    magic: AtomicU32,
    version: AtomicU32,
    route: AtomicU32,
    sequence: AtomicU32,
    connected: AtomicU32,
    pads: [PadReading; PADS],
    camera_route: AtomicU32,
    passenger_combat: AtomicU32,
}

const _: () = {
    assert!(std::mem::size_of::<Page>() == 96);
    assert!(std::mem::offset_of!(Page, pads) == 24);
    assert!(std::mem::offset_of!(Page, camera_route) == 88);
    assert!(std::mem::offset_of!(Page, passenger_combat) == 92);
};

static PAGE: LazyLock<Option<&'static Page>> = LazyLock::new(map);

#[cfg(windows)]
fn map() -> Option<&'static Page> {
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};

    if std::env::var_os("VICTORY_SCRIPTHOOK").as_deref() != Some("1".as_ref()) {
        return None;
    }
    // SAFETY: the address is a reserved convention shared with the plugin.
    // VirtualAlloc fails if the address is occupied. The page is kept for
    // the life of the process and contains only aligned atomic integers.
    let page = unsafe { VirtualAlloc(ADDRESS as *const _, 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) };
    if page as usize != ADDRESS {
        return None;
    }
    // SAFETY: the newly committed page is writable and zero-initialized.
    let page = unsafe { &*page.cast::<Page>() };
    page.version.store(1, Ordering::Relaxed);
    page.magic.store(MAGIC, Ordering::Release);
    Some(page)
}

#[cfg(not(windows))]
fn map() -> Option<&'static Page> {
    None
}

pub(super) fn route() -> Option<Route> {
    Route::decode((*PAGE)?.route.load(Ordering::Acquire))
}

pub(super) fn camera_route() -> Option<Route> {
    Route::decode((*PAGE)?.camera_route.load(Ordering::Acquire))
}

pub(super) fn passenger_combat() -> bool {
    (*PAGE).is_some_and(|page| page.passenger_combat.load(Ordering::Acquire) != 0)
}

pub(super) fn effective_camera_route() -> Option<Route> {
    camera_route().or_else(route)
}

fn pack(pad: PadState) -> (u64, u32) {
    let stick = |v: f32| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16 as u16;
    let trigger = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let combined = u64::from(pad.buttons & 0xFFFF)
        | (u64::from(trigger(pad.left_trigger)) << 16)
        | (u64::from(trigger(pad.right_trigger)) << 24)
        | (u64::from(stick(pad.left_x)) << 32)
        | (u64::from(stick(pad.left_y)) << 48);
    let look = u32::from(stick(pad.right_x)) | (u32::from(stick(pad.right_y)) << 16);
    (combined, look)
}

pub(super) fn exchange(pads: &[Option<PadState>; PADS]) -> (Option<Route>, Option<Route>) {
    let Some(page) = *PAGE else {
        return (None, None);
    };
    page.sequence.fetch_add(1, Ordering::SeqCst);
    let mut connected = 0;
    for (index, pad) in pads.iter().enumerate() {
        if let Some(pad) = pad {
            connected |= 1 << index;
            let (combined, look) = pack(*pad);
            page.pads[index].buttons_and_sticks.store(combined, Ordering::SeqCst);
            page.pads[index].look.store(look, Ordering::SeqCst);
        }
    }
    page.connected.store(connected, Ordering::SeqCst);
    page.sequence.fetch_add(1, Ordering::SeqCst);
    (
        Route::decode(page.route.load(Ordering::Acquire)),
        Route::decode(page.camera_route.load(Ordering::Acquire)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_only_the_selected_source_on_the_title_slot() {
        let main = PadState { buttons: 4, ..Default::default() };
        let other = PadState { buttons: 32, ..Default::default() };
        let host = [Some(main), None, Some(other), None];
        let mut pads = host;
        Route::Controller(2).apply(&mut pads);
        assert_eq!(pads, [Some(other), None, None, None]);
        for route in [Route::Keyboard, Route::Muted, Route::Controller(3)] {
            let mut pads = host;
            route.apply(&mut pads);
            assert_eq!(pads, [Some(PadState::default()), None, None, None]);
        }
    }

    #[test]
    fn serializes_the_gamepad_protocol() {
        let reading = PadState {
            buttons: 0x1020, left_trigger: 1.0, left_x: -1.0, right_y: 1.0,
            ..Default::default()
        };
        assert_eq!(pack(reading), (0x0000_8001_00ff_1020, 0x7fff_0000));
        assert_eq!(Route::decode(0), None);
        assert_eq!(Route::decode(6), Some(Route::Controller(3)));
        assert_eq!(Route::decode(7), None);
    }
}
