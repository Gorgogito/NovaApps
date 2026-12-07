//! Face parsing: which pixels of a portrait are skin, hair, lips, eyes… from an open model run on
//! this computer (BiSeNet ResNet-18 trained on CelebAMask-HQ, MIT code and weights,
//! <https://github.com/yakhyo/face-parsing>). Nothing is downloaded here.
//!
//! The model reads one face at 512 × 512, so [`portraits`] first finds the people (with the
//! [`Kind::Person`](crate::Kind::Person) matte when there is one), crops each one around its face
//! and parses the crop; [`Portrait::paint`] puts a part back at the photo's size.
//!
//! Limits: the model has no class for facial hair (a beard is skin), for the iris apart from the
//! white of the eye, or for the body below the neck; and it finds the face from the parsing itself,
//! so a face too small to parse is skipped.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rten_tensor::prelude::*;
use rten_tensor::Tensor;

use crate::{MatteError, resize};

/// The model file: `resnet18_v2.onnx` of yakhyo/face-parsing, kept under a name that says what it is.
pub const FILE: &str = "face-parsing-resnet18.onnx";
/// The side of the square the model reads.
pub const SIDE: usize = 512;
const CLASSES: usize = 19;
/// Most people parsed in one photo.
const MAX_PEOPLE: usize = 6;

const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const DEVIATION: [f32; 3] = [0.229, 0.224, 0.225];

/// A part of a person, as the People mask names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    /// Face and neck skin together.
    Skin,
    /// Face skin: cheeks, forehead, nose, ears.
    FaceSkin,
    /// The neck (the model does not see further down).
    BodySkin,
    Eyebrows,
    Eyes,
    Lips,
    /// The inside of the mouth (teeth and tongue).
    Teeth,
    Hair,
    Clothes,
    Glasses,
}

impl Part {
    pub const ALL: [Part; 10] =
        [Part::Skin, Part::FaceSkin, Part::BodySkin, Part::Eyebrows, Part::Eyes, Part::Lips, Part::Teeth, Part::Hair, Part::Clothes, Part::Glasses];

    /// The model's classes that make up this part.
    pub fn classes(self) -> &'static [usize] {
        match self {
            Part::Skin => &[1, 10, 7, 8, 14],
            Part::FaceSkin => &[1, 10, 7, 8],
            Part::BodySkin => &[14],
            Part::Eyebrows => &[2, 3],
            Part::Eyes => &[4, 5],
            Part::Lips => &[12, 13],
            Part::Teeth => &[11],
            Part::Hair => &[17],
            Part::Clothes => &[16],
            Part::Glasses => &[6],
        }
    }
}

/// Classes that say where a face is (not hair, clothes or the neck, which stretch away from it).
const FACE: [usize; 8] = [1, 2, 3, 4, 5, 10, 12, 13];

/// The installed model file, looked for where [`crate::find_model_of`] looks.
pub fn find_model() -> Option<PathBuf> {
    crate::search_dirs().into_iter().map(|d| d.join(FILE)).find(|p| p.is_file())
}

/// A loaded face-parsing model.
pub struct FaceParser {
    model: rten::Model,
}

impl FaceParser {
    pub fn load(path: &Path) -> Result<FaceParser, MatteError> {
        let model = rten::Model::load_file(path).map_err(|e| MatteError::Load(path.display().to_string(), e.to_string()))?;
        Ok(FaceParser { model })
    }

    /// The installed model, loaded on first use and kept; `None` when it is not installed.
    pub fn shared() -> Option<Result<Arc<FaceParser>, MatteError>> {
        static LOADED: Mutex<Option<Arc<FaceParser>>> = Mutex::new(None);
        let mut slot = LOADED.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = slot.as_ref() {
            return Some(Ok(m.clone()));
        }
        let path = find_model()?;
        Some(FaceParser::load(&path).map(|m| {
            let m = Arc::new(m);
            *slot = Some(m.clone());
            m
        }))
    }

