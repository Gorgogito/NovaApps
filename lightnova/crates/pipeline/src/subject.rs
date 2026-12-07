//! The Subject, Background, Sky and People masks with trained models (`nova-matte`), when they are
//! installed beside the app. Each matte joins the source's own [`Mattes`]; without a model, or
//! when the file already carries a matte of that kind, nothing changes and the mask keeps its
//! classical method.

use std::sync::Arc;

use lightnova_develop::{DevelopSettings, MaskShape};
use lightnova_raster::Rgb32f;
use nova_matte::Kind;

use crate::masks::{MatteKind, Mattes};

/// Whether any mask in `s` has a shape like `wanted`.
fn asks(s: &DevelopSettings, wanted: fn(&MaskShape) -> bool) -> bool {
    s.masks.iter().flat_map(|m| &m.components).any(|c| wanted(&c.shape))
}

/// `mattes` plus the models' mattes of `src` that the settings ask for.
pub(crate) fn with_subject(mattes: Option<Arc<Mattes>>, src: &Rgb32f, s: &DevelopSettings) -> Option<Arc<Mattes>> {
    let has = |kind: MatteKind| mattes.as_ref().is_some_and(|m| m.has(kind));
    let wanted = [
        (
            Kind::Subject,
            MatteKind::Subject,
            asks(s, |s| matches!(s, MaskShape::Subject | MaskShape::Background)) && !mattes.as_ref().is_some_and(|m| m.has_person()),
        ),
        (Kind::Sky, MatteKind::Sky, asks(s, |s| matches!(s, MaskShape::Sky)) && !has(MatteKind::Sky)),
        (Kind::Person, MatteKind::PersonModel, asks(s, |s| matches!(s, MaskShape::People { .. })) && !mattes.as_ref().is_some_and(|m| m.has_person())),
    ];
    let mut all: Option<Mattes> = None;
    for (kind, as_kind, needed) in wanted {
        if !needed {
            continue;
        }
        if let Some(matte) = model::matte(kind, src) {
            all.get_or_insert_with(|| mattes.as_deref().cloned().unwrap_or_default()).push(as_kind, (*matte).clone());
        }
    }
    all.map(Arc::new).or(mattes)
}

#[cfg(not(target_arch = "wasm32"))]
mod model {
    use std::collections::VecDeque;
    use std::hash::{DefaultHasher, Hash, Hasher};
    use std::sync::{Arc, Mutex};

    use lightnova_raster::{Image, Rgb32f};

    /// Long edge of the picture given to a model: the subject models read 1024 × 1024, the scene
    /// ones 320 × 320.
    fn edge(kind: nova_matte::Kind) -> usize {
        if kind == nova_matte::Kind::Subject { 1024 } else { 640 }
    }
    /// Mattes kept: a photo is planned again on every edit, at a few source sizes.
    const KEPT: usize = 12;

    /// Recently computed mattes by source fingerprint, newest first.
    type Cache = VecDeque<((nova_matte::Kind, u64), Arc<Image<u8>>)>;

    pub(super) fn matte(kind: nova_matte::Kind, src: &Rgb32f) -> Option<Arc<Image<u8>>> {
        static CACHE: Mutex<Cache> = Mutex::new(VecDeque::new());
        if src.width < 4 || src.height < 4 || src.width.checked_mul(src.height) != Some(src.data.len()) {
            return None;
        }
        let model = nova_matte::Matte::shared_of(kind)?.ok()?;
        let key = (kind, fingerprint(src));
        // Held while computing, so concurrent renders of one photo run the model once.
        let mut cache = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, matte)) = cache.iter().find(|(k, _)| *k == key) {
            return Some(matte.clone());
        }
        let (pixels, width, height) = super::display_copy(src, edge(kind));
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
    pub(super) fn matte(_: nova_matte::Kind, _: &lightnova_raster::Rgb32f) -> Option<std::sync::Arc<lightnova_raster::Image<u8>>> {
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
    use lightnova_raster::Image;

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
    fn only_masks_with_a_model_ask_for_it() {
        assert!(!asks(&DevelopSettings::default(), |_| true));
        let src = Rgb32f::from_fn(4, 4, |_, _| [0.5; 3]);
        assert!(with_subject(None, &src, &DevelopSettings::default()).is_none());
    }

    fn settings_with(shape: MaskShape) -> DevelopSettings {
        use lightnova_develop::{Mask, MaskComponent};
        let component = MaskComponent { name: None, op: Default::default(), invert: false, shape };
        DevelopSettings { masks: vec![Mask { components: vec![component], ..Mask::default() }], ..Default::default() }
    }

    /// With the scene models installed (`NOVA_MODELS`), Sky and People get their own mattes; a
    /// source that carries its own sky matte keeps it. Without them nothing is added.
    #[test]
    fn sky_and_people_masks_ask_for_their_models() {
        // Blue sky over dark ground.
        let src = Rgb32f::from_fn(160, 120, |_, y| if y < 70 { [0.3, 0.55, 1.0] } else { [0.08, 0.1, 0.05] });
        let sky = settings_with(MaskShape::Sky);
        let got = with_subject(None, &src, &sky);
        let installed = nova_matte::find_model_of(Kind::Sky).is_some();
        assert_eq!(got.as_ref().is_some_and(|m| m.has(MatteKind::Sky)), installed);
        if let Some(m) = got {
            assert!(!m.has(MatteKind::Subject) && !m.has(MatteKind::PersonModel), "only what the masks ask for");
        }
        // Sky doesn't ask for the people model, nor the other way round.
        let people = settings_with(MaskShape::People { person: 0, parts: Vec::new() });
        let got = with_subject(None, &src, &people);
        let installed = nova_matte::find_model_of(Kind::Person).is_some();
        assert_eq!(got.as_ref().is_some_and(|m| m.has(MatteKind::PersonModel)), installed);
        assert!(!got.is_some_and(|m| m.has(MatteKind::Sky)));
        // The file's own sky matte wins.
        let mut own = Mattes::default();
        own.push(MatteKind::Sky, Image { width: 2, height: 2, data: vec![255; 4] });
        let kept = with_subject(Some(Arc::new(own.clone())), &src, &sky);
        assert!(kept.is_some_and(|m| *m == own));
    }
}
