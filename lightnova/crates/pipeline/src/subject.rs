//! The Subject and Background masks with a trained model (`nova-matte`), when one is installed
//! beside the app. The matte joins the source's own [`Mattes`]; without a model, or when the
//! file carries a person matte, nothing changes.

use std::sync::Arc;

use lightnova_develop::{DevelopSettings, MaskShape};
use lightnova_raster::Rgb32f;

use crate::masks::Mattes;

/// Whether any mask in `s` needs to know where the subject is.
fn wanted(s: &DevelopSettings) -> bool {
    s.masks.iter().flat_map(|m| &m.components).any(|c| matches!(c.shape, MaskShape::Subject | MaskShape::Background))
}

/// `mattes` plus the model's subject matte of `src`, when the settings ask for one.
pub(crate) fn with_subject(mattes: Option<Arc<Mattes>>, src: &Rgb32f, s: &DevelopSettings) -> Option<Arc<Mattes>> {
    if !wanted(s) || mattes.as_ref().is_some_and(|m| m.has_person()) {
        return mattes;
    }
    match model::subject(src) {
        Some(matte) => {
            let mut all = mattes.as_deref().cloned().unwrap_or_default();
            all.push(crate::masks::MatteKind::Subject, (*matte).clone());
            Some(Arc::new(all))
        }
        None => mattes,
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod model {
    use std::collections::VecDeque;
    use std::hash::{DefaultHasher, Hash, Hasher};
    use std::sync::{Arc, Mutex};

    use lightnova_raster::{Image, Rgb32f};

    /// Long edge of the picture given to the model (it reads 1024 × 1024).
    const EDGE: usize = 1024;
    /// Mattes kept: a photo is planned again on every edit, at a few source sizes.
    const KEPT: usize = 12;

    /// Recently computed mattes by source fingerprint, newest first.
    type Cache = VecDeque<(u64, Arc<Image<u8>>)>;

    pub(super) fn subject(src: &Rgb32f) -> Option<Arc<Image<u8>>> {
        static CACHE: Mutex<Cache> = Mutex::new(VecDeque::new());
        if src.width < 4 || src.height < 4 || src.width.checked_mul(src.height) != Some(src.data.len()) {
            return None;
        }
        let model = nova_matte::Matte::shared()?.ok()?;
        let key = fingerprint(src);
        // Held while computing, so concurrent renders of one photo run the model once.
        let mut cache = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, matte)) = cache.iter().find(|(k, _)| *k == key) {
            return Some(matte.clone());
        }
        let (pixels, width, height) = super::display_copy(src, EDGE);
        let alpha = model.alpha(&pixels, width, height).ok()?;
        let data = alpha.iter().map(|a| (a * 255.0).round().clamp(0.0, 255.0) as u8).collect();
        let matte = Arc::new(Image { width, height, data });
        cache.truncate(KEPT - 1);
        cache.push_front((key, matte.clone()));
        Some(matte)
    }

    /// The size and a grid of samples: cheap enough for every plan.
    fn fingerprint(src: &Rgb32f) -> u64 {
        let mut h = DefaultHasher::new();
        (src.width, src.height).hash(&mut h);
        for p in src.data.iter().step_by((src.data.len() / 4096).max(1)) {
            p.map(f32::to_bits).hash(&mut h);
        }
        h.finish()
    }
}

#[cfg(target_arch = "wasm32")]
mod model {
    pub(super) fn subject(_: &lightnova_raster::Rgb32f) -> Option<std::sync::Arc<lightnova_raster::Image<u8>>> {
        None
    }
}

/// The scene-linear source as the display-like picture the model expects: box-averaged to at most
/// `edge` on the long side, exposed so its bright end reaches white, and gamma encoded.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn display_copy(src: &Rgb32f, edge: usize) -> (Vec<[f32; 3]>, usize, usize) {
    let step = src.width.max(src.height).div_ceil(edge).max(1);
    let (width, height) = (src.width.div_ceil(step), src.height.div_ceil(step));
    let mut sums = vec![([0.0f32; 3], 0u32); width * height];
    for (y, row) in src.data.chunks(src.width.max(1)).enumerate() {
        for (x, p) in row.iter().enumerate() {
            if let Some((sum, n)) = sums.get_mut((y / step) * width + x / step) {
                for (s, v) in sum.iter_mut().zip(p) {
                    *s += if v.is_finite() { v.max(0.0) } else { 0.0 };
                }
                *n += 1;
            }
        }
    }
    let mut pixels: Vec<[f32; 3]> = sums.iter().map(|(sum, n)| sum.map(|s| s / (*n).max(1) as f32)).collect();
    let mut peaks: Vec<f32> = pixels.iter().map(|p| p.iter().copied().fold(0.0, f32::max)).collect();
    let rank = (peaks.len().saturating_sub(1)) * 99 / 100;
    let white = if peaks.is_empty() { 1.0 } else { *peaks.select_nth_unstable_by(rank, f32::total_cmp).1 };
    let gain = 1.0 / white.max(0.05);
    for p in &mut pixels {
        *p = p.map(|v| (v * gain).clamp(0.0, 1.0).powf(1.0 / 2.2));
    }
    (pixels, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_gets_a_small_exposed_copy() {
        // A dim 4 x 2 frame: left half black, right half at a quarter of full scale.
        let src = Rgb32f::from_fn(4, 2, |x, _| if x < 2 { [0.0; 3] } else { [0.25; 3] });
        let (pixels, width, height) = display_copy(&src, 2);
        assert_eq!((width, height), (2, 1));
        assert_eq!(pixels, vec![[0.0; 3], [1.0; 3]]);
    }

    #[test]
    fn only_subject_and_background_masks_ask_for_the_model() {
        assert!(!wanted(&DevelopSettings::default()));
        let src = Rgb32f::from_fn(4, 4, |_, _| [0.5; 3]);
        assert!(with_subject(None, &src, &DevelopSettings::default()).is_none());
    }
}
