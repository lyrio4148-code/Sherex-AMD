//! Sherex AMD: FSR multi-frame generation (3x and 4x). AMD's runtime makes one picture to each
//! of the title's, the one halfway between two of them (`crate::fsrfg`); 3x and 4x need pictures
//! at the thirds and quarters. This pass makes them on the card from the title's own motion
//! vectors (the ones its FidelityFX upscaler is given, `crate::dlssfg`): each is the picture
//! nearest in time to it, FSR's halfway one or the title's newest, moved along the motion
//! vectors by the time between them (a backward warp, bilinear).
//!
//! The pictures are in [`crate::dlssfg`]'s order, shown at even steps of the title's frame time:
//! for 4x the quarter (from FSR's), FSR's own and the three quarters (from the title's); for 3x
//! the third and the two thirds, both from FSR's (FSR's own halfway picture is not shown).
//! `LARP_FSR_MFG=0` keeps FSR at 2x.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

/// The most frames FSR generates to one of the title's with this pass: 3 (4x).
pub(crate) const MOST: u32 = 3;

/// Whether the pass may make frames past FSR's own (`LARP_FSR_MFG`, on unless `0`).
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var("LARP_FSR_MFG").is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
    })
}

/// Where FSR's halfway picture goes among `each` generated ones: the middle one when `each` is
/// odd (2x, 4x), else one more, not shown (3x).
pub(crate) fn fsr_slot(each: usize) -> usize {
    if each % 2 == 1 { each / 2 } else { each }
}

/// How many pictures `each` generated frames need ([`fsr_slot`]'s included).
pub(crate) fn pictures(each: usize) -> usize {
    if each % 2 == 1 { each } else { each + 1 }
}

/// What the `k`th of `each` generated pictures is made from: `None` for FSR's own, else whether
/// from the title's newest picture (else FSR's) and how far to move it back along the motion
/// vectors (in frames of the title's).
pub(crate) fn source(k: usize, each: usize) -> Option<(bool, f32)> {
    let t = (k + 1) as f32 / (each + 1) as f32;
    if (t - 0.5).abs() < 1e-4 {
        return None;
    }
    let from_fsr = 0.5 - t;
    let from_title = 1.0 - t;
    if from_title.abs() <= from_fsr.abs() { Some((true, from_title)) } else { Some((false, from_fsr)) }
}

/// The pictures made, and the times the pass could not run.
pub(crate) static MADE: AtomicU64 = AtomicU64::new(0);
pub(crate) static REFUSED: AtomicU64 = AtomicU64::new(0);

const CONSTANTS: u32 = 8;
const VIEWS: u32 = 3 * 64;
const GROUP: u32 = 8;

const SHADER: &str = r#"
cbuffer C : register(b0) { uint2 Size; float2 MvToUv; uint2 VecSize; float Shift; uint Pad; };
Texture2D<float4> Src : register(t0);
Texture2D<float2> Vec : register(t1);
RWTexture2D<float4> Dst : register(u0);
SamplerState Lin : register(s0);

[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID)
{
    if (id.x >= Size.x || id.y >= Size.y) return;
    float2 uv = (float2(id.xy) + 0.5) / float2(Size);
    int2 last = int2(VecSize) - 1;
    int2 at = min(int2(uv * float2(VecSize)), last);
    // The longest motion of the 3x3 around: an edge of a moving thing keeps its motion.
    float2 mv = Vec.Load(int3(at, 0));
    float most = dot(mv, mv);
    [unroll] for (int y = -1; y <= 1; y++)
    [unroll] for (int x = -1; x <= 1; x++)
    {
        float2 m = Vec.Load(int3(clamp(at + int2(x, y), int2(0, 0), last), 0));
        float l = dot(m, m);
        if (l > most) { most = l; mv = m; }
    }
    Dst[id.xy] = Src.SampleLevel(Lin, uv - Shift * mv * MvToUv, 0);
}
"#;

#[repr(C)]
struct Params {
    size: [u32; 2],
    mv_to_uv: [f32; 2],
    vec_size: [u32; 2],
    shift: f32,
    _pad: u32,
}

struct Pass {
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
    next: AtomicU32,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

fn pass(device: &ID3D12Device) -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| match Pass::new(device) {
        Ok(p) => Some(p),
        Err(e) => {
            tracing::warn!(error = %e, "FSR multi-frame generation: its pipeline could not be made; FSR stays at 2x");
            None
        }
    })
    .as_ref()
}

