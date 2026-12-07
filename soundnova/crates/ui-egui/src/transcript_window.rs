//! Window ▸ Transcript: what the selected audio track says, as timed lines. Recognition runs on
//! this computer (see [`soundnova_engine::transcribe`]); only downloading a model uses the network.

use crate::SoundApp;
use crate::i18n::{tr, trf};
use crate::theme::{Tokens, regular};
use egui::vec2;
use serde_json::json;
use soundnova_engine::speech::{self, models};
use soundnova_engine::transcribe::{self, TimelineTranscript};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};

const COMMAND: &str = "window.transcript";

/// Spoken languages offered, as (code, name); the empty code detects it from the audio.
const LANGUAGES: &[(&str, &str)] = &[("es", "Spanish"), ("en", "English"), ("pt", "Portuguese"), ("", "Detect")];

/// What a worker thread reports.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
enum Event {
    Progress(f32, String),
    Done(Result<Option<TimelineTranscript>, String>),
}

struct Running {
    events: Receiver<Event>,
    stop: Arc<AtomicBool>,
    fraction: f32,
    status: String,
    /// The session it listens to: its result is not shown in another one.
    session: Option<String>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub struct TranscriptState {
    pub open: bool,
    /// Chosen model id; empty = the best one downloaded.
    model: String,
    /// Chosen language code; `None` = the session's Transcription Settings, else Spanish.
    language: Option<String>,
    running: Option<Running>,
    error: Option<String>,
}

/// Handle `window.transcript`.
pub fn run(app: &mut SoundApp, id: &str, p: &serde_json::Value) -> Option<serde_json::Value> {
    if id != COMMAND {
        return None;
    }
    app.transcript.open = p.get("value").and_then(serde_json::Value::as_bool).unwrap_or(!app.transcript.open);
    Some(json!({"value": app.transcript.open}))
}

/// Run `work` off the UI thread, reporting its progress and its one result.
#[cfg(not(target_arch = "wasm32"))]
fn spawn(
    app: &mut SoundApp,
    ctx: &egui::Context,
    work: impl FnOnce(&mut dyn FnMut(f32, &str) -> bool) -> Result<Option<TimelineTranscript>, String> + Send + 'static,
) {
    let (send, events) = std::sync::mpsc::channel();
    let stop = Arc::new(AtomicBool::new(false));
    let (stopped, ctx) = (Arc::clone(&stop), ctx.clone());
    let started = std::thread::Builder::new().name("transcript".into()).spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            work(&mut |fraction, status| {
                let _ = send.send(Event::Progress(fraction, status.to_string()));
                ctx.request_repaint();
                !stopped.load(Ordering::Relaxed)
            })
        }))
        .unwrap_or_else(|_| Err("the transcription stopped unexpectedly".into()));
        let _ = send.send(Event::Done(result));
        ctx.request_repaint();
    });
    match started {
        Ok(_) => {
            app.transcript.error = None;
            app.transcript.running = Some(Running { events, stop, fraction: 0.0, status: String::new(), session: app.engine.path.clone() });
        }
        Err(e) => app.transcript.error = Some(e.to_string()),
    }
}

#[cfg(target_arch = "wasm32")]
fn spawn(
    app: &mut SoundApp,
    _: &egui::Context,
    _: impl FnOnce(&mut dyn FnMut(f32, &str) -> bool) -> Result<Option<TimelineTranscript>, String> + 'static,
) {
    app.transcript.error = Some("speech to text is not available in the browser".into());
}

fn poll(app: &mut SoundApp) {
    let Some(running) = app.transcript.running.as_mut() else { return };
    let done = loop {
        match running.events.try_recv() {
            Ok(Event::Progress(fraction, status)) => {
                running.fraction = fraction;
                running.status = status;
            }
            Ok(Event::Done(result)) => break result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => break Err("the transcription stopped unexpectedly".into()),
        }
    };
    let same_session = running.session == app.engine.path;
    app.transcript.running = None;
    match done {
        Ok(Some(t)) if same_session && app.engine.session().track(t.track).is_some() => {
            app.engine.transcript = Some(t);
            app.engine.save_transcript();
        }
        Ok(_) => {}
        Err(e) => app.transcript.error = Some(e),
    }
}

