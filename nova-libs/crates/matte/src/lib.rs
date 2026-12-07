//! Subject matting: how much of each pixel belongs to the picture's main subject, from an open
//! model run on this computer. Nothing is downloaded here and no image leaves the machine.
//!
//! The model file is looked for in `$NOVA_MODELS`, or else in `models/` beside the executable (where
//! the packages that carry it put it) and in the folders the NovaApps apps share, see
//! [`shared_dirs`] (where the general installer downloads it). Known models, best first:
//!
//! - `birefnet-lite.onnx`: BiRefNet general, Swin-tiny (MIT). Crispest edges; slow on a CPU.
//! - `isnet-general-use.onnx`: IS-Net general use, from DIS (Apache-2.0). About a second.
//!
//! A third model, [`FaceParser`], tells the parts of a portrait (skin, hair, lips, eyes…) apart.
//!
//! Two more kinds of matte come from their own models, for the apps that mask by scene:
//!
//! - [`Kind::Sky`]: `skyseg.onnx` (MIT), the sky of a landscape.
//! - [`Kind::Person`]: `u2net_human_seg.onnx` (U²-Net, Apache-2.0), the people in a portrait.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, Tensor};

mod parsing;
pub use parsing::{FaceParser, Parsed, Part, People, Portrait, portraits};
/// The file name of the face-parsing model, and the side of the square it reads.
pub use parsing::{FILE as PARSING_FILE, SIDE as PARSING_SIDE, find_model as find_parsing_model};

/// The largest side of an image worth passing in: the models read 1024 × 1024.
pub const MAX_SIDE: usize = 2048;

/// How a model wants its input and gives its output.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub file: &'static str,
    side: usize,
    mean: [f32; 3],
    deviation: [f32; 3],
    output: Output,
}

/// What a model's raw output is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Output {
    /// A logit that needs a sigmoid.
    Logits,
    /// Any range, stretched to `0..=1` (the subject is always somewhere in the picture).
    Stretch,
    /// Already `0..=1`; an empty picture stays empty (no sky in a portrait).
    Probability,
}

/// What a model selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The picture's main subject, whatever it is.
    Subject,
    /// The sky.
    Sky,
    /// The people.
    Person,
}

/// The known models, the preferred one first.
pub const MODELS: &[Spec] = &[
    Spec { file: "birefnet-lite.onnx", side: 1024, mean: [0.485, 0.456, 0.406], deviation: [0.229, 0.224, 0.225], output: Output::Logits },
    Spec { file: "isnet-general-use.onnx", side: 1024, mean: [0.5, 0.5, 0.5], deviation: [1.0, 1.0, 1.0], output: Output::Stretch },
];

/// The sky models.
const SKY_MODELS: &[Spec] =
    &[Spec { file: "skyseg.onnx", side: 320, mean: [0.485, 0.456, 0.406], deviation: [0.229, 0.224, 0.225], output: Output::Probability }];

/// The people models. They read a portrait, so on a picture without people they still pick what
/// stands out.
const PERSON_MODELS: &[Spec] =
    &[Spec { file: "u2net_human_seg.onnx", side: 320, mean: [0.485, 0.456, 0.406], deviation: [0.229, 0.224, 0.225], output: Output::Stretch }];

impl Kind {
    /// The known models of this kind, the preferred one first.
    pub fn models(self) -> &'static [Spec] {
        match self {
            Kind::Subject => MODELS,
            Kind::Sky => SKY_MODELS,
            Kind::Person => PERSON_MODELS,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MatteError {
    #[error("could not load the subject model {0}: {1}")]
    Load(String, String),
    #[error("the subject model failed: {0}")]
    Run(String),
}

/// The first known subject model in `dir`.
pub fn model_in(dir: &Path) -> Option<(PathBuf, Spec)> {
    model_of_in(Kind::Subject, dir)
}

/// The first known model of `kind` in `dir`.
pub fn model_of_in(kind: Kind, dir: &Path) -> Option<(PathBuf, Spec)> {
    kind.models().iter().map(|s| (dir.join(s.file), *s)).find(|(p, _)| p.is_file())
}

/// The installed subject model: `$NOVA_MODELS`, then `models/` beside the executable.
pub fn find_model() -> Option<(PathBuf, Spec)> {
    find_model_of(Kind::Subject)
}

/// The installed model of `kind`, looked for where [`find_model`] looks.
pub fn find_model_of(kind: Kind) -> Option<(PathBuf, Spec)> {
    model_of_in_any(kind, &search_dirs())
}

/// Where the models are looked for: `$NOVA_MODELS` alone when it is set, else `models/` beside the
/// executable and then the [`shared_dirs`].
pub fn search_dirs() -> Vec<PathBuf> {
    if let Some(dir) = std::env::var_os("NOVA_MODELS") {
        return vec![PathBuf::from(dir)];
    }
    let mut dirs = Vec::new();
    if let Some(exe) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        dirs.push(exe.join("models"));
    }
    dirs.extend(shared_dirs());
    dirs
}

/// The first known model of `kind` in the first of `dirs` that has one.
pub fn model_of_in_any(kind: Kind, dirs: &[PathBuf]) -> Option<(PathBuf, Spec)> {
    dirs.iter().find_map(|dir| model_of_in(kind, dir))
}

/// The folders shared by every NovaApps app, where the general installer (or the user) leaves the
/// models that are downloaded instead of packaged: for all users, then for this user.
pub fn shared_dirs() -> Vec<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut dirs = Vec::new();
    if let Some(all) = var("ProgramData") {
        dirs.push(all.join("NovaApps").join("models"));
    }
    if let Some(user) = var("LOCALAPPDATA") {
        dirs.push(user.join("NovaApps").join("models"));
    }
    if let Some(data) = var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local").join("share"))) {
        dirs.push(data.join("novaapps").join("models"));
    }
    dirs
}

