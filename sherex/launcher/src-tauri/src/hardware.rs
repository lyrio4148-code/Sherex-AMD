use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub gpu: Option<String>,
    vram_bytes: Option<usize>,
    logical_cores: usize,
    os: String,
}

/// SHEREXXX 3.0.28: the PC's cards, the one the game runs on first: the most memory of its own, as Windows orders them
/// for speed where two have the same. Windows' order alone gave the processor's graphics (or its own basic driver) on
/// PCs where the engine then ran on an RX 6900 XT or an RX 6600: the launcher set the game up for a card of 0 GB. Left
/// out: what draws in software, Microsoft's basic and remote drivers, and screens with no card behind them (Parsec).
#[cfg(windows)]
pub fn cards() -> Vec<(windows::Win32::Graphics::Dxgi::IDXGIAdapter1, windows::Win32::Graphics::Dxgi::DXGI_ADAPTER_DESC1)> {
    use windows::{
        Win32::Graphics::Dxgi::{
            CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, IDXGIAdapter1, IDXGIFactory1,
            IDXGIFactory6,
        },
        core::Interface,
    };
    // SAFETY: DXGI calls on a live factory and the adapters it gives; DXGI fills each descriptor.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return Vec::new() };
        let preferred = factory.cast::<IDXGIFactory6>().ok();
        let mut cards: Vec<_> = (0..)
            .map_while(|index| match &preferred {
                Some(f) => f.EnumAdapterByGpuPreference::<IDXGIAdapter1>(index, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE).ok(),
                None => factory.EnumAdapters1(index).ok(),
            })
            .filter_map(|adapter| adapter.GetDesc1().ok().map(|desc| (adapter, desc)))
            .filter(|(_, desc)| {
                desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 && is_card(desc.VendorId, desc.DedicatedVideoMemory)
            })
            .collect();
        cards.sort_by_key(|(_, desc)| std::cmp::Reverse(desc.DedicatedVideoMemory));
        cards
    }
}

/// Not Microsoft's (0x1414), and one of the three makers or something with memory of its own.
#[cfg(any(windows, test))]
fn is_card(vendor: u32, memory: usize) -> bool {
    vendor != 0x1414 && (memory > 0 || matches!(vendor, 0x10de | 0x1002 | 0x8086))
}

#[test]
fn only_real_cards_count() {
    assert!(is_card(0x1002, 8573157376) && is_card(0x8086, 0));
    assert!(!is_card(0x1414, 0) && !is_card(0x1414, 128 << 20) && !is_card(0x1ab8, 0));
}

#[cfg(windows)]
pub fn detect() -> Hardware {
    use windows::{
        Wdk::System::SystemServices::RtlGetVersion, Win32::System::SystemInformation::OSVERSIONINFOW,
    };

    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    let adapter = cards().into_iter().next().map(|(_, desc)| desc);
    // SAFETY: ntdll fills the sized version structure.
    let os = if unsafe { RtlGetVersion(&mut version) }.is_ok() {
        let name = if version.dwBuildNumber >= 22000 {
            "Windows 11"
        } else {
            "Windows"
        };
        format!(
            "{name} · {}.{}.{}",
            version.dwMajorVersion, version.dwMinorVersion, version.dwBuildNumber
        )
    } else {
        "Windows".into()
    };
    Hardware {
        gpu: adapter.as_ref().map(|desc| {
            String::from_utf16_lossy(&desc.Description)
                .trim_end_matches('\0')
                .to_owned()
        }),
        vram_bytes: adapter.map(|desc| desc.DedicatedVideoMemory),
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        os,
    }
}

impl Hardware {
    /// Sherex AMD: the card's own memory in bytes (0 when DXGI gives none).
    pub fn vram(&self) -> usize {
        self.vram_bytes.unwrap_or(0)
    }

    /// Sherex AMD 1.16.28: the PC's logical processors.
    pub fn logical_cores(&self) -> usize {
        self.logical_cores
    }
}

/// Sherex AMD 1.16.28: the PC's memory in bytes (0 when Windows gives none).
#[cfg(windows)]
pub fn total_ram() -> u64 {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: a sized structure the call fills.
    match unsafe { GlobalMemoryStatusEx(&mut status) } {
        Ok(()) => status.ullTotalPhys,
        Err(_) => 0,
    }
}

#[cfg(not(windows))]
pub fn total_ram() -> u64 {
    0
}

/// Sherex AMD: the first hardware adapter's vendor, device and user-mode driver version
/// (`vendor:device:driver`), for knowing when prepared pipelines go stale (a driver update).
/// Empty when DXGI gives none.
#[cfg(windows)]
pub fn gpu_driver_identity() -> String {
    use windows::{
        Win32::Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIDevice, IDXGIFactory1},
        core::Interface,
    };
    // SAFETY: DXGI calls on a live factory and the adapters it enumerates.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return String::new() };
        for index in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(index) else { break };
            let Ok(desc) = adapter.GetDesc1() else { continue };
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let driver = adapter.CheckInterfaceSupport(&IDXGIDevice::IID).unwrap_or(0) as u64;
            return format!(
                "{:04x}:{:04x}:{}.{}.{}.{}",
                desc.VendorId,
                desc.DeviceId,
                driver >> 48,
                (driver >> 32) & 0xFFFF,
                (driver >> 16) & 0xFFFF,
                driver & 0xFFFF
            );
        }
        String::new()
    }
}

#[cfg(not(windows))]
pub fn gpu_driver_identity() -> String {
    String::new()
}

#[cfg(not(windows))]
pub fn detect() -> Hardware {
    Hardware {
        gpu: None,
        vram_bytes: None,
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        os: std::env::consts::OS.to_owned(),
    }
}