fn transcribe_now(app: &mut SoundApp, ctx: &egui::Context, model: String, language: String) {
    let language = Some(language).filter(|l| !l.is_empty());
    match transcribe::prepare(&app.engine, None, None, language) {
        Err(e) => app.transcript.error = Some(e),
        Ok(job) => spawn(app, ctx, move |progress| {
            if !progress(0.0, "Loading the model") {
                return Ok(None);
            }
            let transcriber = transcribe::load(&model).map_err(|e| e.to_string())?;
            match job.run(transcriber.as_ref(), &mut |f, s| progress(f, s)) {
                Ok(t) => Ok(Some(t)),
                Err(speech::SpeechError::Cancelled) => Ok(None),
                Err(e) => Err(e.to_string()),
            }
        }),
    }
}

#[cfg(feature = "speech-download")]
fn download_button(app: &mut SoundApp, ui: &mut egui::Ui, model: &'static models::ModelInfo) {
    let Some(dir) = transcribe::models_dir() else { return };
    let megabytes = models::missing_bytes(&dir, model) / 1_000_000;
    if ui.button(trf("Download model ({} MB)", &[&megabytes])).on_hover_text(tr("Downloads from Hugging Face. Done once.")).clicked() {
        let ctx = ui.ctx().clone();
        spawn(app, &ctx, move |progress| {
            let result = models::download(&dir, model, &mut |done, total, file| progress(done as f32 / total.max(1) as f32, file));
            match result {
                Ok(()) | Err(speech::SpeechError::Cancelled) => Ok(None),
                Err(e) => Err(e.to_string()),
            }
        });
    }
}

#[cfg(not(feature = "speech-download"))]
fn download_button(_: &mut SoundApp, ui: &mut egui::Ui, _: &'static models::ModelInfo) {
    ui.label(tr("This model is not downloaded."));
}

pub fn show(app: &mut SoundApp, ctx: &egui::Context) {
    poll(app);
    let mut open = app.transcript.open;
    if !open {
        return;
    }
    let corner = ctx.content_rect().right_top() + vec2(-640.0, 190.0);
    egui::Window::new(tr("Transcript"))
        .open(&mut open)
        .default_pos(corner)
        .default_size(vec2(460.0, 420.0))
        .resizable(true)
        .show(ctx, |ui| body(app, ui));
    // The close button must not be undone by a command run from inside the window.
    app.transcript.open &= open;
}

