//! Set Alternate Text ▸ Suggest a description: a vision model run on this computer by Ollama
//! (`pdfnova-ai`) looks at the figure's picture. The suggestion is shown first; it becomes the
//! figure's text only when the user takes it.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

use base64::Engine as _;
use pdfnova_ai::{Language, Ollama, TaskError};
use pdfnova_engine::{DocId, export::ExportSource};
use pdfnova_render::{PageRenderer, RenderRequest};

use crate::widgets;

/// Longest side, in pixels, of the picture the model looks at.
const PICTURE_SIDE: f32 = 1024.0;

enum Message {
    Token(String),
    Done(Result<String, TaskError>),
}

/// The figure a suggestion is about.
pub(crate) type About = (DocId, u32);

struct Job {
    receiver: mpsc::Receiver<Message>,
    cancel: Arc<AtomicBool>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub(crate) struct Suggestion {
    pub(crate) ollama: Ollama,
    about: Option<About>,
    job: Option<Job>,
    text: String,
    error: Option<String>,
}

/// What the worker needs to draw the figure.
pub(crate) struct Picture {
    pub source: ExportSource,
    pub request: RenderRequest,
}

impl Suggestion {
    /// Drop the suggestion and stop whatever is writing it.
    pub(crate) fn forget(&mut self) {
        self.about = None;
        self.job = None;
        self.text.clear();
        self.error = None;
    }

