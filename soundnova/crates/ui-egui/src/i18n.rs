//! Interface text in Spanish (Peru). English is the source language and the default, so tests and
//! automation read English; the desktop app turns Spanish on at start-up.

use std::{
    collections::HashMap,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

mod es;

static SPANISH: AtomicBool = AtomicBool::new(false);

/// Show the interface in Spanish (`true`) or English.
pub fn set_spanish(on: bool) {
    SPANISH.store(on, Ordering::Relaxed);
}

/// `s` in the interface language; `s` itself when there is no translation.
pub fn tr(s: &str) -> &str {
    if SPANISH.load(Ordering::Relaxed) { spanish(s) } else { s }
}

/// A message that carries values: each `{}` of the (translated) template takes the next argument.
/// A missing argument leaves its place empty and extra ones are ignored, so this cannot panic.
pub fn trf(template: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut parts = tr(template).split("{}");
    let mut out = parts.next().unwrap_or_default().to_string();
    for (i, part) in parts.enumerate() {
        if let Some(arg) = args.get(i) {
            out.push_str(&arg.to_string());
        }
        out.push_str(part);
    }
    out
}

fn spanish(s: &str) -> &str {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| es::TABLE.iter().copied().collect()).get(s).copied().unwrap_or(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spanish_table_has_no_duplicates_and_keeps_unknown_text() {
        let unique: std::collections::HashSet<_> = es::TABLE.iter().map(|(en, _)| en).collect();
        assert_eq!(unique.len(), es::TABLE.len(), "duplicate keys");
        assert!(es::TABLE.iter().all(|(_, es)| !es.trim().is_empty()));
        assert_eq!(spanish("Save"), "Guardar");
        assert_eq!(spanish("My own track name"), "My own track name");
        // English until the app asks for Spanish.
        assert_eq!(tr("Save"), "Save");
        assert_eq!(trf("{} of {}", &[&1, &"two"]), "1 of two");
        assert_eq!(trf("{} of {}", &[&1]), "1 of ");
        let holes = |s: &str| s.matches("{}").count();
        assert!(es::TABLE.iter().all(|(en, es)| holes(en) == holes(es)), "placeholders");
    }
}
