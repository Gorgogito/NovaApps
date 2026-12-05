//! Recognition with Tesseract (Apache-2.0), run as a separate program: it reads Spanish with its
//! accents and `ñ`, which the built-in ocrs models cannot. The release packages put it in
//! `tesseract\` beside the executable; `PDFNOVA_TESSERACT` names another such folder.
//!
//! The page image goes to its standard input and the words come back as TSV on its standard
//! output, so no copy of the document is written to disk.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::{Line, OcrError, Word};

/// The longest one page may take.
const PAGE_TIMEOUT: Duration = Duration::from_secs(180);
const EXE: &str = if cfg!(windows) { "tesseract.exe" } else { "tesseract" };

/// An installed Tesseract: its program and its language data.
#[derive(Clone, Debug, PartialEq)]
pub struct Tesseract {
    pub exe: PathBuf,
    pub tessdata: PathBuf,
}

impl Tesseract {
    /// The Tesseract in `dir`, if it has the program and at least one of the offered languages.
    pub fn in_dir(dir: &Path) -> Option<Tesseract> {
        let t = Tesseract { exe: dir.join(EXE), tessdata: dir.join("tessdata") };
        (t.exe.is_file() && crate::LANGUAGES.iter().any(|(code, _)| t.has_language(code))).then_some(t)
    }

    /// `$PDFNOVA_TESSERACT`, then `tesseract/` beside the executable. The system's `PATH` is not
    /// searched: only a copy the user or the installer put there is ever run.
    pub fn find() -> Option<Tesseract> {
        if let Some(dir) = std::env::var_os("PDFNOVA_TESSERACT") {
            return Self::in_dir(Path::new(&dir));
        }
        let exe = std::env::current_exe().ok()?;
        Self::in_dir(&exe.parent()?.join("tesseract"))
    }

    fn has_language(&self, code: &str) -> bool {
        data_name(code).is_some_and(|n| self.tessdata.join(format!("{n}.traineddata")).is_file())
    }

    /// Read a greyscale image of `width` × `height` pixels, one byte each.
    pub(crate) fn recognize(&self, grey: &[u8], width: u32, height: u32, language: &str) -> Result<Vec<Line>, OcrError> {
        let data =
            data_name(language).filter(|_| self.has_language(language)).ok_or_else(|| OcrError::Recognize(format!("no data for language {language:?}")))?;
        let mut image = format!("P5\n{width} {height}\n255\n").into_bytes();
        image.extend_from_slice(grey);

        let mut command = Command::new(&self.exe);
        command
            .args(["stdin", "stdout", "-l", data, "-c", "tessedit_create_tsv=1", "--tessdata-dir"])
            .arg(&self.tessdata)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: no console flashes up for each page.
            command.creation_flags(0x0800_0000);
        }
        let child = command.spawn().map_err(|e| OcrError::Load(self.exe.display().to_string(), e.to_string()))?;
        Ok(parse_tsv(&run(child, image)?))
    }
}

/// Tesseract's name for an interface language code.
fn data_name(code: &str) -> Option<&'static str> {
    match code {
        "es" => Some("spa"),
        "en" => Some("eng"),
        _ => None,
    }
}

/// Feed `input` to `child` and collect its standard output, giving up after [`PAGE_TIMEOUT`].
fn run(mut child: Child, input: Vec<u8>) -> Result<String, OcrError> {
    let failed = |why: String| OcrError::Recognize(why);
    // The three pipes are served by their own threads, so none can fill up and stall the others.
    let stdin = child.stdin.take();
    let writer = std::thread::spawn(move || stdin.map(|mut s| s.write_all(&input)));
    let drain = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut out = Vec::new();
            if let Some(mut p) = pipe {
                // A read error leaves what arrived; the exit status says whether to use it.
                let _ = p.read_to_end(&mut out);
            }
            out
        })
    };
    let stdout = drain(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let stderr = drain(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < PAGE_TIMEOUT => std::thread::sleep(Duration::from_millis(15)),
            Ok(None) => {
                // Already gone is fine.
                let _ = child.kill();
                let _ = child.wait();
                return Err(failed("Tesseract took too long".into()));
            }
            Err(e) => return Err(failed(e.to_string())),
        }
    };
    // A write that failed shows up as Tesseract's own error.
    let _ = writer.join();
    let out = stdout.join().unwrap_or_default();
    let errors = stderr.join().unwrap_or_default();
    if !status.success() {
        let text = String::from_utf8_lossy(&errors);
        return Err(failed(text.lines().last().unwrap_or("Tesseract failed").chars().take(200).collect()));
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// Tesseract's TSV (`level page block par line word left top width height conf text`) as lines
/// of words. Only word rows (level 5) with text and a box count.
fn parse_tsv(tsv: &str) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut last: Option<[&str; 3]> = None;
    for row in tsv.lines() {
        let f: Vec<&str> = row.splitn(12, '\t').collect();
        let [level, _page, block, par, line, _word, left, top, width, height, confidence, text] = f[..] else { continue };
        let number = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite());
        let (Some(l), Some(t), Some(w), Some(h), Some(c)) = (number(left), number(top), number(width), number(height), number(confidence))
        else {
            continue;
        };
        let text = text.trim();
        if level != "5" || c < 0.0 || text.is_empty() || w <= 0.0 || h <= 0.0 {
            continue;
        }
        let key = [block, par, line];
        if last != Some(key) {
            lines.push(Line::default());
            last = Some(key);
        }
        if let Some(current) = lines.last_mut() {
            current.words.push(Word { text: text.to_string(), rect: [l, t, l + w, t + h] });
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tsv_words_are_grouped_into_lines() {
        let tsv = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
                   4\t1\t1\t1\t1\t0\t10\t10\t200\t30\t-1\t\n\
                   5\t1\t1\t1\t1\t1\t10\t10\t90\t30\t96.1\tSeñor\n\
                   5\t1\t1\t1\t1\t2\t110\t10\t100\t30\t95\tNúñez\n\
                   5\t1\t1\t1\t2\t1\t10\t50\t80\t30\t90\tLima\n\
                   5\t1\t1\t1\t2\t2\t100\t50\t0\t30\t90\tvacía\n\
                   5\t1\t1\t1\t2\t3\t100\t50\t20\t30\t90\t   \n\
                   broken row\n";
        let lines = parse_tsv(tsv);
        assert_eq!(lines.iter().map(Line::text).collect::<Vec<_>>(), ["Señor Núñez", "Lima"]);
        assert_eq!(lines.first().and_then(|l| l.words.get(1)).map(|w| w.rect), Some([110.0, 10.0, 210.0, 40.0]));
    }

    #[test]
    fn a_folder_without_the_program_is_not_tesseract() {
        assert_eq!(Tesseract::in_dir(Path::new("no-such-folder")), None);
        assert_eq!(data_name("es"), Some("spa"));
        assert_eq!(data_name("../etc"), None);
    }
}