    fn start(&mut self, ctx: &egui::Context, about: About, picture: Picture) {
        self.forget();
        self.about = Some(about);
        let (sender, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let (ctx, stop, ollama) = (ctx.clone(), cancel.clone(), self.ollama.clone());
        let language = if crate::i18n::current().code().starts_with("es") { Language::Spanish } else { Language::English };
        let spawned = std::thread::Builder::new().name("alt-text".into()).spawn(move || {
            let send = |m| {
                let _ = sender.send(m);
                ctx.request_repaint();
            };
            let result = suggest(&ollama, picture, language, &mut |piece| {
                send(Message::Token(piece.to_string()));
                !stop.load(Ordering::Relaxed)
            });
            send(Message::Done(result));
        });
        match spawned {
            Ok(_) => self.job = Some(Job { receiver, cancel }),
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn receive(&mut self) {
        let Some(job) = &self.job else { return };
        loop {
            match job.receiver.try_recv() {
                Ok(Message::Token(piece)) => self.text.push_str(&piece),
                Ok(Message::Done(Ok(text))) => {
                    self.text = text;
                    break;
                }
                Ok(Message::Done(Err(error))) => {
                    self.text.clear();
                    self.error = Some(explain(&error));
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.error = Some(explain(&TaskError::Server("the assistant stopped unexpectedly".into())));
                    break;
                }
            }
        }
        self.job = None;
    }

    /// The button and the suggestion for the figure `about`. Returns the text the user takes.
    pub(crate) fn show(&mut self, ui: &mut egui::Ui, about: About, enabled: bool, picture: impl FnOnce() -> Option<Picture>) -> Option<String> {
        // A suggestion for another figure is not shown under this one.
        if self.about.is_some_and(|a| a != about) || !enabled {
            self.forget();
        }
        self.receive();
        let mut taken = None;
        if self.job.is_some() {
            ui.horizontal(|ui| {
                if ui.button(tl!("Stop")).clicked() {
                    self.forget();
                }
                ui.spinner();
                ui.label(tl!("The model is thinking… the first answer takes longer."));
            });
        } else if ui.add_enabled(enabled, egui::Button::new(tl!("Suggest a description (local AI)"))).clicked() {
            match picture() {
                Some(picture) => self.start(ui.ctx(), about, picture),
                None => {
                    self.about = Some(about);
                    self.error = Some(tl!("No preview").into());
                }
            }
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        if !self.text.is_empty() {
            ui.add(egui::Label::new(&self.text).wrap().selectable(true));
            ui.label(egui::RichText::new(tl!("Check it against the figure: the model can be wrong.")).small());
            if self.job.is_none() && widgets::pill_button(ui, tl!("Use this description"), false).clicked() {
                taken = Some(std::mem::take(&mut self.text));
            }
        }
        taken
    }
}

fn explain(error: &TaskError) -> String {
    match error {
        TaskError::NotRunning => tl!("Ollama is not running. Open Ollama and try again.").into(),
        TaskError::NoText => tl!("Ollama has no model that can see pictures. Install one, for example: ollama pull qwen3-vl:8b").into(),
        TaskError::Cancelled => tl!("Stopped.").into(),
        TaskError::Server(m) => crate::i18n::fmt(tl!("The model could not answer: {m}"), &[("m", m)]),
    }
}

/// Pick a vision model, draw the figure and ask. `NoText` stands for "no model can see pictures".
fn suggest(ollama: &Ollama, picture: Picture, language: Language, token: &mut dyn FnMut(&str) -> bool) -> Result<String, TaskError> {
    let models = ollama.models()?;
    let model = pdfnova_ai::vision_model(&models).ok_or(TaskError::NoText)?;
    let png = pdfnova_engine::guard(|| {
        let mut renderer = PageRenderer::new(picture.source.bytes, picture.source.config);
        let out = renderer.render(picture.request);
        if let Some(e) = out.error {
            return Err(TaskError::Server(e.to_string()));
        }
        pdfnova_engine::export::encode_png(out.width, out.height, &out.rgba).map_err(TaskError::Server)
    })
    .unwrap_or_else(|e| Err(TaskError::Server(e)))?;
    pdfnova_ai::describe(ollama, &model.name, &base64::engine::general_purpose::STANDARD.encode(png), language, token)
}

/// The longest side the model gets, given the figure's size on the page.
pub(crate) fn picture_scale(width: f32, height: f32) -> f32 {
    (PICTURE_SIDE / width.max(height).max(1.0)).clamp(0.05, 8.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PdfNovaApp;
    use egui_kittest::{Harness, kittest::Queryable};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;

    /// One tagged figure: a black bar.
    const FIGURE: &[u8] = b"%PDF-1.7
1 0 obj << /Type /Catalog /Pages 2 0 R /MarkInfo << /Marked true >> /StructTreeRoot 5 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 4 0 R /StructParents 0 >> endobj
4 0 obj << /Length 40 >> stream
/Figure << /MCID 0 >> BDC 10 10 80 40 re f EMC
endstream endobj
5 0 obj << /Type /StructTreeRoot /K 6 0 R >> endobj
6 0 obj << /S /Figure /P 5 0 R /Pg 3 0 R /K 0 >> endobj
trailer << /Root 1 0 R >>
%%EOF";

    /// An Ollama that has one vision model and always answers the same; returns its port.
    fn fake() -> (u16, mpsc::Receiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (send, receive) = mpsc::channel();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let (mut first, mut length) = (String::new(), 0);
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if first.is_empty() {
                        first = line.clone();
                    }
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = v.trim().parse().unwrap();
                    }
                    if line.trim().is_empty() {
                        break;
                    }
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                let reply = if first.starts_with("GET") {
                    r#"{"models":[{"name":"qwen3-vl:8b","capabilities":["completion","vision"]}]}"#
                } else {
                    send.send(String::from_utf8(body).unwrap()).unwrap();
                    "{\"message\":{\"content\":\"A black bar.\"},\"done\":true}\n"
                };
                write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).unwrap();
            }
        });
        (port, receive)
    }

    #[test]
    fn a_suggested_description_is_shown_and_taken_only_on_request() {
        let (port, requests) = fake();
        let mut h = Harness::builder().with_size(egui::vec2(1200.0, 900.0)).build_eframe(move |_| {
            let mut app = PdfNovaApp::new();
            app.set_option("language", "en").unwrap();
            app.open_bytes("figure.pdf", None, FIGURE.to_vec()).unwrap();
            app.alt_ai.ollama = Ollama::on_port(port);
            app.start_alt_text();
            app
        });
        h.run_steps(3);
        assert_eq!(h.state().alt_draft.figures.len(), 1);
        h.get_by_label("Suggest a description (local AI)").click();
        let sent = (0..500).find_map(|_| {
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(10));
            requests.try_recv().ok()
        });
        let sent = sent.expect("the model was asked");
        assert!(sent.contains("\"images\":[\"iVBOR"), "a PNG goes with the question");
        for _ in 0..500 {
            h.run_steps(1);
            if h.state().alt_ai.job.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        h.run_steps(2);
        // Shown, not yet the figure's text.
        assert_eq!(h.state().alt_draft.texts[0], "");
        h.get_by_label("Use this description").click();
        h.run_steps(2);
        assert_eq!(h.state().alt_draft.texts[0], "A black bar.");
    }
}
