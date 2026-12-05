//! The offer to recover unsaved work an earlier run left in the autosave folder.

use crate::SoundApp;
use crate::theme::{Tokens, bold};
use egui::{Align2, vec2};

/// Offer the newest leftover autosave, one at a time.
pub fn show(app: &mut SoundApp, ctx: &egui::Context) {
    let Some(left) = app.leftovers.first().cloned() else { return };
    let mut open = true;
    let mut recover = None;
    egui::Window::new(egui::RichText::new(crate::i18n::tr("Recover Unsaved Work")).font(bold(13.0)))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, -80.0))
        .show(ctx, |ui| {
            let age = left.saved.elapsed().map_or_else(|_| crate::i18n::tr("recently").into(), |d| ago(d.as_secs()));
            let what = if left.recording { crate::i18n::tr("unsaved changes and an unfinished recording") } else { crate::i18n::tr("unsaved changes") };
            ui.label(crate::i18n::trf("“{}” has {} from an earlier run, autosaved {}.", &[&left.name, &what, &age]));
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::tr("Discard")).clicked() {
                    recover = Some(false);
                }
                let recover_button = egui::Button::new(egui::RichText::new(crate::i18n::tr("Recover")).strong()).fill(Tokens::current().accent);
                if ui.add_enabled(!app.engine.transport.recording, recover_button).on_disabled_hover_text(crate::i18n::tr("Stop recording first")).clicked() {
                    recover = Some(true);
                }
            });
        });
    if !open || recover.is_some() {
        app.leftovers.retain(|l| *l != left);
    }
    match recover {
        Some(true) => app.recover(&left),
        Some(false) => soundnova_engine::autosave::discard(&left),
        None => {}
    }
}

fn ago(secs: u64) -> String {
    let (n, template) = match secs {
        0..60 => return crate::i18n::tr("less than a minute ago").into(),
        60..3_600 => (secs / 60, if secs / 60 == 1 { "{} minute ago" } else { "{} minutes ago" }),
        3_600..86_400 => (secs / 3_600, if secs / 3_600 == 1 { "{} hour ago" } else { "{} hours ago" }),
        _ => (secs / 86_400, if secs / 86_400 == 1 { "{} day ago" } else { "{} days ago" }),
    };
    crate::i18n::trf(template, &[&n])
}
