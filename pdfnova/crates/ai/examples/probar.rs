//! Try a model on a text file (pages separated by form feeds):
//! `cargo run -p pdfnova-ai --example probar -- MODEL FILE summary|translate|ask [QUESTION]`

use pdfnova_ai::{Language, Ollama, Task, run};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(model), Some(file), Some(kind)) = (args.first(), args.get(1), args.get(2)) else {
        eprintln!("MODEL FILE summary|translate|ask [QUESTION]");
        return;
    };
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => return eprintln!("{e}"),
    };
    let pages: Vec<(usize, String)> = text.split('\u{c}').enumerate().map(|(i, t)| (i + 1, t.to_string())).collect();
    let (task, language) = match kind.as_str() {
        "summary" => (Task::Summarize, Language::Spanish),
        "translate" => (Task::Translate, Language::English),
        _ => (Task::Ask(args.get(3).cloned().unwrap_or_default()), Language::Spanish),
    };
    let start = std::time::Instant::now();
    match run(&Ollama::default(), model, &task, &pages, language, &mut |_, _| true, &mut |_| true) {
        Ok(outcome) => println!("{}\n[páginas consultadas: {:?}]", outcome.answer, outcome.only_pages),
        Err(e) => println!("error: {e}"),
    }
    println!("[{:.1} s]", start.elapsed().as_secs_f32());
}