    /// Parse one square crop (`width` × `height` pixels with samples in `0..=1`).
    pub fn parse(&self, rgb: &[[f32; 3]], width: usize, height: usize) -> Result<Parsed, MatteError> {
        if width == 0 || height == 0 || width.checked_mul(height) != Some(rgb.len()) {
            return Err(MatteError::Run("unexpected image size".into()));
        }
        let mut planes = Vec::with_capacity(SIDE * SIDE * 3);
        for (channel, (mean, deviation)) in MEAN.iter().zip(DEVIATION.iter()).enumerate() {
            let plane: Vec<f32> = rgb.iter().map(|p| p.get(channel).copied().filter(|v| v.is_finite()).unwrap_or(0.0).clamp(0.0, 1.0)).collect();
            planes.extend(resize(&plane, width, height, SIDE, SIDE).into_iter().map(|v| (v - mean) / deviation));
        }
        let input = Tensor::from_data(&[1, 3, SIDE, SIDE], planes);
        let output = self.model.run_one(input.view().into(), None).map_err(|e| MatteError::Run(e.to_string()))?;
        let output: Tensor<f32> = output.try_into().map_err(|_| MatteError::Run("the output is not an image".into()))?;
        if output.shape() != [1, CLASSES, SIDE, SIDE] {
            return Err(MatteError::Run(format!("unexpected output shape {:?}", output.shape())));
        }
        let mut probs: Vec<f32> = output.iter().copied().collect();
        softmax(&mut probs);
        Ok(Parsed { probs })
    }
}

/// The class scores of every pixel (`CLASSES` planes of `SIDE` × `SIDE`), turned into probabilities.
fn softmax(planes: &mut [f32]) {
    let n = SIDE * SIDE;
    for i in 0..n {
        let at = |c: usize| i + c * n;
        let top = (0..CLASSES).filter_map(|c| planes.get(at(c)).copied()).fold(f32::MIN, f32::max);
        let mut sum = 0.0;
        for c in 0..CLASSES {
            if let Some(v) = planes.get_mut(at(c)) {
                *v = (*v - top).exp();
                sum += *v;
            }
        }
        for c in 0..CLASSES {
            if let Some(v) = planes.get_mut(at(c)) {
                *v /= sum.max(1e-12);
            }
        }
    }
}

/// What the model made of one crop: a probability per class and pixel.
#[derive(Clone)]
pub struct Parsed {
    probs: Vec<f32>,
}

impl Parsed {
    /// The probability (`0..=1`) that each pixel of the `SIDE` × `SIDE` crop is in one of `classes`.
    pub fn alpha(&self, classes: &[usize]) -> Vec<f32> {
        let n = SIDE * SIDE;
        let mut out = vec![0.0f32; n];
        for &c in classes {
            if let Some(plane) = self.probs.get(c * n..(c + 1) * n) {
                out.iter_mut().zip(plane).for_each(|(o, p)| *o += p);
            }
        }
        out.iter_mut().for_each(|v| *v = v.min(1.0));
        out
    }

    /// The most likely class of each pixel.
    fn best(&self) -> Vec<u8> {
        let n = SIDE * SIDE;
        (0..n)
            .map(|i| {
                (0..CLASSES)
                    .filter_map(|c| self.probs.get(i + c * n).map(|p| (c, *p)))
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .map_or(0, |(c, _)| c as u8)
            })
            .collect()
    }

