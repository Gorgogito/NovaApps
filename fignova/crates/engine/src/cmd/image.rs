//! Image paints: adjustment presets, built in and saved in the file, and background removal.

use fignova_color::{ImageFilters, PaintKind};
use fignova_doc::{Document, ImagePreset};
use serde_json::{Value, json};

use super::{CommandSpec, ok};
use crate::params::*;
use crate::{EngineError, Result, Session, bad, spec};

pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec!("image.removeBackground", "Remove background", "{ids?}  make the background of every image fill transparent (local model)", true, remove_background),
        spec!(
            "image.adjust",
            "Adjust image",
            "{ids?, target? (fill|stroke, default fill), index? (default every image paint), preset? (vivid|muted|warm|cool|blackAndWhite|fade|reset, or the name of a preset saved in the file), filters? ({exposure, contrast, saturation, temperature, tint, highlights, shadows}: each -1..1, applied over the preset)}  sets the adjustments of the layers' image paints; returns {changed}",
            true,
            adjust
        ),
        spec!(
            "image.savePreset",
            "Save image preset",
            "{name, filters? (default the adjustments of the first image paint of `ids`/the selection), ids?, target?, index?}  saved in the file; a preset with the same name is replaced",
            true,
            save_preset
        ),
        spec!("image.deletePreset", "Delete image preset", "{name}", true, |s, p| {
            let name = req_string("image.deletePreset", p, "name")?;
            let doc = s.doc_mut()?;
            let before = doc.image_presets.len();
            doc.image_presets.retain(|x| x.name != name);
            if doc.image_presets.len() == before {
                return Err(bad("image.deletePreset", format!("no preset named `{name}`")));
            }
            ok()
        }),
        spec!("image.presets", "Image presets", "{} → {builtIn: [{id, label, filters}], saved: [{name, filters}]}", false, |s, _| {
            let built_in: Vec<Value> = ImageFilters::PRESETS.iter().map(|(id, label, f)| json!({"id": id, "label": label, "filters": f})).collect();
            Ok(json!({"builtIn": built_in, "saved": s.doc()?.image_presets}))
        }),
    ]
}

/// The longest name a saved preset may have.
const MAX_NAME: usize = 100;
/// The most presets a file keeps.
const MAX_PRESETS: usize = 500;

/// Whether `p` asks for strokes (`target: stroke`) rather than fills.
fn strokes(cmd: &str, p: &Value) -> Result<bool> {
    match string(p, "target").as_deref() {
        None | Some("fill") | Some("fills") => Ok(false),
        Some("stroke") | Some("strokes") => Ok(true),
        Some(_) => Err(bad(cmd, "target: fill|stroke")),
    }
}

/// The preset `name`: one saved in the file under that exact name, else a built-in one.
pub fn find_preset(doc: &Document, name: &str) -> Option<ImageFilters> {
    doc.image_presets.iter().find(|x| x.name == name).map(|x| x.filters).or_else(|| ImageFilters::preset(name))
}

/// `base` with the adjustments `v` names (an object of -1..1 numbers) set.
fn with_values(cmd: &str, base: ImageFilters, v: &Value) -> Result<ImageFilters> {
    let Value::Object(m) = v else { return Err(bad(cmd, "filters: an object of adjustments")) };
    let mut f = base;
    for (k, val) in m {
        let x = f64_of(val).ok_or_else(|| bad(cmd, format!("filters.{k}: a number")))? as f32;
        let slot = match k.as_str() {
            "exposure" => &mut f.exposure,
            "contrast" => &mut f.contrast,
            "saturation" => &mut f.saturation,
            "temperature" => &mut f.temperature,
            "tint" => &mut f.tint,
            "highlights" => &mut f.highlights,
            "shadows" => &mut f.shadows,
            _ => return Err(bad(cmd, format!("unknown adjustment `{k}`"))),
        };
        *slot = x;
    }
    Ok(f.sanitized())
}

fn adjust(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "image.adjust";
    let ids = req_targets(cmd, s, p)?;
    let stroke = strokes(cmd, p)?;
    let index = match get(p, "index") {
        None | Some(Value::Null) => None,
        Some(_) => Some(req_index(cmd, p, "index")?),
    };
    let preset = match string(p, "preset") {
        Some(name) => Some(find_preset(s.doc()?, &name).ok_or_else(|| bad(cmd, format!("no preset named `{name}`")))?),
        None => None,
    };
    let values = get(p, "filters").filter(|v| !v.is_null());
    if preset.is_none() && values.is_none() {
        return Err(bad(cmd, "pass `preset` or `filters`"));
    }
    let doc = s.doc_mut()?;
    let mut changed = 0;
    for id in ids {
        let n = doc.get(id)?;
        if !if stroke { &n.strokes } else { &n.fills }.iter().any(|x| matches!(x.kind, PaintKind::Image(_))) {
            continue;
        }
        let n = doc.get_mut(id)?;
        let list = if stroke { &mut n.strokes } else { &mut n.fills };
        let mut touched = false;
        for (i, paint) in list.iter_mut().enumerate() {
            let PaintKind::Image(img) = &mut paint.kind else { continue };
            if index.is_some_and(|k| k != i) {
                continue;
            }
            let base = preset.unwrap_or(img.filters);
            img.filters = match values {
                Some(v) => with_values(cmd, base, v)?,
                None => base,
            };
            touched = true;
            changed += 1;
        }
        if touched {
            // Like any paint edit, the layer leaves its paint style.
            if stroke {
                n.styles.stroke = None;
            } else {
                n.styles.fill = None;
            }
        }
    }
    if changed == 0 {
        return Err(bad(cmd, if index.is_some() { "no image paint at that index" } else { "the layers have no image paints" }));
    }
    Ok(json!({"changed": changed}))
}

