//! The AI assistant dialog: summarise, ask about and translate the open document with a model run
//! on this computer by Ollama (`pdfnova-ai`). Nothing starts until the user presses the button;
//! reading the pages and talking to the model happen on a worker thread.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

use pdfnova_ai::{Language, Model, Ollama, Outcome, Task, TaskError};
use pdfnova_engine::{DocId, export::ExportSource};
use pdfnova_render::{PageRenderer, text::TextFilter};

use crate::{PdfNovaApp, theme, widgets};

/// What the dialog is doing for the user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Tab {
    #[default]
    Summary,
    Ask,
    Translate,
}

enum Message {
    Models(Result<Vec<Model>, TaskError>),
    Reading(usize, usize),
    Step(usize, usize),
    Token(String),
    Done(Result<Outcome, TaskError>),
}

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
enum Progress {
    #[default]
    Idle,
    Reading(usize, usize),
    Thinking(usize, usize),
}

#[derive(Default)]
pub(crate) struct Draft {
    pub(crate) tab: Tab,
    ollama: Ollama,
    question: String,
    /// Translate the whole document rather than the current page.
    whole_document: bool,
    to_english: bool,
    /// The user's choice; `None`: the default for the task.
    model: Option<String>,
    models: Option<Result<Vec<Model>, TaskError>>,
    listing: Option<Job>,
    job: Option<Job>,
    progress: Progress,
    /// The answer, and the document state and tab it belongs to.
    answer: String,
    about: Option<(DocId, u64, Tab)>,
    finished: Option<Result<Outcome, TaskError>>,
}

/// Translation needs a model that keeps who is who; the others answer faster.
fn default_for(tab: Tab, models: &[Model]) -> Option<&Model> {
    let careful = (tab == Tab::Translate).then(|| models.iter().find(|m| m.name.starts_with("qwen3"))).flatten();
    careful.or_else(|| pdfnova_ai::default_model(models))
}

fn spawn(ctx: &egui::Context, work: impl FnOnce(&dyn Fn(Message), &AtomicBool) + Send + 'static) -> Result<Job, String> {
    let (sender, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let (ctx, stop) = (ctx.clone(), cancel.clone());
    std::thread::Builder::new()
        .name("assistant".into())
        .spawn(move || {
            let send = |m| {
                let _ = sender.send(m);
                ctx.request_repaint();
            };
            work(&send, &stop);
        })
        .map_err(|e| e.to_string())?;
    Ok(Job { receiver, cancel })
}

/// The text of `pages` (0-based), numbered from 1.
fn read(source: ExportSource, pages: &[usize], send: &dyn Fn(Message), cancel: &AtomicBool) -> Result<Vec<(usize, String)>, TaskError> {
    let total = pages.len();
    let outcome = pdfnova_engine::guard(|| {
        let mut renderer = PageRenderer::new(source.bytes, source.config);
        let mut texts = Vec::with_capacity(total);
        for (i, &page) in pages.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Err(TaskError::Cancelled);
            }
            send(Message::Reading(i + 1, total));
            let text = renderer
                .filtered_text(page, TextFilter::default())
                .map_err(|e| TaskError::Server(format!("page {}: {e}", page.saturating_add(1))))?
                .plain_text();
            texts.push((page.saturating_add(1), text));
        }
        Ok(texts)
    });
    outcome.unwrap_or_else(|e| Err(TaskError::Server(e)))
}

impl Draft {
    /// Drop the answer and whatever is still writing it.
    fn forget(&mut self) {
        self.job = None;
        self.progress = Progress::Idle;
        self.answer.clear();
        self.finished = None;
        self.about = None;
    }

    /// Stop the running task; what was already answered stays.
    pub(crate) fn cancel(&mut self) {
        if self.job.take().is_some() {
            self.finished = Some(Err(TaskError::Cancelled));
            self.progress = Progress::Idle;
        }
    }

    fn list_models(&mut self, ctx: &egui::Context) {
        let ollama = self.ollama.clone();
        self.models = None;
        match spawn(ctx, move |send, _| send(Message::Models(ollama.models()))) {
            Ok(job) => self.listing = Some(job),
            Err(e) => self.models = Some(Err(TaskError::Server(e))),
        }
    }

