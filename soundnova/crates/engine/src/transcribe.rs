//! Speech to text: the audio of one track becomes timed lines on the session timeline.
//!
//! Recognition is `filmnova-speech` (Whisper in pure Rust, feature `whisper`), shared with
//! FilmNova together with the folder its models are downloaded into. Nothing here uses the
//! network. A [`Job`] owns a snapshot of the session, so the UI can run it on a worker thread.

use crate::Engine;
use filmnova_speech::{Options, ProgressFn, SAMPLE_RATE, SpeechError, TICKS_PER_SAMPLE, Transcriber, models};
use soundnova_model::{Session, TrackId, TrackKind};
use soundnova_time::{Range, Samples};
use std::path::PathBuf;
use std::sync::Arc;

/// The longest stretch transcribed in one go.
pub const MAX_SECONDS: f64 = 2.0 * 3600.0;

/// The spoken language used when none is chosen.
pub const DEFAULT_LANGUAGE: &str = "es";

/// A line ends at a pause longer than this (seconds)…
const PAUSE_SECONDS: f64 = 0.8;
/// …or once it holds this many words.
const MAX_WORDS: usize = 14;

/// One line of speech, in session samples.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub start: Samples,
    pub end: Samples,
    pub text: String,
}

/// What one track says.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineTranscript {
    pub track: TrackId,
    pub track_name: String,
    /// ISO 639-1 code of the speech.
    pub language: String,
    /// The model that wrote it.
    pub model: String,
    /// Session samples per second, for turning positions into times.
    pub rate: f64,
    pub lines: Vec<Line>,
}

impl TimelineTranscript {
    pub fn text(&self) -> String {
        self.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n")
    }

    /// SubRip subtitles, timed from the start of the session.
    pub fn srt(&self) -> String {
        let mut out = String::new();
        for (i, l) in self.lines.iter().enumerate() {
            let n = i.saturating_add(1);
            out.push_str(&format!("{n}\n{} --> {}\n{}\n\n", srt_time(self.seconds(l.start)), srt_time(self.seconds(l.end)), l.text));
        }
        out
    }

    pub fn seconds(&self, at: Samples) -> f64 {
        if self.rate > 0.0 { at as f64 / self.rate } else { 0.0 }
    }
}

/// The file a session's transcript is kept in: `Song.snova` has `Song.transcript.json` beside it.
/// The transcript stays out of the session file (it describes the audio as it was heard), so it
/// travels in a file of its own.
pub fn sidecar_path(session_path: &str) -> std::path::PathBuf {
    crate::io::session_file(session_path).with_extension("transcript.json")
}

impl TimelineTranscript {
    pub fn to_json(&self) -> serde_json::Value {
        let lines: Vec<_> = self.lines.iter().map(|l| serde_json::json!({"start": l.start, "end": l.end, "text": l.text})).collect();
        serde_json::json!({
            "version": 1, "track": self.track.0, "track_name": self.track_name, "language": self.language,
            "model": self.model, "rate": self.rate, "lines": lines,
        })
    }