fn save_preset(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "image.savePreset";
    let name: String = req_string(cmd, p, "name")?.trim().chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
    if name.is_empty() {
        return Err(bad(cmd, "`name` is empty"));
    }
    let filters = match get(p, "filters").filter(|v| !v.is_null()) {
        Some(v) => with_values(cmd, ImageFilters::NONE, v)?,
        None => {
            let stroke = strokes(cmd, p)?;
            let index = num(p, "index").filter(|k| k.is_finite() && *k >= 0.0).map(|k| k as usize);
            let doc = s.doc()?;
            targets(s, p)
                .iter()
                .filter_map(|id| doc.node(*id))
                .flat_map(|n| if stroke { n.strokes.iter() } else { n.fills.iter() }.enumerate())
                .find_map(|(i, x)| match &x.kind {
                    PaintKind::Image(img) if index.is_none_or(|k| k == i) => Some(img.filters),
                    _ => None,
                })
                .ok_or_else(|| bad(cmd, "pass `filters`, or select a layer with an image paint"))?
        }
    };
    let doc = s.doc_mut()?;
    let preset = ImagePreset { name: name.clone(), filters };
    match doc.image_presets.iter().position(|x| x.name == name) {
        Some(i) => {
            if let Some(x) = doc.image_presets.get_mut(i) {
                *x = preset;
            }
        }
        None if doc.image_presets.len() >= MAX_PRESETS => return Err(bad(cmd, format!("a file keeps at most {MAX_PRESETS} presets"))),
        None => doc.image_presets.push(preset),
    }
    Ok(json!({"name": name, "filters": filters}))
}

/// Replace each image fill's picture with a copy whose background is transparent, using the
/// local subject model (`nova-matte`). The original picture stays in the file for undo.
/// The pictures `image.removeBackground` would cut out for `p`: each hash with its encoded bytes.
/// The UI cuts them out off its main thread ([`cut_out`]) and then runs the command with `cutouts`.
pub fn background_sources(s: &Session, p: &Value) -> Result<Vec<(String, Vec<u8>)>> {
    let cmd = "image.removeBackground";
    let (_, hashes) = background_targets(cmd, s, p)?;
    let doc = s.doc()?;
    hashes
        .into_iter()
        .map(|hash| {
            let data = doc.images.get(&hash).ok_or_else(|| bad(cmd, "the picture is missing from the file"))?;
            Ok((hash, data.bytes.to_vec()))
        })
        .collect()
}

fn background_targets(cmd: &str, s: &Session, p: &Value) -> Result<(Vec<fignova_doc::NodeId>, std::collections::BTreeSet<String>)> {
    let ids = req_targets(cmd, s, p)?;
    let mut hashes = std::collections::BTreeSet::new();
    let doc = s.doc()?;
    for id in &ids {
        for paint in &doc.get(*id)?.fills {
            if let PaintKind::Image(img) = &paint.kind {
                hashes.insert(img.image.clone());
            }
        }
    }
    if hashes.is_empty() {
        return Err(bad(cmd, "the layers have no image fills"));
    }
    Ok((ids, hashes))
}

fn remove_background(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "image.removeBackground";
    let (ids, hashes) = background_targets(cmd, s, p)?;
    let doc = s.doc()?;
    // Every picture is cut out before anything changes, so a failure leaves the file as it was.
    // The UI cuts them out on another thread and hands the results in `cutouts` (hash -> base64 PNG).
    let ready = p.get("cutouts").and_then(Value::as_object);
    let mut cut = Vec::new();
    for hash in hashes {
        if let Some(png) = ready.and_then(|r| r.get(hash.as_str())).and_then(Value::as_str) {
            use base64::Engine as _;
            let png = base64::engine::general_purpose::STANDARD.decode(png).map_err(|e| bad(cmd, e.to_string()))?;
            cut.push((hash, png));
            continue;
        }
        let data = doc.images.get(&hash).ok_or_else(|| bad(cmd, "the picture is missing from the file"))?;
        cut.push((hash, cut_out(&data.bytes)?));
    }
    let doc = s.doc_mut()?;
    let mut replaced = std::collections::BTreeMap::new();
    for (old, png) in cut {
        let (new, _, _) = fignova_format::add_image(doc, png).map_err(|e| bad(cmd, e.to_string()))?;
        replaced.insert(old, new);
    }
    let mut changed = 0;
    for id in ids {
        let n = doc.get_mut(id)?;
        let mut touched = false;
        for paint in &mut n.fills {
            let PaintKind::Image(img) = &mut paint.kind else { continue };
            if let Some(new) = replaced.get(&img.image) {
                img.image = new.clone();
                touched = true;
                changed += 1;
            }
        }
        if touched {
            // Like any paint edit, the layer leaves its paint style.
            n.styles.fill = None;
        }
    }
    Ok(json!({"changed": changed}))
}