    /// The face's box in crop pixels `(x0, y0, x1, y1)` out of `side`, if the crop holds one: the
    /// 3rd to 97th percentile of the facial classes, so stray pixels do not stretch it.
    fn face(&self, side: usize) -> Option<[f32; 4]> {
        let best = self.best();
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for (i, c) in best.iter().enumerate() {
            if FACE.contains(&(*c as usize)) {
                xs.push((i % SIDE) as f32);
                ys.push((i / SIDE) as f32);
            }
        }
        if xs.len() < SIDE * SIDE / 250 {
            return None;
        }
        xs.sort_by(f32::total_cmp);
        ys.sort_by(f32::total_cmp);
        let pick = |v: &[f32], q: f32| v.get(((v.len() - 1) as f32 * q) as usize).copied().unwrap_or(0.0);
        let k = side as f32 / SIDE as f32;
        Some([pick(&xs, 0.03) * k, pick(&ys, 0.03) * k, (pick(&xs, 0.97) + 1.0) * k, (pick(&ys, 0.97) + 1.0) * k])
    }
}

/// One person's parsed square, placed in the photo.
pub struct Portrait {
    pub x: usize,
    pub y: usize,
    pub side: usize,
    pub parsed: Parsed,
}

impl Portrait {
    /// Lay `part` over `out` (`width` × `height`, 0..255, the photo the portrait was cut from),
    /// keeping the larger of what is there and the part's probability.
    pub fn paint(&self, part: Part, out: &mut [u8], width: usize, height: usize) {
        let alpha = self.parsed.alpha(part.classes());
        let at = |x: usize, y: usize| alpha.get(y.min(SIDE - 1) * SIDE + x.min(SIDE - 1)).copied().unwrap_or(0.0);
        let k = SIDE as f32 / self.side.max(1) as f32;
        for dy in 0..self.side.min(height.saturating_sub(self.y)) {
            let fy = ((dy as f32 + 0.5) * k - 0.5).clamp(0.0, (SIDE - 1) as f32);
            let (y0, ty) = (fy as usize, fy.fract());
            for dx in 0..self.side.min(width.saturating_sub(self.x)) {
                let fx = ((dx as f32 + 0.5) * k - 0.5).clamp(0.0, (SIDE - 1) as f32);
                let (x0, tx) = (fx as usize, fx.fract());
                let top = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * tx;
                let bottom = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * tx;
                let v = ((top + (bottom - top) * ty) * 255.0).round().clamp(0.0, 255.0) as u8;
                if let Some(o) = out.get_mut((self.y + dy) * width + self.x + dx) {
                    *o = (*o).max(v);
                }
            }
        }
    }
}

/// The largest square of at most `side` pixels centred on `(cx, cy)` that stays in the photo.
fn square(cx: f32, cy: f32, side: f32, width: usize, height: usize) -> (usize, usize, usize) {
    let side = (side.round().max(16.0) as usize).min(width).min(height).max(1);
    let x = (cx - side as f32 / 2.0).round().clamp(0.0, (width - side) as f32) as usize;
    let y = (cy - side as f32 / 2.0).round().clamp(0.0, (height - side) as f32) as usize;
    (x, y, side)
}

fn crop(rgb: &[[f32; 3]], width: usize, (x, y, side): (usize, usize, usize)) -> Vec<[f32; 3]> {
    let mut out = Vec::with_capacity(side * side);
    for row in y..y + side {
        if let Some(line) = rgb.get(row * width + x..row * width + x + side) {
            out.extend_from_slice(line);
        }
    }
    out
}