    fn start(&mut self, ctx: &egui::Context, source: ExportSource, current: usize, model: String, about: (DocId, u64, Tab)) {
        let tab = about.2;
        let task = match tab {
            Tab::Summary => Task::Summarize,
            Tab::Ask => Task::Ask(self.question.trim().to_string()),
            Tab::Translate => Task::Translate,
        };
        let pages: Vec<usize> = if tab == Tab::Translate && !self.whole_document { vec![current] } else { (0..source.pages).collect() };
        let language = if tab == Tab::Translate {
            if self.to_english { Language::English } else { Language::Spanish }
        } else if crate::i18n::current().code().starts_with("es") {
            Language::Spanish
        } else {
            Language::English
        };
        let ollama = self.ollama.clone();
        self.job = None;
        self.answer.clear();
        self.finished = None;
        self.about = Some(about);
        self.progress = Progress::Reading(0, pages.len());
        let work = move |send: &dyn Fn(Message), cancel: &AtomicBool| {
            let going = || !cancel.load(Ordering::Relaxed);
            let result = read(source, &pages, send, cancel).and_then(|texts| {
                pdfnova_ai::run(
                    &ollama,
                    &model,
                    &task,
                    &texts,
                    language,
                    &mut |i, n| {
                        send(Message::Step(i, n));
                        going()
                    },
                    &mut |piece| {
                        send(Message::Token(piece.to_string()));
                        going()
                    },
                )
            });
            send(Message::Done(result));
        };
        match spawn(ctx, work) {
            Ok(job) => self.job = Some(job),
            Err(e) => {
                self.progress = Progress::Idle;
                self.finished = Some(Err(TaskError::Server(e)));
            }
        }
    }

    fn receive(&mut self) {
        if let Some(job) = &self.listing
            && let Ok(Message::Models(models)) = job.receiver.try_recv()
        {
            self.models = Some(models);
            self.listing = None;
        }
        let Some(job) = &self.job else { return };
        loop {
            match job.receiver.try_recv() {
                Ok(Message::Reading(i, n)) => self.progress = Progress::Reading(i, n),
                Ok(Message::Step(i, n)) => self.progress = Progress::Thinking(i, n),
                Ok(Message::Token(piece)) => self.answer.push_str(&piece),
                Ok(Message::Done(result)) => {
                    self.finished = Some(result);
                    break;
                }
                Ok(Message::Models(_)) => {}
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.finished = Some(Err(TaskError::Server("the assistant stopped unexpectedly".into())));
                    break;
                }
            }
        }
        self.job = None;
        self.progress = Progress::Idle;
    }
}

fn explain(error: &TaskError) -> String {
    match error {
        TaskError::NotRunning => tl!("Ollama is not running. Open Ollama and try again.").into(),
        TaskError::NoText => tl!("These pages have no text. Scanned pages need text recognition (OCR) first.").into(),
        TaskError::Cancelled => tl!("Stopped.").into(),
        TaskError::Server(m) => crate::i18n::fmt(tl!("The model could not answer: {m}"), &[("m", m)]),
    }
}

