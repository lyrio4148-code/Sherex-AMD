//! Sherex (test 141): the AMD driver's own card memory at a high residency priority
//! (`SHEREX_DRIVER_PRIORITY`, `0` turns it off).
//!
//! The AMD driver makes its internal blocks (the shaders' scratch, the pipelines' code) with no priority: 0,
//! under even `D3D12_RESIDENCY_PRIORITY_MINIMUM`. So when the card has no room left, or another program
//! (dwm) asks for some, Windows sends those to the PC's memory first, and does not bring the scratch back
//! when there is room again. Every shader that spills then works over the bus: in the two hospital captures
//! (139 and 140) 161 of the scratch's 171 MB were in the PC's memory with the frame stuck at ~150 ms, and in
//! `ferramentas/teste-vram`, without the game, the same dispatch took 1,457 ms instead of 70, also after
//! 1 GB of the card was let go. Made at HIGH it stayed on the card through the same squeeze, at 70 ms.
//!
//! D3D12 has no call for the priority of what the driver makes, so the priority goes in where the request
//! leaves for the system: `NtGdiDdDDICreateAllocation` (win32u), which the runtime and the driver both use in
//! this process. Only blocks outside a D3D12 resource or heap that ask for no priority are changed.

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

/// `D3D12_RESIDENCY_PRIORITY_HIGH`, as the alias pool's.
const HIGH: u32 = 0xa001_0000;
/// A 64-bit system call's first 16 bytes: `mov r10, rcx`, `mov eax, <number>`, `test byte [0x7ffe0308], 1`.
const STUB: usize = 16;

/// `D3DKMT_CREATEALLOCATION`, as far as it is read here.
#[repr(C)]
struct CreateAllocation {
    device: u32,
    resource: u32,
    global_share: u32,
    runtime_data: *const c_void,
    runtime_data_size: u32,
    driver_data: *const c_void,
    driver_data_size: u32,
    count: u32,
    /// The system call always takes the second form: `D3DKMTCreateAllocation` turns the first into it.
    allocations: *mut AllocationInfo2,
    flags: u32,
}

/// `D3DDDI_ALLOCATIONINFO2`.
#[repr(C)]
struct AllocationInfo2 {
    handle: u32,
    section: *const c_void,
    driver_data: *const c_void,
    driver_data_size: u32,
    source: u32,
    flags: u32,
    gpu_address: u64,
    priority: u32,
    reserved: [u64; 5],
}

const _: () = assert!(std::mem::size_of::<AllocationInfo2>() == 96);
const _: () = assert!(std::mem::offset_of!(AllocationInfo2, priority) == 48);
const _: () = assert!(std::mem::offset_of!(CreateAllocation, count) == 44);
const _: () = assert!(std::mem::offset_of!(CreateAllocation, allocations) == 48);
const _: () = assert!(std::mem::offset_of!(CreateAllocation, flags) == 56);

type Call = unsafe extern "system" fn(*mut c_void) -> i32;

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static RAISED: AtomicU64 = AtomicU64::new(0);
/// The newest block raised (device, then handle in the low half), to ask the system what it holds for it.
/// (The first, until test 142: let go early, its handle then named a D3D12 heap and read back as NORMAL.)
static NEWEST: AtomicU64 = AtomicU64::new(0);

/// Gives the blocks of `request` that ask for no priority ours, and says how many.
///
/// # Safety
/// `request` is a system call's argument: `allocations` holds `count` entries.
unsafe fn raise(request: &CreateAllocation) -> usize {
    // A D3D12 resource or heap (the runtime sets its priority), or memory with nothing to change.
    if request.flags & 1 != 0 || request.resource != 0 || request.allocations.is_null() {
        return 0;
    }
    // SAFETY: as the caller says.
    let blocks = unsafe { std::slice::from_raw_parts_mut(request.allocations, request.count as usize) };
    let mut raised = 0;
    for block in blocks.iter_mut().filter(|block| block.priority == 0) {
        block.priority = HIGH;
        raised += 1;
    }
    raised
}

