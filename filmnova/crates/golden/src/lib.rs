//! Golden-image tests for FilmNova's renderer (test-only crate; the library is empty).
//!
//! `tests/golden.rs` builds small procedural projects (no media files), renders one frame of each
//! through the CPU reference compositor (`filmnova-render`) and compares it with a committed PNG
//! in `goldens/` using `filmnova_testkit::golden`. The same scenes are composited on the GPU
//! (`filmnova-gpu`) when an adapter is available and compared with the CPU result.
//!
//! Regenerate references with `FILMNOVA_BLESS=1 cargo test -p filmnova-golden`.