/// The dialog's contents. Returns `true` when it should close.
pub(crate) fn body(ui: &mut egui::Ui, app: &mut PdfNovaApp) -> bool {
    ui.label(egui::RichText::new(tl!("AI assistant")).font(theme::semibold(18.0)));
    ui.label(tl!("Runs on this computer with Ollama: the document does not leave it. Check important data in the document."));
    ui.add_space(8.0);
    let Some((view, id)) = app.active_ids() else { return true };
    let Some(doc) = app.session.get(id) else { return true };
    if let Err(error) = doc.check_copying() {
        app.assistant.cancel();
        ui.label(error.to_string());
        return ui.button(tl!("Close")).clicked();
    }
    let generation = doc.edit_generation();
    let pages = doc.info.pages.len();
    let current = app.views.get(view).map_or(0, |v| v.current);

    let draft = &mut app.assistant;
    // An answer about another document, or about the text before an edit, is not shown.
    if draft.about.is_some_and(|(d, g, _)| (d, g) != (id, generation)) {
        draft.forget();
    }
    if draft.models.is_none() && draft.listing.is_none() {
        draft.list_models(ui.ctx());
    }
    draft.receive();

    ui.horizontal(|ui| {
        for (tab, label) in [(Tab::Summary, tl!("Summarize")), (Tab::Ask, tl!("Ask")), (Tab::Translate, tl!("Translate"))] {
            if widgets::mode_tab(ui, label, draft.tab == tab).clicked() && draft.job.is_none() {
                draft.tab = tab;
            }
        }
    });
    // Nor is one task's answer under another's tab, however the tab was changed.
    if draft.about.is_some_and(|(_, _, tab)| tab != draft.tab) {
        draft.forget();
    }
    ui.separator();

    let chosen = match &draft.models {
        None => {
            ui.spinner();
            None
        }
        Some(Err(error)) => {
            ui.colored_label(ui.visuals().error_fg_color, explain(error));
            if ui.button(tl!("Try again")).clicked() {
                draft.list_models(ui.ctx());
            }
            None
        }
        Some(Ok(models)) if models.is_empty() => {
            ui.label(tl!("Ollama has no local model. Install one, for example: ollama pull llama3.1"));
            if ui.button(tl!("Try again")).clicked() {
                draft.list_models(ui.ctx());
            }
            None
        }
        Some(Ok(models)) => {
            let chosen = draft
                .model
                .as_ref()
                .filter(|name| models.iter().any(|m| &m.name == *name))
                .cloned()
                .or_else(|| default_for(draft.tab, models).map(|m| m.name.clone()));
            ui.horizontal(|ui| {
                ui.label(tl!("Model"));
                egui::ComboBox::from_id_salt("assistant-model").width(240.0).selected_text(chosen.clone().unwrap_or_default()).show_ui(ui, |ui| {
                    for m in models {
                        if ui.selectable_label(chosen.as_ref() == Some(&m.name), &m.name).clicked() {
                            draft.model = Some(m.name.clone());
                        }
                    }
                });
            });
            chosen
        }
    };

    let mut submitted = false;
    match draft.tab {
        Tab::Summary => {}
        Tab::Ask => {
            let field = ui.add(egui::TextEdit::singleline(&mut draft.question).desired_width(f32::INFINITY).hint_text(tl!("Your question")));
            submitted = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        }
        Tab::Translate => {
            ui.horizontal(|ui| {
                ui.label(tl!("Into"));
                widgets::radio_value(ui, &mut draft.to_english, false, tl!("Spanish"));
                widgets::radio_value(ui, &mut draft.to_english, true, tl!("English"));
            });
            ui.horizontal(|ui| {
                widgets::radio_value(ui, &mut draft.whole_document, false, tl!("Current page"));
                widgets::radio_value(ui, &mut draft.whole_document, true, tl!("All pages"));
            });
        }
    }

    ui.add_space(6.0);
    let mut start = false;
    ui.horizontal(|ui| {
        if draft.job.is_some() {
            if ui.button(tl!("Stop")).clicked() {
                draft.cancel();
            }
            ui.spinner();
            let text = match draft.progress {
                Progress::Reading(i, n) => crate::i18n::fmt(tl!("Reading page {i} of {n}…"), &[("i", &i.to_string()), ("n", &n.to_string())]),
                Progress::Thinking(i, n) if n > 1 => {
                    crate::i18n::fmt(tl!("Working on part {i} of {n}…"), &[("i", &i.to_string()), ("n", &n.to_string())])
                }
                _ => tl!("The model is thinking… the first answer takes longer.").into(),
            };
            ui.label(text);
        } else {
            let ready = chosen.is_some() && (draft.tab != Tab::Ask || !draft.question.trim().is_empty());
            let label = match draft.tab {
                Tab::Summary => tl!("Summarize document"),
                Tab::Ask => tl!("Send question"),
                Tab::Translate => tl!("Translate text"),
            };
            start = ui.add_enabled(ready, egui::Button::new(label)).clicked() || (submitted && ready);
        }
    });
    if start
        && let Some(model) = chosen
        && let Some(doc) = app.session.get(id)
    {
        let about = (id, generation, draft.tab);
        draft.start(ui.ctx(), doc.export_source(), current, model, about);
    }

    let mut go_to = None;
    if !draft.answer.is_empty() {
        ui.separator();
        // Models mark bold with asterisks; show the words alone.
        let shown = draft.answer.replace("**", "");
        egui::ScrollArea::vertical().max_height(320.0).stick_to_bottom(draft.job.is_some()).show(ui, |ui| {
            ui.add(egui::Label::new(&shown).wrap().selectable(true));
        });
    }
    match &draft.finished {
        Some(Err(error)) => {
            ui.colored_label(ui.visuals().error_fg_color, explain(error));
        }
        Some(Ok(outcome)) => {
            if let Some(only) = &outcome.only_pages {
                let list = only.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
                ui.label(crate::i18n::fmt(tl!("The document is long: only pages {pages} were consulted."), &[("pages", &list)]));
            }
            let cited = if draft.tab == Tab::Translate { Vec::new() } else { pdfnova_ai::cited_pages(&outcome.answer, pages) };
            if !cited.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(tl!("Go to page:"));
                    for page in cited {
                        if ui.button(page.to_string()).clicked() {
                            go_to = Some(page);
                        }
                    }
                });
            }
        }
        None => {}
    }

    ui.add_space(8.0);
    let mut close = false;
    ui.horizontal(|ui| {
        if !draft.answer.is_empty() && ui.button(tl!("Copy answer")).clicked() {
            ui.ctx().copy_text(draft.answer.replace("**", ""));
        }
        close = ui.button(tl!("Close")).clicked();
    });
    if let Some(page) = go_to
        && let Some(v) = app.views.get_mut(view)
    {
        v.go_to_page(page.saturating_sub(1));
        close = true;
    }
    close
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Dialog;
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn translation_prefers_the_careful_model() {
        let models: Vec<Model> = ["llama3.1:latest", "qwen3-vl:8b"].iter().map(|n| Model { name: (*n).into(), vision: false }).collect();
        assert_eq!(default_for(Tab::Summary, &models).map(|m| m.name.as_str()), Some("llama3.1:latest"));
        assert_eq!(default_for(Tab::Translate, &models).map(|m| m.name.as_str()), Some("qwen3-vl:8b"));
        assert!(default_for(Tab::Translate, &[]).is_none());
    }

    #[test]
    fn a_cited_page_can_be_opened_and_another_task_starts_clean() {
        let bytes = pdfnova_engine::Session::new().create_from_text("Contract", "Uno\u{c}Plazo: un año").unwrap();
        let mut h = Harness::builder().with_size(egui::vec2(1200.0, 900.0)).build_eframe(|_| {
            let mut app = PdfNovaApp::new();
            app.set_option("language", "en").unwrap();
            app.open_bytes("contract.pdf", None, bytes.as_ref().clone()).unwrap();
            app.assistant.ollama = Ollama::on_port(1);
            app.run_command("ai.ask");
            app
        });
        h.run_steps(2);
        let answered = |app: &mut PdfNovaApp| {
            let (_, id) = app.active_ids().unwrap();
            let generation = app.session.get(id).unwrap().edit_generation();
            let answer = "One year (page 2).".to_string();
            app.assistant.about = Some((id, generation, Tab::Ask));
            app.assistant.answer = answer.clone();
            app.assistant.finished = Some(Ok(Outcome { answer, only_pages: None }));
        };
        answered(h.state_mut());
        h.run_steps(2);
        h.get_by_role_and_label(egui::accesskit::Role::Button, "2").click();
        h.run_steps(3);
        assert!(h.state().dialog.is_none());
        let (view, _) = h.state().active_ids().unwrap();
        assert_eq!(h.state().views[view].current, 1);
        h.state_mut().run_command("ai.translate");
        h.run_steps(2);
        assert!(h.state().assistant.answer.is_empty() && h.state().assistant.finished.is_none());
    }

    #[test]
    fn the_assistant_opens_on_its_tab_and_says_when_ollama_is_not_running() {
        let bytes = pdfnova_engine::Session::new().create_from_text("Contract", "Plazo: un año").unwrap();
        let mut h = Harness::builder().with_size(egui::vec2(1200.0, 900.0)).build_eframe(|_| {
            let mut app = PdfNovaApp::new();
            app.set_option("language", "en").unwrap();
            app.open_bytes("contract.pdf", None, bytes.as_ref().clone()).unwrap();
            // Nothing listens there, so the test never depends on an installed Ollama.
            app.assistant.ollama = Ollama::on_port(1);
            app.run_command("ai.ask");
            app
        });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while h.state().assistant.models.is_none() {
            assert!(std::time::Instant::now() < deadline, "listing the models timed out");
            h.run_steps(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        h.run_steps(2);
        assert_eq!(h.state().dialog, Some(Dialog::Assistant));
        assert_eq!(h.state().assistant.tab, Tab::Ask);
        assert_eq!(h.state().assistant.models, Some(Err(TaskError::NotRunning)));
        h.get_by_label("Try again");
        h.get_by_label("Close").click();
        h.run_steps(2);
        assert!(h.state().dialog.is_none());
    }
}