impl Pass {
    fn new(device: &ID3D12Device) -> windows::core::Result<Pass> {
        use windows::core::s;
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        let range = |kind, count, at| D3D12_DESCRIPTOR_RANGE {
            RangeType: kind,
            NumDescriptors: count,
            BaseShaderRegister: 0,
            RegisterSpace: 0,
            OffsetInDescriptorsFromTableStart: at,
        };
        // t0 (the picture moved), t1 (the motion vectors), then u0.
        let ranges = [range(D3D12_DESCRIPTOR_RANGE_TYPE_SRV, 2, 0), range(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, 1, 2)];
        let params = [
            crate::host::root_param_constants(0, CONSTANTS),
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: ranges.len() as u32,
                        pDescriptorRanges: ranges.as_ptr(),
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            MaxLOD: D3D12_FLOAT32_MAX,
            ShaderRegister: 0,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            ..Default::default()
        };
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: params.len() as u32,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        let code = crate::host::compile(SHADER, s!("main"), s!("cs_5_1"))?;
        // SAFETY: the descriptions point at live parameters, ranges, sampler and code; the
        // blob's bytes are used before it is dropped.
        unsafe {
            let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
            D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)?;
            let blob = blob.ok_or_else(windows::core::Error::empty)?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let root: ID3D12RootSignature = device.CreateRootSignature(0, bytes)?;
            let pipeline = device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            })?;
            let views: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: kind,
                NumDescriptors: VIEWS,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })?;
            tracing::info!("FSR multi-frame generation: the layer's pass for 3x and 4x is ready (LARP_FSR_MFG=0 keeps 2x)");
            Ok(Pass {
                cpu: views.GetCPUDescriptorHandleForHeapStart().ptr,
                gpu: views.GetGPUDescriptorHandleForHeapStart().ptr,
                step: device.GetDescriptorHandleIncrementSize(kind),
                views,
                next: AtomicU32::new(0),
                root,
                pipeline,
            })
        }
    }
}

/// A shader-readable format for a texture of `format` (a typeless one read as its float or unorm
/// kind).
fn readable(format: DXGI_FORMAT) -> DXGI_FORMAT {
    match format {
        DXGI_FORMAT_R16G16_TYPELESS => DXGI_FORMAT_R16G16_FLOAT,
        DXGI_FORMAT_R32G32_TYPELESS => DXGI_FORMAT_R32G32_FLOAT,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => DXGI_FORMAT_R16G16B16A16_FLOAT,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => DXGI_FORMAT_R10G10B10A2_UNORM,
        DXGI_FORMAT_R8G8B8A8_TYPELESS => DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_B8G8R8A8_TYPELESS => DXGI_FORMAT_B8G8R8A8_UNORM,
        other => other,
    }
}

/// What one frame gives the pass.
pub(crate) struct Frame<'a> {
    /// FSR's halfway picture, in `UNORDERED_ACCESS` (left so).
    pub fsr: &'a ID3D12Resource,
    /// The title's newest picture, in `NON_PIXEL_SHADER_RESOURCE`.
    pub title: &'a ID3D12Resource,
    /// The frame's motion vectors (our copy), in `NON_PIXEL_SHADER_RESOURCE`.
    pub vectors: &'a ID3D12Resource,
    /// The part of the motion vector texture the frame uses.
    pub vectors_size: [u32; 2],
    /// The motion vectors' scale to pixels, as given to FSR.
    pub vectors_scale: [f32; 2],
    pub size: [u32; 2],
    pub format: DXGI_FORMAT,
}