#[cfg(target_arch = "wasm32")]
pub fn cut_out(_: &[u8]) -> Result<Vec<u8>> {
    Err(EngineError::Other("removing backgrounds is not available in the browser".into()))
}

/// The picture `bytes` as a PNG with its background transparent, in its own colour profile.
#[cfg(not(target_arch = "wasm32"))]
pub fn cut_out(bytes: &[u8]) -> Result<Vec<u8>> {
    use image::{ImageDecoder, ImageEncoder};
    let fail = |e: &dyn std::fmt::Display| EngineError::Other(e.to_string());
    let model = nova_matte::Matte::shared()
        .ok_or_else(|| EngineError::Other("the subject model is not installed (models folder beside the app)".into()))?
        .map_err(|e| fail(&e))?;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|e| fail(&e))?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(512 << 20);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|e| fail(&e))?;
    // Only an RGB profile still describes the samples once they are RGB.
    let profile = decoder.icc_profile().ok().flatten().filter(|p| p.get(16..20) == Some(b"RGB "));
    let mut img = image::DynamicImage::from_decoder(decoder).map_err(|e| fail(&e))?.into_rgba8();
    let (width, height) = img.dimensions();
    // The model reads a small picture; give it a box-averaged copy of large ones.
    let step = width.max(height).div_ceil(nova_matte::MAX_SIDE as u32).max(1);
    let small = if step > 1 { image::imageops::thumbnail(&img, (width / step).max(1), (height / step).max(1)) } else { img.clone() };
    let rgb: Vec<[f32; 3]> = small.pixels().map(|p| [p.0[0], p.0[1], p.0[2]].map(|v| f32::from(v) / 255.0)).collect();
    let alpha = model.alpha(&rgb, small.width() as usize, small.height() as usize).map_err(|e| fail(&e))?;
    if !alpha.iter().any(|&a| a >= 0.5) {
        return Err(EngineError::Other("no subject was found in the picture".into()));
    }
    let mask = image::GrayImage::from_raw(
        small.width(),
        small.height(),
        alpha.iter().map(|a| (a * 255.0).round().clamp(0.0, 255.0) as u8).collect(),
    )
    .ok_or_else(|| EngineError::Other("unexpected mask size".into()))?;
    let mask = if step > 1 { image::imageops::resize(&mask, width, height, image::imageops::FilterType::Triangle) } else { mask };
    for (pixel, m) in img.pixels_mut().zip(mask.pixels()) {
        pixel.0[3] = ((u16::from(pixel.0[3]) * u16::from(m.0[0]) + 127) / 255) as u8;
    }
    let mut out = Vec::new();
    let mut encoder = image::codecs::png::PngEncoder::new(&mut out);
    if let Some(p) = profile {
        // A PNG that can't carry the profile is still the cut-out.
        let _ = encoder.set_icc_profile(p);
    }
    encoder.write_image(&img, width, height, image::ExtendedColorType::Rgba8).map_err(|e| fail(&e))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// With `NOVA_MODELS` pointing at a model this cuts the picture out; without one it fails and
    /// leaves the file alone.
    #[test]
    fn removing_a_background_replaces_the_picture_or_changes_nothing() {
        let mut s = Session::new();
        s.execute("file.new", &json!({})).unwrap();
        let mut png = Vec::new();
        let square = image::RgbImage::from_fn(64, 64, |x, y| if (16..48).contains(&x) && (16..48).contains(&y) { image::Rgb([230, 40, 40]) } else { image::Rgb([250, 250, 250]) });
        square.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        use base64::Engine as _;
        let placed = s.execute("image.place", &json!({"data": base64::engine::general_purpose::STANDARD.encode(&png)})).unwrap();
        let (id, before) = (placed["id"].clone(), placed["image"].as_str().unwrap().to_string());
        let result = s.execute("image.removeBackground", &json!({"ids": [id]}));
        let doc = s.doc().unwrap();
        let now = doc.images.len();
        if nova_matte::find_model().is_none() {
            assert!(result.is_err() && now == 1, "{result:?}");
            return;
        }
        assert_eq!(result.unwrap()["changed"], 1);
        assert_eq!(now, 2, "the original stays for undo");
        let (_, data) = doc.images.iter().find(|(h, _)| **h != before).unwrap();
        let cut = image::load_from_memory(&data.bytes).unwrap().into_rgba8();
        assert!(cut.get_pixel(32, 32).0[3] > 200 && cut.get_pixel(2, 2).0[3] < 40, "{:?} {:?}", cut.get_pixel(32, 32), cut.get_pixel(2, 2));
    }
}