/// A loaded model.
pub struct Matte {
    model: rten::Model,
    spec: Spec,
}

impl Matte {
    pub fn load(path: &Path, spec: Spec) -> Result<Matte, MatteError> {
        let model = rten::Model::load_file(path).map_err(|e| MatteError::Load(path.display().to_string(), e.to_string()))?;
        Ok(Matte { model, spec })
    }

    /// The installed model, loaded on first use and kept; `None` when none is installed.
    pub fn shared() -> Option<Result<Arc<Matte>, MatteError>> {
        Matte::shared_of(Kind::Subject)
    }

    /// The installed model of `kind`, loaded on first use and kept; `None` when none is installed.
    pub fn shared_of(kind: Kind) -> Option<Result<Arc<Matte>, MatteError>> {
        static LOADED: Mutex<[Option<Arc<Matte>>; 3]> = Mutex::new([None, None, None]);
        let index = match kind {
            Kind::Subject => 0,
            Kind::Sky => 1,
            Kind::Person => 2,
        };
        let mut slots = LOADED.lock().unwrap_or_else(|e| e.into_inner());
        let slot = slots.get_mut(index)?;
        if let Some(m) = slot.as_ref() {
            return Some(Ok(m.clone()));
        }
        let (path, spec) = find_model_of(kind)?;
        Some(Matte::load(&path, spec).map(|m| {
            let m = Arc::new(m);
            *slot = Some(m.clone());
            m
        }))
    }

    /// The subject's coverage (`0..=1`) of every pixel of a row-major `width` × `height` image
    /// with samples in `0..=1`. The result has the same size.
    pub fn alpha(&self, rgb: &[[f32; 3]], width: usize, height: usize) -> Result<Vec<f32>, MatteError> {
        if width == 0 || height == 0 || width.checked_mul(height) != Some(rgb.len()) {
            return Err(MatteError::Run("unexpected image size".into()));
        }
        let side = self.spec.side;
        let input = prepare(rgb, width, height, &self.spec);
        let input = Tensor::from_data(&[1, 3, side, side], input);
        let output = self.model.run_one(input.view().into(), None).map_err(|e| MatteError::Run(e.to_string()))?;
        let output: Tensor<f32> = output.try_into().map_err(|_| MatteError::Run("the output is not an image".into()))?;
        let output: NdTensor<f32, 4> = output.try_into().map_err(|_| MatteError::Run("the output is not an image".into()))?;
        if output.shape() != [1, 1, side, side] {
            return Err(MatteError::Run(format!("unexpected output shape {:?}", output.shape())));
        }
        let mut mask: Vec<f32> = output.iter().copied().collect();
        finish(&mut mask, self.spec.output);
        Ok(resize(&mask, side, side, width, height))
    }
}

/// The image as the model's planar input: resized to its square, scaled to its brightest sample
/// and normalised.
fn prepare(rgb: &[[f32; 3]], width: usize, height: usize, spec: &Spec) -> Vec<f32> {
    let side = spec.side;
    let mut planes = Vec::with_capacity(side * side * 3);
    for channel in 0..3 {
        let plane: Vec<f32> =
            rgb.iter().map(|p| p.get(channel).copied().filter(|v| v.is_finite()).unwrap_or(0.0).clamp(0.0, 1.0)).collect();
        planes.extend(resize(&plane, width, height, side, side));
    }
    let brightest = planes.iter().copied().fold(1e-6f32, f32::max);
    for (plane, (mean, deviation)) in planes.chunks_mut(side * side).zip(spec.mean.iter().zip(spec.deviation.iter())) {
        for v in plane {
            *v = (*v / brightest - mean) / deviation;
        }
    }
    planes
}