/// The people in a matte (`0..=255`, `width` × `height`): the boxes `(x0, y0, x1, y1)` of its
/// connected regions that are at least half a percent of the picture, the largest first.
fn people_boxes(matte: &[u8], width: usize, height: usize) -> Vec<[usize; 4]> {
    let mut seen = vec![false; matte.len()];
    let mut boxes: Vec<(usize, [usize; 4])> = Vec::new();
    let mut stack = Vec::new();
    for start in 0..matte.len() {
        if seen.get(start).copied().unwrap_or(true) || matte.get(start).copied().unwrap_or(0) < 128 {
            continue;
        }
        let (mut area, mut bounds) = (0usize, [usize::MAX, usize::MAX, 0, 0]);
        stack.push(start);
        if let Some(s) = seen.get_mut(start) {
            *s = true;
        }
        while let Some(i) = stack.pop() {
            let (x, y) = (i % width, i / width);
            area += 1;
            bounds = [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x + 1), bounds[3].max(y + 1)];
            let near = [(x > 0).then(|| i - 1), (x + 1 < width).then(|| i + 1), (y > 0).then(|| i - width), (y + 1 < height).then(|| i + width)];
            for j in near.into_iter().flatten() {
                if matte.get(j).copied().unwrap_or(0) >= 128 && !seen.get(j).copied().unwrap_or(true) {
                    if let Some(s) = seen.get_mut(j) {
                        *s = true;
                    }
                    stack.push(j);
                }
            }
        }
        if area * 200 >= matte.len() {
            boxes.push((area, bounds));
        }
    }
    boxes.sort_by_key(|b| std::cmp::Reverse(b.0));
    boxes.into_iter().take(MAX_PEOPLE).map(|(_, b)| b).collect()
}

/// A person matte: `0..=255` values over a `width` × `height` picture.
pub struct People<'a> {
    pub data: &'a [u8],
    pub width: usize,
    pub height: usize,
}

