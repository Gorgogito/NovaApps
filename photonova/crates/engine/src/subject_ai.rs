//! Select Subject and Select Sky with trained models (`nova-matte`), when one is installed beside the app.
//! Without one, the callers keep using the classical selector in `photonova-algo`.

use photonova_geom::Rect;
use photonova_algo::segment::Sampler;
use photonova_algo::selection::Region;

/// Coverage below this (out of 255) is the model's background haze.
const FLOOR: u8 = 8;

/// `None` when no model is installed. Otherwise the subject over `canvas` (`Ok(None)`: the model
/// found nothing it is sure of), or why the model could not run.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn select(sampler: &dyn Sampler, canvas: Rect) -> Option<Result<Option<Region>, String>> {
    select_with(nova_matte::Matte::shared(), sampler, canvas)
}

/// The sky over `canvas` with the sky model; `None` when it is not installed.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn select_sky(sampler: &dyn Sampler, canvas: Rect) -> Option<Result<Option<Region>, String>> {
    select_with(nova_matte::Matte::shared_of(nova_matte::Kind::Sky), sampler, canvas)
}

#[cfg(not(target_arch = "wasm32"))]
fn select_with(model: Option<Result<std::sync::Arc<nova_matte::Matte>, nova_matte::MatteError>>, sampler: &dyn Sampler, canvas: Rect) -> Option<Result<Option<Region>, String>> {
    let model = match model? {
        Ok(m) => m,
        Err(e) => return Some(Err(e.to_string())),
    };
    if canvas.width() < 4 || canvas.height() < 4 {
        return Some(Ok(None));
    }
    let (width, height) = (canvas.width() as usize, canvas.height() as usize);
    let step = width.max(height).div_ceil(nova_matte::MAX_SIDE).max(1);
    let img = sampler.rgb_scaled(canvas, step);
    Some(model.alpha(&img.px, img.w, img.h).map(|alpha| region(&alpha, img.w, img.h, canvas)).map_err(|e| e.to_string()))
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn select(_: &dyn Sampler, _: Rect) -> Option<Result<Option<Region>, String>> {
    None
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn select_sky(_: &dyn Sampler, _: Rect) -> Option<Result<Option<Region>, String>> {
    None
}

/// The coverage `alpha` (`w` × `h`, a scaled copy of `canvas`) at full size, cropped to its box.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn region(alpha: &[f32], w: usize, h: usize, canvas: Rect) -> Option<Region> {
    // Nothing the model is at least half sure of is no subject.
    if w == 0 || h == 0 || !alpha.iter().any(|&a| a >= 0.5) {
        return None;
    }
    let (width, height) = (canvas.width() as usize, canvas.height() as usize);
    let at = |x: usize, y: usize| alpha.get(y * w + x).copied().unwrap_or(0.0);
    let place = |i: usize, from: usize, to: usize| {
        let p = ((i as f32 + 0.5) * from as f32 / to as f32 - 0.5).clamp(0.0, (from - 1) as f32);
        let a = p as usize;
        (a, (a + 1).min(from - 1), p - a as f32)
    };
    let mut full = vec![0u8; width.checked_mul(height)?];
    let columns: Vec<_> = (0..width).map(|x| place(x, w, width)).collect();
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    for (y, row) in full.chunks_mut(width).enumerate() {
        let (y0, y1, fy) = place(y, h, height);
        for (x, (v, &(x0, x1, fx))) in row.iter_mut().zip(&columns).enumerate() {
            let a = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * fx;
            let b = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * fx;
            let c = ((a + (b - a) * fy) * 255.0).round().clamp(0.0, 255.0) as u8;
            if c >= FLOOR {
                *v = c;
                (left, top) = (left.min(x), top.min(y));
                (right, bottom) = (right.max(x + 1), bottom.max(y + 1));
            }
        }
    }
    if right <= left || bottom <= top {
        return None;
    }
    let mut mask = Vec::with_capacity((right - left) * (bottom - top));
    for row in full.chunks(width).skip(top).take(bottom - top) {
        mask.extend_from_slice(row.get(left..right)?);
    }
    let bbox = Rect::new(canvas.x0 + left as i32, canvas.y0 + top as i32, canvas.x0 + right as i32, canvas.y0 + bottom as i32);
    Some(Region { bbox, mask })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_region_is_cropped_to_the_subject() {
        let canvas = Rect::new(10, 20, 14, 24);
        let mut alpha = vec![0.0; 16];
        alpha[5] = 1.0;
        alpha[6] = 1.0;
        let r = region(&alpha, 4, 4, canvas).unwrap();
        assert_eq!(r.bbox, Rect::new(11, 21, 13, 22));
        assert_eq!(r.mask, vec![255, 255]);
        assert!(region(&[0.3; 16], 4, 4, canvas).is_none(), "nothing sure enough");
    }
}