/// Makes the generated pictures past FSR's own (`generated`, in `UNORDERED_ACCESS`, left so) on
/// `list`. `false`: not made (the caller shows only FSR's, as 2x).
pub(crate) fn record(list: &ID3D12GraphicsCommandList, f: &Frame, generated: &[ID3D12Resource], each: usize) -> bool {
    let Some(host) = crate::host::host() else { return false };
    let Some(pass) = pass(&host.device) else {
        REFUSED.fetch_add(1, Relaxed);
        return false;
    };
    // An sRGB picture has no typed UAV of its own format: FSR's alone is shown (2x).
    let srgb = matches!(
        f.format,
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8X8_UNORM_SRGB
    );
    if srgb || f.vectors_size[0] == 0 || f.vectors_size[1] == 0 || f.size[0] == 0 || f.size[1] == 0 {
        REFUSED.fetch_add(1, Relaxed);
        return false;
    }
    // As Streamline is given them: the upscaler's scale (to pixels of the vectors' texture,
    // 0 meaning 1) over the part of it in use.
    let scale = |v: f32| if v == 0.0 { 1.0 } else { v };
    let mv_to_uv = [
        scale(f.vectors_scale[0]) / f.vectors_size[0] as f32,
        scale(f.vectors_scale[1]) / f.vectors_size[1] as f32,
    ];
    // SAFETY: live resources.
    let vectors_format = readable(unsafe { f.vectors.GetDesc() }.Format);
    let picture_format = readable(f.format);
    let srv = |format| D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: format,
        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
            Texture2D: D3D12_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1, ..Default::default() },
        },
    };
    let uav = D3D12_UNORDERED_ACCESS_VIEW_DESC {
        Format: picture_format,
        ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
        Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV { MipSlice: 0, PlaneSlice: 0 } },
    };
    let fsr_to_read = crate::host::transition(
        f.fsr,
        D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
        D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
    );
    let fsr_back = crate::host::transition(
        f.fsr,
        D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
        D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
    );
    // SAFETY: an open list; slots of our heap; the resources live through the list (the caller
    // retires them with it); our heap, root signature and pipeline live for the process.
    unsafe {
        list.ResourceBarrier(&[fsr_to_read]);
        list.SetDescriptorHeaps(&[Some(pass.views.clone())]);
        list.SetComputeRootSignature(&pass.root);
        list.SetPipelineState(&pass.pipeline);
        for (k, out) in generated.iter().enumerate().take(each) {
            let Some((from_title, shift)) = source(k, each) else { continue };
            let slot = pass.next.fetch_add(1, Relaxed) % (VIEWS / 3) * 3;
            let cpu = |at: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: pass.cpu + ((slot + at) * pass.step) as usize };
            let src = if from_title { f.title } else { f.fsr };
            host.device.CreateShaderResourceView(src, Some(&srv(picture_format)), cpu(0));
            host.device.CreateShaderResourceView(f.vectors, Some(&srv(vectors_format)), cpu(1));
            host.device.CreateUnorderedAccessView(out, None::<&ID3D12Resource>, Some(&uav), cpu(2));
            let params = Params {
                size: f.size,
                mv_to_uv,
                vec_size: f.vectors_size,
                shift,
                _pad: 0,
            };
            list.SetComputeRoot32BitConstants(0, CONSTANTS, (&raw const params).cast(), 0);
            list.SetComputeRootDescriptorTable(1, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: pass.gpu + u64::from(slot * pass.step) });
            list.Dispatch(f.size[0].div_ceil(GROUP), f.size[1].div_ceil(GROUP), 1);
            MADE.fetch_add(1, Relaxed);
        }
        list.ResourceBarrier(&[fsr_back]);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_and_sources_for_2x_3x_4x() {
        // 2x: FSR's only.
        assert_eq!((fsr_slot(1), pictures(1)), (0, 1));
        assert_eq!(source(0, 1), None);
        // 3x: thirds from FSR's halfway one, which is not shown.
        assert_eq!((fsr_slot(2), pictures(2)), (2, 3));
        let (title, shift) = source(0, 2).unwrap();
        assert!(!title && (shift - 1.0 / 6.0).abs() < 1e-5);
        let (title, shift) = source(1, 2).unwrap();
        assert!(!title && (shift + 1.0 / 6.0).abs() < 1e-5);
        // 4x: the quarter from FSR's, FSR's own, the three quarters from the title's.
        assert_eq!((fsr_slot(3), pictures(3)), (1, 3));
        let (title, shift) = source(0, 3).unwrap();
        assert!(!title && (shift - 0.25).abs() < 1e-5);
        assert_eq!(source(1, 3), None);
        let (title, shift) = source(2, 3).unwrap();
        assert!(title && (shift - 0.25).abs() < 1e-5);
    }

    #[test]
    fn the_shader_compiles() {
        use windows::core::s;
        crate::host::compile(SHADER, s!("main"), s!("cs_5_1")).expect("the FSR multi-frame shader compiles");
    }
}
