//! VkImageFormatListCreateInfo for render targets RADV can compress (DCC), and the check that views stay in it.
//!
//! Why: every image is MUTABLE_FORMAT. On GFX10.3 (RX 6800, RADV 26.3) a MUTABLE_FORMAT image gets DCC only with a
//! format list whose every entry is DCC-compatible with the image format (mesa radv_image.c
//! `radv_use_dcc_for_image_early`, radv_formats.c `radv_dcc_formats_compatible`: same channels, swizzle, bit sizes
//! and float-ness; UNORM/SNORM/UINT/SINT/SRGB mix). Without a list there is no DCC on any target
//! (vktory-data/dcc-check.md: 0 of 375 targets over 512x512). GFX12 needs no list.
//!
//! What the list holds: the image's format plus its same-family siblings that the device can render to
//! (`family`). The rules for which images get one (`wants_list`) are RADV's own, so an image RADV would not
//! compress is left exactly as before (no list, any view format).
//!
//! The view rule: a view format outside the image's list is invalid Vulkan (VUID-VkImageViewCreateInfo-pNext-01585)
//! and, on a compressed image, a view RADV cannot decompress for. The census (dcc-check.md result 3) found no
//! such view on any image that gets a list, so a hit is a new case: `check_view` raises a rule-9 error
//! (`fail`: logged in full the first 16 times, counted, `VKB_STRICT=1` aborts) and keeps today's behaviour (the
//! view is made as asked; the run is flagged, not repaired: no console behaviour is quoted for a clamp).
//!
//! Switch `VKB_DCC_LIST` (ab; owner: perf/rdna2-fixes; reason: A/B for the DCC gain and an escape hatch if a view
//! format outside a list shows up; removed when the gain is confirmed on the target GPUs and the mismatch count
//! stays 0 over a full playthrough, then the list becomes plain code). `0` = no lists, as before.
use crate::*;
use ash::vk::Format as F;

pub(crate) fn enabled() -> bool {
    crate::envc!("VKB_DCC_LIST").map_or(true, |v| v.trim() != "0")
}

/// The formats RADV treats as one DCC family with `f` (the image format included), widest list first.
/// Empty for a format without a family worth a list.
pub(crate) fn family(f: F) -> &'static [F] {
    match f {
        F::R8G8B8A8_UNORM | F::R8G8B8A8_SNORM | F::R8G8B8A8_UINT | F::R8G8B8A8_SINT | F::R8G8B8A8_SRGB => {
            &[F::R8G8B8A8_UNORM, F::R8G8B8A8_SRGB, F::R8G8B8A8_UINT, F::R8G8B8A8_SNORM, F::R8G8B8A8_SINT]
        }
        F::B8G8R8A8_UNORM | F::B8G8R8A8_SNORM | F::B8G8R8A8_UINT | F::B8G8R8A8_SINT | F::B8G8R8A8_SRGB => {
            &[F::B8G8R8A8_UNORM, F::B8G8R8A8_SRGB, F::B8G8R8A8_UINT, F::B8G8R8A8_SNORM, F::B8G8R8A8_SINT]
        }
        F::R8G8_UNORM | F::R8G8_SNORM | F::R8G8_UINT | F::R8G8_SINT => &[F::R8G8_UNORM, F::R8G8_UINT, F::R8G8_SNORM, F::R8G8_SINT],
        F::R8_UNORM | F::R8_SNORM | F::R8_UINT | F::R8_SINT => &[F::R8_UNORM, F::R8_UINT, F::R8_SNORM, F::R8_SINT],
        F::R16G16B16A16_UNORM | F::R16G16B16A16_SNORM | F::R16G16B16A16_UINT | F::R16G16B16A16_SINT => {
            &[F::R16G16B16A16_UNORM, F::R16G16B16A16_UINT, F::R16G16B16A16_SNORM, F::R16G16B16A16_SINT]
        }
        F::R16G16B16A16_SFLOAT => &[F::R16G16B16A16_SFLOAT],
        F::R16G16_UNORM | F::R16G16_SNORM | F::R16G16_UINT | F::R16G16_SINT => &[F::R16G16_UNORM, F::R16G16_UINT, F::R16G16_SNORM, F::R16G16_SINT],
        F::R16G16_SFLOAT => &[F::R16G16_SFLOAT],
        F::R16_UNORM | F::R16_SNORM | F::R16_UINT | F::R16_SINT => &[F::R16_UNORM, F::R16_UINT, F::R16_SNORM, F::R16_SINT],
        F::R16_SFLOAT => &[F::R16_SFLOAT],
        F::R32G32B32A32_UINT | F::R32G32B32A32_SINT => &[F::R32G32B32A32_UINT, F::R32G32B32A32_SINT],
        F::R32G32B32A32_SFLOAT => &[F::R32G32B32A32_SFLOAT],
        F::R32G32_UINT | F::R32G32_SINT => &[F::R32G32_UINT, F::R32G32_SINT],
        F::R32G32_SFLOAT => &[F::R32G32_SFLOAT],
        F::R32_UINT | F::R32_SINT => &[F::R32_UINT, F::R32_SINT],
        F::R32_SFLOAT => &[F::R32_SFLOAT],
        F::A2B10G10R10_UNORM_PACK32 | F::A2B10G10R10_SNORM_PACK32 | F::A2B10G10R10_UINT_PACK32 | F::A2B10G10R10_SINT_PACK32 => {
            &[F::A2B10G10R10_UNORM_PACK32, F::A2B10G10R10_UINT_PACK32, F::A2B10G10R10_SNORM_PACK32, F::A2B10G10R10_SINT_PACK32]
        }
        F::B10G11R11_UFLOAT_PACK32 => &[F::B10G11R11_UFLOAT_PACK32],
        F::R5G6B5_UNORM_PACK16 => &[F::R5G6B5_UNORM_PACK16],
        F::A1R5G5B5_UNORM_PACK16 => &[F::A1R5G5B5_UNORM_PACK16],
        _ => &[],
    }
}