/// Parse every person in `rgb` (`width` × `height`, samples in `0..=1`). `people` says where they
/// are; without it the whole picture is taken as one portrait. A person whose face cannot be found
/// is left out.
pub fn portraits(
    parser: &FaceParser,
    rgb: &[[f32; 3]],
    width: usize,
    height: usize,
    people: Option<People<'_>>,
) -> Result<Vec<Portrait>, MatteError> {
    if width < 16 || height < 16 || width.checked_mul(height) != Some(rgb.len()) {
        return Err(MatteError::Run("unexpected image size".into()));
    }
    let (w, h) = (width as f32, height as f32);
    let boxes: Vec<[f32; 4]> = match people {
        Some(p) if p.width > 0 && p.height > 0 && p.data.len() == p.width * p.height => {
            let (kx, ky) = (w / p.width as f32, h / p.height as f32);
            people_boxes(p.data, p.width, p.height).into_iter().map(|b| [b[0] as f32 * kx, b[1] as f32 * ky, b[2] as f32 * kx, b[3] as f32 * ky]).collect()
        }
        _ => vec![[0.0, 0.0, w, h]],
    };
    let mut out = Vec::new();
    for [x0, y0, x1, y1] in boxes {
        let (bw, bh) = (x1 - x0, y1 - y0);
        let run = |sq: (usize, usize, usize)| -> Result<(Parsed, (usize, usize, usize)), MatteError> {
            let parsed = parser.parse(&crop(rgb, width, sq), sq.2, sq.2)?;
            Ok((parsed, sq))
        };
        // First pass: the whole person, then, if no face shows, the top of the box (a face too
        // small to parse among the body is found when the crop is mostly head).
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let mut found = None;
        for sq in [square(cx, cy, bw.max(bh) * 1.1, width, height), square(cx, y0 + bw.max(bh * 0.3) / 2.0, bw.max(bh * 0.3) * 1.1, width, height)] {
            let (parsed, sq) = run(sq)?;
            if let Some(face) = parsed.face(sq.2) {
                found = Some((parsed, sq, face));
                break;
            }
        }
        let Some((mut parsed, mut sq, face)) = found else { continue };
        // Second pass: when the face is a small part of the crop, parse a crop made around it.
        let face_side = (face[2] - face[0]).max(face[3] - face[1]);
        if face_side < sq.2 as f32 * 0.4 {
            let (fx, fy) = (sq.0 as f32 + (face[0] + face[2]) / 2.0, sq.1 as f32 + (face[1] + face[3]) / 2.0);
            let (closer, around) = run(square(fx, fy, face_side * 2.8, width, height))?;
            if closer.face(around.2).is_some() {
                parsed = closer;
                sq = around;
            }
        }
        out.push(Portrait { x: sq.0, y: sq.1, side: sq.2, parsed });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_stay_inside_the_photo() {
        assert_eq!(square(50.0, 50.0, 40.0, 100, 100), (30, 30, 40));
        assert_eq!(square(0.0, 0.0, 40.0, 100, 100), (0, 0, 40));
        assert_eq!(square(99.0, 99.0, 40.0, 100, 100), (60, 60, 40));
        // Larger than the photo: the largest square it holds.
        assert_eq!(square(50.0, 20.0, 500.0, 100, 40), (30, 0, 40));
    }

    #[test]
    fn people_are_the_large_regions_of_the_matte() {
        let (w, h) = (60, 40);
        let mut matte = vec![0u8; w * h];
        let mut fill = |x0: usize, y0: usize, x1: usize, y1: usize| {
            for y in y0..y1 {
                for x in x0..x1 {
                    matte[y * w + x] = 255;
                }
            }
        };
        fill(2, 2, 12, 30); // a person
        fill(30, 5, 50, 35); // a larger one
        fill(55, 1, 57, 3); // a speck
        assert_eq!(people_boxes(&matte, w, h), vec![[30, 5, 50, 35], [2, 2, 12, 30]]);
    }

    #[test]
    fn the_parts_name_the_models_classes() {
        for part in Part::ALL {
            assert!(!part.classes().is_empty() && part.classes().iter().all(|&c| c > 0 && c < CLASSES), "{part:?}");
        }
        // The face skin is part of all the skin.
        assert!(Part::FaceSkin.classes().iter().all(|c| Part::Skin.classes().contains(c)));
    }

    /// With the model installed (`NOVA_MODELS`) and a portrait in `NOVA_PORTRAIT`, the parts are
    /// where a face has them: eyes above lips, hair above the face. Skipped without them.
    #[test]
    fn a_portrait_is_parsed_when_the_model_and_a_photo_are_there() {
        let (Some(parser), Some(photo)) = (FaceParser::shared().and_then(Result::ok), std::env::var_os("NOVA_PORTRAIT")) else {
            return;
        };
        let bytes = std::fs::read(photo).expect("the photo");
        let (rgb, width, height) = decode(&bytes);
        let found = portraits(&parser, &rgb, width, height, None).expect("parsed");
        assert_eq!(found.len(), 1);
        // (the highest row of the part, the mean row)
        let rows = |part: Part| {
            let mut plane = vec![0u8; width * height];
            found.iter().for_each(|p| p.paint(part, &mut plane, width, height));
            let (mut sum, mut n) = (0.0, 0.0);
            for (i, v) in plane.iter().enumerate() {
                sum += (i / width) as f32 * *v as f32;
                n += *v as f32;
            }
            assert!(n > 0.0, "{part:?} is nowhere");
            let top = plane.iter().position(|&v| v > 128).map_or(0, |i| i / width) as f32;
            (top, sum / n)
        };
        let (hair, eyes, lips, clothes) = (rows(Part::Hair), rows(Part::Eyes), rows(Part::Lips), rows(Part::Clothes));
        assert!(hair.0 < eyes.1 && eyes.1 < lips.1 && eyes.1 < clothes.1, "{hair:?} {eyes:?} {lips:?} {clothes:?}");
    }

    /// A binary PPM (P6), the one format a test can read without a decoder.
    fn decode(bytes: &[u8]) -> (Vec<[f32; 3]>, usize, usize) {
        let text = String::from_utf8_lossy(bytes.get(..32).unwrap_or(bytes)).into_owned();
        let mut parts = text.split_ascii_whitespace();
        assert_eq!(parts.next(), Some("P6"));
        let (width, height): (usize, usize) = (parts.next().expect("w").parse().expect("w"), parts.next().expect("h").parse().expect("h"));
        let header = text.find("255").expect("max") + 4;
        let pixels = bytes.get(header..).expect("pixels").chunks(3).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]).collect();
        (pixels, width, height)
    }
}