unsafe extern "system" fn create_allocation(argument: *mut c_void) -> i32 {
    // SAFETY: the original call is set before the system call is turned here, and the argument is its own.
    unsafe {
        let original = std::mem::transmute::<usize, Call>(ORIGINAL.load(Relaxed));
        if argument.is_null() {
            return original(argument);
        }
        let raised = raise(&*argument.cast::<CreateAllocation>());
        let status = original(argument);
        if raised != 0 && status >= 0 {
            RAISED.fetch_add(raised as u64, Relaxed);
            let request = &*argument.cast::<CreateAllocation>();
            NEWEST.store(u64::from(request.device) << 32 | u64::from((*request.allocations).handle), Relaxed);
        }
        status
    }
}

/// `jmp [rip]` to `target`.
fn jump(target: usize) -> [u8; 14] {
    let mut code = [0; 14];
    code[..2].copy_from_slice(&[0xff, 0x25]);
    code[6..].copy_from_slice(&(target as u64).to_le_bytes());
    code
}

/// Whether `code` is a system call as Windows makes it: anything else (another program's hook, Wine) stays
/// untouched.
fn is_system_call(code: &[u8; STUB]) -> bool {
    code[..4] == [0x4c, 0x8b, 0xd1, 0xb8] && code[8..] == [0xf6, 0x04, 0x25, 0x08, 0x03, 0xfe, 0x7f, 0x01]
}

#[cfg(windows)]
fn system_call(name: &std::ffi::CStr) -> Option<usize> {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
    // SAFETY: plain calls with NUL-terminated names; win32u is part of the system and stays loaded.
    unsafe {
        let library = LoadLibraryA(c"win32u.dll".as_ptr().cast());
        if library.is_null() {
            return None;
        }
        GetProcAddress(library, name.as_ptr().cast()).map(|call| call as usize)
    }
}

#[cfg(windows)]
fn hook() -> Result<(), &'static str> {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_READWRITE, VirtualAlloc, VirtualProtect,
    };
    let call = system_call(c"NtGdiDdDDICreateAllocation").ok_or("the system call is not there")?;
    // SAFETY: `call` is a function of win32u, whose first 16 bytes are checked to be a system call's before
    // anything is written; the copy ends in a jump to the rest of it, which only needs the flags the copied
    // `test` left. Runs before the first device, when nothing makes card memory yet.
    unsafe {
        let code: [u8; STUB] = std::ptr::read_unaligned(call as *const [u8; STUB]);
        if !is_system_call(&code) {
            return Err("the system call has another form (hooked already?)");
        }
        let copy = VirtualAlloc(std::ptr::null(), 64, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE).cast::<u8>();
        if copy.is_null() {
            return Err("no memory for the copy of the system call");
        }
        std::ptr::copy_nonoverlapping(code.as_ptr(), copy, STUB);
        std::ptr::copy_nonoverlapping(jump(call + STUB).as_ptr(), copy.add(STUB), 14);
        let mut before = 0;
        if VirtualProtect(copy.cast(), 64, PAGE_EXECUTE_READ, &mut before) == 0 {
            return Err("the copy of the system call may not run");
        }
        ORIGINAL.store(copy as usize, std::sync::atomic::Ordering::SeqCst);
        if VirtualProtect(call as *const c_void, STUB, PAGE_EXECUTE_READWRITE, &mut before) == 0 {
            return Err("the system call may not be changed");
        }
        let ours = jump(create_allocation as *const () as usize);
        std::ptr::copy_nonoverlapping(ours.as_ptr(), call as *mut u8, ours.len());
        VirtualProtect(call as *const c_void, STUB, before, &mut before);
    }
    Ok(())
}

/// Turns the driver's requests for card memory here, once, before the first device of an AMD card.
#[cfg(windows)]
pub(crate) fn install() {
    static ON: OnceLock<bool> = OnceLock::new();
    static DONE: std::sync::Once = std::sync::Once::new();
    if !crate::perf_flags::env_bool(&ON, "SHEREX_DRIVER_PRIORITY", "the driver's own card memory at a high priority") {
        return;
    }
    DONE.call_once(|| match hook() {
        Ok(()) => tracing::info!("card memory: the driver's own blocks are made at a high priority (SHEREX_DRIVER_PRIORITY)"),
        Err(why) => tracing::warn!(why, "card memory: the driver's own blocks keep the driver's priority"),
    });
}

