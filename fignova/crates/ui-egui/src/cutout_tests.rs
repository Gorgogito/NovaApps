//! «Quitar fondo» no espera al modelo: el comando vuelve enseguida y el resultado se aplica
//! cuando termina el hilo.

use super::*;
use serde_json::json;

/// Without a model the thread fails, and the picture stays as it was; with one, the cut-out is
/// added next to the original. Either way the command itself returns before the thread is done.
#[test]
fn removing_a_background_runs_off_the_main_thread_and_applies_when_done() {
    use base64::Engine as _;
    let mut app = FigApp::new(Session::empty(), Box::new(NoDialogs));
    app.session.execute("file.new", &json!({})).unwrap();
    let mut png = Vec::new();
    image::RgbImage::from_fn(64, 64, |x, y| if (16..48).contains(&x) && (16..48).contains(&y) { image::Rgb([230, 40, 40]) } else { image::Rgb([250, 250, 250]) })
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let placed = app.session.execute("image.place", &json!({"data": base64::engine::general_purpose::STANDARD.encode(&png)})).unwrap();
    let id = placed["id"].clone();
    assert_eq!(app.session.doc().unwrap().images.len(), 1);

    assert!(app.run("image.removeBackground", json!({"ids": [id]})).is_none());
    assert!(app.cutout.is_some(), "the work went to another thread");
    let ctx = egui::Context::default();
    let start = std::time::Instant::now();
    while app.cutout.is_some() {
        assert!(start.elapsed().as_secs() < 120, "the cut-out never finished");
        app.finish_cutout(&ctx);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let images = app.session.doc().unwrap().images.len();
    if nova_matte::find_model().is_none() {
        assert_eq!(images, 1, "without a model nothing changes");
        assert!(app.ui.last_error.is_some());
    } else {
        assert_eq!(images, 2, "the original stays for undo");
    }
}

struct NoDialogs;
impl Services for NoDialogs {}
