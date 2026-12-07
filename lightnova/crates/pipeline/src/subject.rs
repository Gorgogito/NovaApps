//! The Subject, Background, Sky and People masks with trained models (`nova-matte`), when they are
//! installed beside the app. Each matte joins the source's own [`Mattes`]; without a model, or
//! when the file already carries a matte of that kind, nothing changes and the mask keeps its
//! classical method.

use std::sync::Arc;

use lightnova_develop::{DevelopSettings, MaskShape};
use lightnova_raster::Rgb32f;
use nova_matte::Kind;

use crate::masks::{MatteKind, Mattes, Wanted, wanted_part};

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
    // The parts of the people (hair, lips…) that the file has no matte for.
    let parts = parts_asked(s, |k| mattes.as_ref().is_some_and(|m| m.has(k)));
    if !parts.is_empty() {
        for (part, matte) in model::parts(src, &parts) {
            all.get_or_insert_with(|| mattes.as_deref().cloned().unwrap_or_default()).push(MatteKind::Parsed(part), (*matte).clone());
        }
    }
    all.map(Arc::new).or(mattes)
}

/// The parts the People masks of `s` name that the face-parsing model has to give: those the file
/// has no matte of (`has`).
fn parts_asked(s: &DevelopSettings, has: impl Fn(MatteKind) -> bool) -> Vec<nova_matte::Part> {
    let mut parts = Vec::new();
    for component in s.masks.iter().flat_map(|m| &m.components) {
        let MaskShape::People { parts: names, .. } = &component.shape else { continue };
        let wanted: Vec<Wanted> = names.iter().map(|n| wanted_part(n)).collect();
        if wanted.is_empty() || wanted.contains(&Wanted::Whole) {
            continue;
        }
        for w in wanted {
            if let Wanted::Part(part, file) = w
                && !file.is_some_and(&has)
                && !parts.contains(&part)
            {
                parts.push(part);
            }
        }
    }
    parts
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
    /// Long edge of the picture the faces are parsed from: a face in a group photo needs the detail.
    const PARTS_EDGE: usize = 2048;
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

    /// The parts of the people in `src`, parsed by the face-parsing model; none without it. The
    /// people are those of the person model when it is installed, else the whole photo is taken as
    /// one portrait.
    pub(super) fn parts(src: &Rgb32f, wanted: &[nova_matte::Part]) -> Vec<(nova_matte::Part, Arc<Image<u8>>)> {
        type Parts = Vec<(nova_matte::Part, Arc<Image<u8>>)>;
        static CACHE: Mutex<VecDeque<((u64, Vec<nova_matte::Part>), Arc<Parts>)>> = Mutex::new(VecDeque::new());
        if src.width < 16 || src.height < 16 || src.width.checked_mul(src.height) != Some(src.data.len()) {
            return Vec::new();
        }
        let Some(Ok(parser)) = nova_matte::FaceParser::shared() else { return Vec::new() };
        let mut key = wanted.to_vec();
        key.sort_by_key(|p| *p as u8);
        let key = (fingerprint(src), key);
        let mut cache = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, found)) = cache.iter().find(|(k, _)| *k == key) {
            return found.as_ref().clone();
        }
        let people = matte(nova_matte::Kind::Person, src);
        let (pixels, width, height) = super::display_copy(src, PARTS_EDGE);
        let people = people.as_ref().map(|m| nova_matte::People { data: &m.data, width: m.width, height: m.height });
        let portraits = nova_matte::portraits(&parser, &pixels, width, height, people).unwrap_or_default();
        let found: Parts = if portraits.is_empty() {
            Vec::new()
        } else {
            wanted
                .iter()
                .map(|&part| {
                    let mut data = vec![0u8; width * height];
                    portraits.iter().for_each(|p| p.paint(part, &mut data, width, height));
                    (part, Arc::new(Image { width, height, data }))
                })
                .collect()
        };
        cache.truncate(KEPT - 1);
        cache.push_front((key, Arc::new(found.clone())));
        found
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
    pub(super) fn parts(_: &lightnova_raster::Rgb32f, _: &[nova_matte::Part]) -> Vec<(nova_matte::Part, std::sync::Arc<lightnova_raster::Image<u8>>)> {
        Vec::new()
    }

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

    /// The People masks that name parts ask for those the file has no matte of, once each.
    #[test]
    fn people_masks_ask_for_the_parts_they_name() {
        use nova_matte::Part;
        let names = |n: &[&str]| settings_with(MaskShape::People { person: 0, parts: n.iter().map(|s| s.to_string()).collect() });
        let none = |_: MatteKind| false;
        assert!(parts_asked(&DevelopSettings::default(), none).is_empty());
        assert!(parts_asked(&names(&[]), none).is_empty(), "the whole person is not a part");
        assert!(parts_asked(&names(&["Entire Person", "Hair"]), none).is_empty());
        assert_eq!(parts_asked(&names(&["Hair", "Lips", "hair", "Facial Hair"]), none), vec![Part::Hair, Part::Lips]);
        // the file's own hair matte is enough for the hair
        assert_eq!(parts_asked(&names(&["Hair", "Lips"]), |k| k == MatteKind::Hair), vec![Part::Lips]);
    }

    /// With the face-parsing model installed (`NOVA_MODELS`) and a portrait (`NOVA_PORTRAIT`, a
    /// binary PPM), the People parts get their mattes, and hair lies above lips. Skipped without them.
    #[test]
    fn a_portrait_gets_its_parts_when_the_model_and_a_photo_are_there() {
        let Some(photo) = std::env::var_os("NOVA_PORTRAIT") else { return };
        if nova_matte::find_parsing_model().is_none() {
            return;
        }
        let bytes = std::fs::read(photo).expect("the photo");
        let text = String::from_utf8_lossy(bytes.get(..32).unwrap_or(&bytes)).into_owned();
        let mut head = text.split_ascii_whitespace().skip(1);
        let (w, h): (usize, usize) = (head.next().expect("w").parse().expect("w"), head.next().expect("h").parse().expect("h"));
        let start = text.find("255").expect("max") + 4;
        let pixels: Vec<[f32; 3]> = bytes[start..].chunks(3).map(|c| [c[0], c[1], c[2]].map(|v| (v as f32 / 255.0).powf(2.2))).collect();
        let src = Rgb32f { width: w, height: h, data: pixels };
        let s = settings_with(MaskShape::People { person: 0, parts: vec!["Hair".into(), "Lips".into(), "Facial Hair".into()] });
        let got = with_subject(None, &src, &s).expect("mattes");
        let part = |p| got.has(MatteKind::Parsed(p));
        assert!(part(nova_matte::Part::Hair) && part(nova_matte::Part::Lips) && !part(nova_matte::Part::Eyes));
        let again = with_subject(None, &src, &s).expect("mattes (cached)");
        assert!(*again == *got);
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