    /// The transcript [`to_json`](Self::to_json) wrote; `None` for anything else.
    pub fn from_json(v: &serde_json::Value) -> Option<TimelineTranscript> {
        let text = |k: &str| v.get(k).and_then(serde_json::Value::as_str).map(str::to_string);
        let lines = v
            .get("lines")?
            .as_array()?
            .iter()
            .map(|l| {
                Some(Line {
                    start: l.get("start")?.as_i64()?,
                    end: l.get("end")?.as_i64()?,
                    text: l.get("text")?.as_str()?.to_string(),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let rate = v.get("rate")?.as_f64().filter(|r| r.is_finite() && *r > 0.0)?;
        Some(TimelineTranscript {
            track: TrackId(v.get("track")?.as_u64()?),
            track_name: text("track_name")?,
            language: text("language")?,
            model: text("model")?,
            rate,
            lines,
        })
    }
}

impl Engine {
    /// Keep the transcript beside the saved session (nothing when there is none or the session
    /// has no file yet: saving writes it then). Failing to write it never fails the caller.
    pub fn save_transcript(&mut self) {
        let (Some(t), Some(path)) = (&self.transcript, &self.path) else { return };
        let body = serde_json::to_vec_pretty(&t.to_json()).unwrap_or_default();
        if let Err(e) = crate::io::write_file(&sidecar_path(path).to_string_lossy(), &body) {
            self.message(format!("the transcript was not saved: {e}"));
        }
    }

    /// Bring back the transcript saved beside the open session, if it still fits (its track exists).
    pub fn load_transcript(&mut self) {
        let Some(path) = &self.path else { return };
        if cfg!(target_arch = "wasm32") {
            return;
        }
        let Ok(bytes) = crate::io::read_file(sidecar_path(path)) else { return };
        let t = serde_json::from_slice(&bytes).ok().and_then(|v| TimelineTranscript::from_json(&v));
        self.transcript = t.filter(|t| self.session().track(t.track).is_some());
    }
}

fn srt_time(seconds: f64) -> String {
    let ms = if seconds.is_finite() { (seconds.max(0.0) * 1000.0).round() as u64 } else { 0 };
    format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// Where speech models are: `SOUNDNOVA_MODELS_DIR`, or the folder FilmNova downloads them into,
/// so one download serves both apps.
pub fn models_dir() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(d) = env("SOUNDNOVA_MODELS_DIR") {
        return Some(d);
    }
    let data = env("FILMNOVA_DATA_DIR").or_else(|| {
        if cfg!(target_os = "macos") {
            env("HOME").map(|h| h.join("Library/Application Support/FilmNova"))
        } else if cfg!(windows) {
            env("APPDATA").map(|h| h.join("FilmNova"))
        } else {
            env("XDG_DATA_HOME").map(|d| d.join("filmnova")).or_else(|| env("HOME").map(|h| h.join(".local/share/filmnova")))
        }
    });
    data.map(|d| d.join("models"))
}

/// The downloaded model to use when none is chosen: the most accurate one.
pub fn default_model() -> Option<&'static str> {
    let dir = models_dir()?;
    models::catalogue().iter().rev().find(|m| models::installed(&dir, m)).map(|m| m.id)
}

/// A transcription ready to run: what to read from a snapshot of the session.
#[derive(Clone, Debug)]
pub struct Job {
    session: Arc<Session>,
    pub track: TrackId,
    pub range: Range,
    /// `None` = detect it from the audio.
    pub language: Option<String>,
}

/// Plan the transcription of `track` (else the first selected audio track, else the only audio
/// track with clips) over `range` (else the edit selection, else everything on the track).
pub fn prepare(e: &Engine, track: Option<TrackId>, range: Option<Range>, language: Option<String>) -> Result<Job, String> {
    let session = e.session_arc();
    let audio = |id: &TrackId| session.track(*id).is_some_and(|t| t.kind == TrackKind::Audio);
    let track = match track {
        Some(id) if audio(&id) => id,
        Some(_) => return Err("only audio tracks can be transcribed".into()),
        None => match session.edit.selected_tracks.iter().find(|id| audio(id)) {
            Some(id) => *id,
            None => {
                let mut with_clips = session.tracks.iter().filter(|t| t.kind == TrackKind::Audio && !t.clips().is_empty());
                match (with_clips.next(), with_clips.next()) {
                    (Some(only), None) => only.id,
                    _ => return Err("select the audio track to transcribe".into()),
                }
            }
        },
    };
    let chosen = range.unwrap_or(session.edit.selection);
    let range = if chosen.is_empty() {
        let clips = session.track(track).map(|t| t.clips()).unwrap_or_default();
        let start = clips.iter().map(|c| c.range().start).min().unwrap_or(0);
        let end = clips.iter().map(|c| c.range().end).max().unwrap_or(0);
        Range::new(start, end)
    } else {
        chosen
    };
    if range.is_empty() {
        return Err("there is no audio to transcribe".into());
    }
    let rate = session.sample_rate.as_f64();
    if rate <= 0.0 || range.len() as f64 / rate > MAX_SECONDS {
        return Err("transcribe at most two hours at a time: select a shorter range".into());
    }
    Ok(Job { session, track, range, language })
}

impl Job {
    /// The range as mono 16 kHz: the track's clips with their gain and fades, before the mixer.
    pub fn audio(&self) -> Vec<f32> {
        let channels = soundnova_mix::render_clips(&self.session, self.track, self.range);
        let len = channels.iter().map(Vec::len).max().unwrap_or(0);
        let mut mono = vec![0.0f32; len];
        for ch in &channels {
            for (m, x) in mono.iter_mut().zip(ch) {
                *m += *x / channels.len() as f32;
            }
        }
        let from = self.session.sample_rate.as_f64().round() as u32;
        if from == SAMPLE_RATE {
            return mono;
        }
        soundnova_dsp::offline::resample(&[mono], from, SAMPLE_RATE).into_iter().next().unwrap_or_default()
    }

    pub fn run(&self, transcriber: &dyn Transcriber, progress: ProgressFn) -> Result<TimelineTranscript, SpeechError> {
        let audio = self.audio();
        if audio.iter().all(|x| x.abs() < 1e-4) {
            return Err(SpeechError::Model("the selected audio is silent".into()));
        }
        let opts = Options { language: self.language.clone(), diarize: false, ..Options::default() };
        let heard = transcriber.transcribe(&audio, &opts, progress)?;
        let rate = self.session.sample_rate.as_f64();
        let position = |tick: i64| {
            let seconds = tick as f64 / (TICKS_PER_SAMPLE as f64 * f64::from(SAMPLE_RATE));
            self.range.start.saturating_add((seconds * rate).round() as Samples).min(self.range.end)
        };
        let pause = (PAUSE_SECONDS * rate) as Samples;
        let mut lines: Vec<Line> = Vec::new();
        let mut words = 0usize;
        let mut ended = true;
        for w in &heard.words {
            let text = w.text.trim();
            if text.is_empty() {
                continue;
            }
            let (start, end) = (position(w.start.0), position(w.end.0));
            match lines.last_mut() {
                Some(l) if !ended && words < MAX_WORDS && start.saturating_sub(l.end) <= pause => {
                    l.text.push(' ');
                    l.text.push_str(text);
                    l.end = end.max(l.end);
                    words += 1;
                }
                _ => {
                    lines.push(Line { start, end: end.max(start), text: text.to_string() });
                    words = 1;
                }
            }
            ended = text.ends_with(['.', '?', '!', '…']);
        }
        Ok(TimelineTranscript {
            track: self.track,
            track_name: self.session.track(self.track).map(|t| t.name.clone()).unwrap_or_default(),
            language: heard.language,
            model: heard.source,
            rate,
            lines,
        })
    }
}

/// Load downloaded model `id` (slow: reads all its weights).
pub fn load(id: &str) -> Result<Arc<dyn Transcriber>, SpeechError> {
    let dir = models_dir().ok_or_else(|| SpeechError::Model("there is no folder for speech models".into()))?;
    filmnova_speech::load(&dir, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use filmnova_project::{Transcript, Word};
    use filmnova_speech::{FixedTranscriber, seconds_tick};

    fn heard(words: &[(&str, f64, f64)]) -> FixedTranscriber {
        let words = words.iter().map(|(t, a, b)| Word::new(*t, seconds_tick(*a), seconds_tick(*b))).collect();
        FixedTranscriber { transcript: Transcript { language: "es".into(), words, ..Transcript::default() }, id: "fixed".into() }
    }

    #[test]
    fn words_become_lines_on_the_timeline() {
        let e = crate::demo::demo_engine();
        let track = e.session().tracks.iter().find(|t| t.kind == TrackKind::Audio && !t.clips().is_empty()).map(|t| t.id).unwrap();
        let rate = e.session().sample_rate.as_f64();
        let clips = e.session().track(track).unwrap().clips().to_vec();
        let first = clips.iter().map(|c| c.range().start).min().unwrap();
        let range = Range::new(first, first + (6.0 * rate) as Samples);
        let job = prepare(&e, Some(track), Some(range), Some("es".into())).unwrap();
        let audio = job.audio();
        assert!((audio.len() as f64 - 6.0 * f64::from(SAMPLE_RATE)).abs() < 4.0, "{}", audio.len());

        let t = job.run(&heard(&[("Buenos", 0.5, 0.9), ("días.", 1.0, 1.4), ("Empezamos", 1.5, 2.0), ("ya", 4.0, 4.5)]), &mut |_, _| true).unwrap();
        // A full stop ends the first line, a long pause the second.
        assert_eq!(t.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["Buenos días.", "Empezamos", "ya"]);
        assert_eq!(t.lines[0].start, first + (0.5 * rate) as Samples);
        assert_eq!(t.text(), "Buenos días.\nEmpezamos\nya");
        let at = |s: f64| srt_time(t.seconds(first) + s);
        assert!(t.srt().starts_with(&format!("1\n{} --> {}\nBuenos días.\n\n2\n", at(0.5), at(1.4))), "{}", t.srt());
    }

    #[test]
    fn what_cannot_be_transcribed_is_refused() {
        let e = Engine::default();
        assert!(prepare(&e, None, None, None).is_err());
        let e = crate::demo::demo_engine();
        assert!(prepare(&e, Some(TrackId(u64::MAX)), None, None).is_err());
        let track = e.session().tracks.iter().find(|t| t.kind == TrackKind::Audio).map(|t| t.id).unwrap();
        let long = Range::new(0, (3.0 * 3600.0 * e.session().sample_rate.as_f64()) as Samples);
        assert!(prepare(&e, Some(track), Some(long), None).unwrap_err().contains("two hours"));
        // Silence is reported, not transcribed into invented words.
        let far = Range::new(1 << 31, (1 << 31) + 48_000);
        let job = prepare(&e, Some(track), Some(far), None).unwrap();
        assert!(job.run(&heard(&[("fantasma", 0.0, 0.5)]), &mut |_, _| true).is_err());
    }

    #[test]
    fn srt_times_are_clock_times() {
        assert_eq!(srt_time(3723.0045), "01:02:03,005");
        assert_eq!(srt_time(-1.0), "00:00:00,000");
        assert_eq!(srt_time(f64::NAN), "00:00:00,000");
    }

    #[test]
    fn a_transcript_is_kept_beside_the_session_and_comes_back_with_it() {
        let dir = std::env::temp_dir().join(format!("soundnova-transcript-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Canción.snova").to_string_lossy().into_owned();
        let mut e = crate::demo::demo_engine();
        let track = e.session().tracks.iter().find(|t| t.kind == TrackKind::Audio).map(|t| t.id).unwrap();
        let t = TimelineTranscript {
            track,
            track_name: "Voz".into(),
            language: "es".into(),
            model: "whisper-base".into(),
            rate: 48_000.0,
            lines: vec![Line { start: 48_000, end: 96_000, text: "Buenos días, ñandú.".into() }],
        };
        assert_eq!(TimelineTranscript::from_json(&t.to_json()).as_ref(), Some(&t));
        assert!(TimelineTranscript::from_json(&serde_json::json!({"lines": 3})).is_none());
        e.transcript = Some(t.clone());
        crate::io::save_session(&mut e, &path).unwrap();
        assert!(sidecar_path(&path).is_file(), "{:?}", sidecar_path(&path));
        let mut other = Engine::default();
        crate::io::open_session(&mut other, &path).unwrap();
        // The demo's tracks keep their ids through a save, so the transcript still fits.
        assert_eq!(other.transcript.as_ref(), Some(&t));
        // A transcript of a track that is gone is not brought back.
        let mut gone = t.clone();
        gone.track = TrackId(u64::MAX);
        std::fs::write(sidecar_path(&path), serde_json::to_vec(&gone.to_json()).unwrap()).unwrap();
        crate::io::open_session(&mut other, &path).unwrap();
        assert!(other.transcript.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