/// Turn the model's raw output into coverage in `0..=1`.
fn finish(mask: &mut [f32], output: Output) {
    match output {
        Output::Logits => {
            for v in mask {
                *v = 1.0 / (1.0 + (-*v).exp());
            }
            return;
        }
        Output::Probability => {
            for v in mask {
                *v = v.clamp(0.0, 1.0);
            }
            return;
        }
        Output::Stretch => {}
    }
    let (low, high) = mask.iter().fold((f32::MAX, f32::MIN), |(l, h), &v| (l.min(v), h.max(v)));
    // A flat answer has no subject to stretch out.
    let span = high - low;
    for v in mask {
        *v = if span > 1e-3 { (*v - low) / span } else { 0.0 };
    }
}

/// Bilinear resampling of one plane, pixel centres aligned.
fn resize(source: &[f32], width: usize, height: usize, to_width: usize, to_height: usize) -> Vec<f32> {
    let at = |x: usize, y: usize| source.get(y * width + x).copied().unwrap_or(0.0);
    let place = |i: usize, from: usize, to: usize| {
        let p = ((i as f32 + 0.5) * from as f32 / to as f32 - 0.5).clamp(0.0, from.saturating_sub(1) as f32);
        let a = p as usize;
        (a, (a + 1).min(from.saturating_sub(1)), p - a as f32)
    };
    let columns: Vec<_> = (0..to_width).map(|x| place(x, width, to_width)).collect();
    let mut out = Vec::with_capacity(to_width * to_height);
    for y in 0..to_height {
        let (y0, y1, fy) = place(y, height, to_height);
        for &(x0, x1, fx) in &columns {
            let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * fx;
            let bottom = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * fx;
            out.push(top + (bottom - top) * fy);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_is_found_in_the_first_folder_that_has_one() {
        let base = std::env::temp_dir().join(format!("nova-matte-dirs-{}", std::process::id()));
        let (empty, second, third) = (base.join("a"), base.join("b"), base.join("c"));
        for dir in [&empty, &second, &third] {
            std::fs::create_dir_all(dir).expect("folder");
        }
        std::fs::write(second.join("skyseg.onnx"), b"x").expect("file");
        std::fs::write(third.join("skyseg.onnx"), b"y").expect("file");
        let dirs = [empty.clone(), second.clone(), third];
        let (path, spec) = model_of_in_any(Kind::Sky, &dirs).expect("found");
        assert_eq!((path, spec.file), (second.join("skyseg.onnx"), "skyseg.onnx"));
        assert!(model_of_in_any(Kind::Person, &dirs).is_none());
        assert!(model_of_in_any(Kind::Sky, &[empty]).is_none());
        std::fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn resizing_keeps_flat_areas_and_the_corners() {
        assert_eq!(resize(&[0.5; 4], 2, 2, 3, 3), vec![0.5; 9]);
        let up = resize(&[0.0, 1.0], 2, 1, 4, 1);
        assert_eq!((up.first(), up.last()), (Some(&0.0), Some(&1.0)));
        assert!(up.windows(2).all(|w| matches!(w, [a, b] if a <= b)), "{up:?}");
        assert_eq!(resize(&[0.25], 1, 1, 2, 2), vec![0.25; 4]);
    }

    #[test]
    fn outputs_become_coverage() {
        let mut stretched = vec![2.0, 4.0, 3.0];
        finish(&mut stretched, Output::Stretch);
        assert_eq!(stretched, vec![0.0, 1.0, 0.5]);
        let mut flat = vec![0.7; 3];
        finish(&mut flat, Output::Stretch);
        assert_eq!(flat, vec![0.0; 3]);
        let mut logits = vec![0.0, 40.0, -40.0];
        finish(&mut logits, Output::Logits);
        assert_eq!(logits.iter().map(|v| (v * 100.0).round()).collect::<Vec<_>>(), vec![50.0, 100.0, 0.0]);
        // Probabilities are kept, so a picture without sky stays empty.
        let mut sky = vec![0.0, 0.001, 0.5, 1.2];
        finish(&mut sky, Output::Probability);
        assert_eq!(sky, vec![0.0, 0.001, 0.5, 1.0]);
    }

    #[test]
    fn only_known_model_files_are_found() {
        assert!(model_in(Path::new("no-such-folder")).is_none());
        assert_eq!(MODELS.iter().map(|m| m.file).collect::<Vec<_>>(), ["birefnet-lite.onnx", "isnet-general-use.onnx"]);
        assert_eq!(Kind::Sky.models().iter().map(|m| m.file).collect::<Vec<_>>(), ["skyseg.onnx"]);
        assert_eq!(Kind::Person.models().iter().map(|m| m.file).collect::<Vec<_>>(), ["u2net_human_seg.onnx"]);
        assert!(model_of_in(Kind::Sky, Path::new("no-such-folder")).is_none());
    }
}