/// Whether RADV (GFX10.3 rules, `radv_use_dcc_for_image_early`) could compress an image of this shape: a colour
/// target of more than 512x512 (or MSAA), not an array with mips, and not an atomic-capable format with STORAGE
/// (R32_UINT/R32_SINT; vkback enables no float atomics, so R32_SFLOAT is fine).
pub(crate) fn wants_list(fmt: F, usage: vk::ImageUsageFlags, ty: vk::ImageType, extent: vk::Extent3D, mips: u32, layers: u32, samples: u32) -> bool {
    usage.contains(vk::ImageUsageFlags::COLOR_ATTACHMENT)
        && ty == vk::ImageType::TYPE_2D
        && (samples > 1 || u64::from(extent.width) * u64::from(extent.height) > 512 * 512)
        && !(layers > 1 && mips > 1)
        && !(usage.contains(vk::ImageUsageFlags::STORAGE) && matches!(fmt, F::R32_UINT | F::R32_SINT))
        && !family(fmt).is_empty()
}

impl VulkanBackend {
    /// The list for a new image (None: no list, the image is made as before). Entries the device cannot render to
    /// are left out (RADV: every entry must be a colour-buffer format); the image format itself is always first.
    pub(crate) fn dcc_list(&mut self, fmt: F, usage: vk::ImageUsageFlags, ty: vk::ImageType, extent: vk::Extent3D, mips: u32, layers: u32, samples: u32) -> Option<Vec<F>> {
        if !enabled() || !wants_list(fmt, usage, ty, extent, mips, layers, samples) {
            return None;
        }
        let mut list = vec![fmt];
        for &s in family(fmt) {
            if s != fmt && !list.contains(&s) {
                let feats = unsafe { self.d.instance.get_physical_device_format_properties(self.d.phys, s) }.optimal_tiling_features;
                if feats.contains(vk::FormatFeatureFlags::COLOR_ATTACHMENT) {
                    list.push(s);
                }
            }
        }
        Some(list)
    }

    /// A view of `image` in `fmt` is about to be made: outside the image's list it is a rule-9 error (module doc).
    pub(crate) fn check_view(&mut self, image: vk::Image, fmt: F, what: &'static str) {
        if let Some(list) = self.life.fmt_lists.get(&image) {
            if !list.contains(&fmt) {
                let list = list.clone();
                self.fail("view format outside the image's DCC format list (VKB_DCC_LIST=0 turns the lists off)", || format!("{what} view {fmt:?} of image {image:?}, list {list:?}"));
            }
        }
    }
}

impl VulkanBackend {
    /// The target view of `attach_view`, checked against the image's list first.
    pub(crate) fn make_target_view(&mut self, image: vk::Image, fmt: F, ci: &vk::ImageViewCreateInfo) -> Result<vk::ImageView, String> {
        self.check_view(image, fmt, "target");
        unsafe { self.d.dev.create_image_view(ci, None) }.map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ext(w: u32, h: u32) -> vk::Extent3D {
        vk::Extent3D { width: w, height: h, depth: 1 }
    }
    const RT: vk::ImageUsageFlags = vk::ImageUsageFlags::COLOR_ATTACHMENT;

    #[test]
    fn families_contain_their_members_and_stay_in_one_class() {
        for f in [F::R8G8B8A8_UINT, F::B8G8R8A8_SRGB, F::R16G16B16A16_SFLOAT, F::R16_UINT, F::A2B10G10R10_UNORM_PACK32, F::R32_SFLOAT] {
            assert!(family(f).contains(&f), "{f:?}");
        }
        // float-ness separates (radv_dcc_formats_compatible)
        assert!(!family(F::R16G16B16A16_UINT).contains(&F::R16G16B16A16_SFLOAT));
        assert!(!family(F::R32_UINT).contains(&F::R32_SFLOAT));
        // swizzle separates
        assert!(!family(F::R8G8B8A8_UNORM).contains(&F::B8G8R8A8_UNORM));
        assert!(family(F::D32_SFLOAT).is_empty());
    }

    #[test]
    fn radv_rules_decide_who_gets_a_list() {
        let t2 = vk::ImageType::TYPE_2D;
        assert!(wants_list(F::R8G8B8A8_UINT, RT, t2, ext(2560, 1440), 1, 1, 1));
        assert!(!wants_list(F::R8G8B8A8_UINT, RT, t2, ext(512, 512), 1, 1, 1), "area must exceed 512x512");
        assert!(wants_list(F::R8G8B8A8_UINT, RT, t2, ext(256, 256), 1, 1, 4), "MSAA");
        assert!(!wants_list(F::R8G8B8A8_UINT, RT, t2, ext(2560, 1440), 2, 2, 1), "array with mips");
        assert!(!wants_list(F::R32_UINT, RT | vk::ImageUsageFlags::STORAGE, t2, ext(2560, 1440), 1, 1, 1), "atomic format with storage");
        assert!(wants_list(F::R32_UINT, RT, t2, ext(2560, 1440), 1, 1, 1));
        assert!(!wants_list(F::R8G8B8A8_UINT, vk::ImageUsageFlags::SAMPLED, t2, ext(2560, 1440), 1, 1, 1), "not a target");
    }
}