/// How many of the driver's blocks were raised, and the priority the system says the newest one has.
pub(crate) fn raised() -> (u64, Option<u32>) {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct GetPriority {
            device: u32,
            resource: u32,
            handles: *const u32,
            count: u32,
            priorities: *mut u32,
        }
        let count = RAISED.load(Relaxed);
        let newest = NEWEST.load(Relaxed);
        let (device, handle) = ((newest >> 32) as u32, newest as u32);
        if handle != 0
            && let Some(call) = system_call(c"NtGdiDdDDIGetAllocationPriority")
        {
            let mut priority = 0;
            let mut request =
                GetPriority { device, resource: 0, handles: &handle, count: 1, priorities: &mut priority };
            // SAFETY: a query of one handle that fills `priority`; a handle let go since is refused.
            let status = unsafe { std::mem::transmute::<usize, Call>(call)((&raw mut request).cast()) };
            return (count, (status >= 0).then_some(priority));
        }
        (count, None)
    }
    #[cfg(not(windows))]
    (RAISED.load(Relaxed), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(priority: u32) -> AllocationInfo2 {
        // SAFETY: plain numbers and pointers, all valid as zero.
        AllocationInfo2 { priority, ..unsafe { std::mem::zeroed() } }
    }

    #[test]
    fn only_the_drivers_blocks_with_no_priority_are_raised() {
        let run = |resource: u32, flags: u32, before: [u32; 3]| {
            let mut blocks = before.map(block);
            // SAFETY: as above.
            let request = CreateAllocation {
                resource,
                flags,
                count: 3,
                allocations: blocks.as_mut_ptr(),
                ..unsafe { std::mem::zeroed() }
            };
            // SAFETY: three blocks, as `count` says.
            let raised = unsafe { raise(&request) };
            (raised, blocks.map(|block| block.priority))
        };
        // The driver's own (seen with flag 0x4000, zeroed): only those that ask for nothing.
        assert_eq!(run(0, 0x4000, [0, 0x7800_0000, 0]), (2, [HIGH, 0x7800_0000, HIGH]));
        // A D3D12 resource or heap, or a block added to one: the runtime's business.
        assert_eq!(run(0, 0x4001, [0, 0, 0]), (0, [0, 0, 0]));
        assert_eq!(run(7, 0x4000, [0, 0, 0]), (0, [0, 0, 0]));
    }

    #[test]
    fn a_hooked_system_call_is_left_alone() {
        let clean = [0x4c, 0x8b, 0xd1, 0xb8, 0xc7, 0x11, 0, 0, 0xf6, 0x04, 0x25, 0x08, 0x03, 0xfe, 0x7f, 0x01];
        assert!(is_system_call(&clean));
        let mut hooked = clean;
        hooked[..5].copy_from_slice(&[0xe9, 1, 2, 3, 4]);
        assert!(!is_system_call(&hooked));
        assert_eq!(jump(0x1122_3344_5566_7788)[6..], [0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11]);
    }

    /// On a card: the hook goes in, a device still works after it, and a block of the driver's reads back HIGH
    /// (AMD; the NVIDIA driver may give priorities of its own).
    #[test]
    #[ignore = "needs a D3D12 card"]
    #[cfg(windows)]
    fn the_system_takes_the_priority() {
        use windows::Win32::Graphics::{Direct3D::D3D_FEATURE_LEVEL_12_0, Direct3D12::*};
        hook().expect("the system call as Windows makes it");
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: plain creation calls on the default adapter.
        unsafe {
            D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device).expect("D3D12 device");
            let device = device.unwrap();
            let _queue: ID3D12CommandQueue = device
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
                .expect("queue");
            let (count, priority) = raised();
            assert!(count > 0, "the driver made nothing of its own");
            assert_eq!(priority, Some(HIGH));
        }
    }
}