fn body(app: &mut SoundApp, ui: &mut egui::Ui) {
    if !speech::available() {
        ui.label(tr("Speech to text is not available in this build."));
        return;
    }
    let dim = Tokens::current().text_dim;
    ui.label(
        egui::RichText::new(tr("Listens to the selected audio track (or the selected range) on this computer. The audio never leaves it."))
            .font(regular(11.0))
            .color(dim),
    );
    let dir = transcribe::models_dir();
    let installed = |m: &models::ModelInfo| dir.as_ref().is_some_and(|d| models::installed(d, m));
    let chosen = models::find(&app.transcript.model)
        .or_else(|| transcribe::default_model().and_then(models::find))
        .or_else(|| models::find(models::DEFAULT_MODEL));
    let Some(model) = chosen else { return };
    let mut language =
        app.transcript.language.clone().or_else(|| app.engine.transcription_language()).unwrap_or_else(|| transcribe::DEFAULT_LANGUAGE.into());
    let busy = app.transcript.running.is_some();
    ui.add_enabled_ui(!busy, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("Model"));
            egui::ComboBox::from_id_salt("transcript_model").selected_text(model.id).show_ui(ui, |ui| {
                for m in models::catalogue() {
                    let label = if installed(m) { m.id.to_string() } else { trf("{} (not downloaded)", &[&m.id]) };
                    if ui.selectable_label(m.id == model.id, label).clicked() {
                        app.transcript.model = m.id.to_string();
                    }
                }
            });
            ui.label(tr("Language"));
            let name = |code: &str| LANGUAGES.iter().find(|(c, _)| *c == code).map_or_else(|| code.to_string(), |(_, n)| tr(n).to_string());
            egui::ComboBox::from_id_salt("transcript_language").selected_text(name(&language)).show_ui(ui, |ui| {
                for (code, _) in LANGUAGES {
                    if ui.selectable_value(&mut language, code.to_string(), name(code)).clicked() {
                        app.transcript.language = Some(code.to_string());
                    }
                }
            });
        });
        if installed(model) {
            if ui.button(tr("Transcribe")).clicked() {
                let ctx = ui.ctx().clone();
                transcribe_now(app, &ctx, model.id.to_string(), language.clone());
            }
        } else {
            download_button(app, ui, model);
        }
    });
    if let Some(running) = &app.transcript.running {
        ui.horizontal(|ui| {
            ui.add(egui::ProgressBar::new(running.fraction.clamp(0.0, 1.0)).desired_width(260.0).text(status_text(&running.status)));
            if ui.button(tr("Stop")).clicked() {
                running.stop.store(true, Ordering::Relaxed);
            }
        });
    }
    if let Some(e) = &app.transcript.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    let Some(t) = &app.engine.transcript else { return };
    ui.separator();
    ui.label(egui::RichText::new(trf("Track: {}. Check names and figures against the audio.", &[&t.track_name])).font(regular(11.0)).color(dim));
    let mut go = None;
    let (mut copy, mut save) = (None, None);
    ui.horizontal(|ui| {
        if ui.button(tr("Copy text")).clicked() {
            copy = Some(t.text());
        }
        if ui.button(tr("Save text...")).clicked() {
            save = Some("txt");
        }
        if ui.button(tr("Save subtitles (SRT)...")).clicked() {
            save = Some("srt");
        }
    });
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for line in &t.lines {
            ui.horizontal_top(|ui| {
                if ui.small_button(clock(t.seconds(line.start))).on_hover_text(tr("Select this line on the timeline")).clicked() {
                    go = Some(json!({"tracks": [t.track.0], "start": line.start, "end": line.end}));
                }
                ui.add(egui::Label::new(&line.text).wrap());
            });
        }
    });
    if let Some(text) = copy {
        ui.ctx().copy_text(text);
    }
    if let Some(selection) = go {
        // `SoundApp::run` puts a refusal in the status line.
        let _ = app.run("edit.select", selection);
    }
    if let Some(format) = save {
        let name = format!("{}.{format}", t_name(app));
        let path = app.services.pick_save.as_ref().and_then(|pick| pick("transcript.export", &name));
        if let Some(path) = path
            && let Err(e) = app.run("transcript.export", json!({"path": path, "format": format}))
        {
            app.transcript.error = Some(e);
        }
    }
}

/// A worker's status in the interface language; the recogniser appends a percentage to one.
fn status_text(status: &str) -> String {
    match status.strip_prefix("Transcribing ") {
        Some(percent) => format!("{} {percent}", tr("Transcribing")),
        None => tr(status).to_string(),
    }
}

/// The transcribed track's name, usable as a file name.
fn t_name(app: &SoundApp) -> String {
    let name = app.engine.transcript.as_ref().map(|t| t.track_name.as_str()).unwrap_or_default();
    let clean: String = name.chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).collect();
    if clean.trim().is_empty() { "transcript".into() } else { clean }
}

fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_and_shows_the_lines() {
        use egui_kittest::kittest::Queryable;
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(700.0, 600.0)).build_ui_state(
            |ui, app: &mut SoundApp| show(app, &ui.ctx().clone()),
            {
                let mut app = SoundApp::new(soundnova_engine::demo::demo_engine(), None, Default::default());
                app.run("window.transcript", json!({})).unwrap();
                let track = app.engine.session().tracks[0].id;
                app.engine.transcript = Some(TimelineTranscript {
                    track,
                    track_name: "Voz".into(),
                    language: "es".into(),
                    model: "whisper-base".into(),
                    rate: 48_000.0,
                    lines: vec![transcribe::Line { start: 96_000, end: 144_000, text: "Hola a todos.".into() }],
                });
                app
            },
        );
        h.run_steps(3);
        assert!(h.state().transcript.open);
        if speech::available() {
            h.get_by_label("00:02").click();
            h.run_steps(3);
            let edit = &h.state().engine.session().edit;
            assert_eq!((edit.selection.start, edit.selection.end), (96_000, 144_000));
        }
        assert_eq!(clock(3_725.0), "1:02:05");
    }
}
