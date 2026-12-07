//! Speech to text commands (see [`crate::transcribe`]).

use super::{CommandSpec, always, bad, range_param, str_param, track_param};
use crate::cmd;
use crate::transcribe::{self, TimelineTranscript};
use crate::{Engine, EngineError, Result};
use filmnova_speech::models;
use serde_json::{Value, json};

const RUN: &str = "transcript.run";
const EXPORT: &str = "transcript.export";

fn report(t: &TimelineTranscript) -> Value {
    let lines: Vec<Value> =
        t.lines.iter().map(|l| json!({"start": l.start, "end": l.end, "start_seconds": t.seconds(l.start), "text": l.text})).collect();
    json!({"track": t.track_name, "language": t.language, "model": t.model, "lines": lines, "text": t.text()})
}

fn run(e: &mut Engine, p: &Value) -> Result<Value> {
    let track = track_param(e, RUN, p, "track")?;
    let range = Some(range_param(e, RUN, p)?);
    let language = str_param(p, "language")
        .map(str::to_string)
        .or_else(|| e.transcription_language())
        .or_else(|| Some(transcribe::DEFAULT_LANGUAGE.into()))
        .filter(|l| l != "auto");
    let job = transcribe::prepare(e, track, range, language).map_err(|m| bad(RUN, m))?;
    let model = str_param(p, "model")
        .map(str::to_string)
        .or_else(|| transcribe::default_model().map(str::to_string))
        .ok_or_else(|| EngineError::NotFound("no speech model is downloaded".into()))?;
    let transcriber = transcribe::load(&model).map_err(|m| EngineError::Unsupported(m.to_string()))?;
    let done = job.run(transcriber.as_ref(), &mut |_, _| true).map_err(|m| EngineError::Io(m.to_string()))?;
    let value = report(&done);
    e.transcript = Some(done);
    e.save_transcript();
    Ok(value)
}

fn current<'a>(e: &'a Engine, cmd: &str) -> Result<&'a TimelineTranscript> {
    e.transcript.as_ref().ok_or_else(|| bad(cmd, "nothing has been transcribed yet"))
}

fn export(e: &mut Engine, p: &Value) -> Result<Value> {
    let path = str_param(p, "path").ok_or_else(|| bad(EXPORT, "`path` required"))?;
    let srt = match str_param(p, "format") {
        Some("srt") => true,
        Some("txt") => false,
        Some(other) => return Err(bad(EXPORT, format!("unknown format `{other}` (txt or srt)"))),
        None => std::path::Path::new(path).extension().is_some_and(|x| x.eq_ignore_ascii_case("srt")),
    };
    let t = current(e, EXPORT)?;
    let body = if srt { t.srt() } else { t.text() };
    crate::io::write_file(path, body.as_bytes())?;
    Ok(json!({"path": path, "lines": t.lines.len()}))
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "transcript.run",
            "Transcribe Audio",
            [],
            None,
            "{track?, start?, end?, language?: 'es'|'en'|…|'auto', model?: 'whisper-tiny'|'whisper-base'|'whisper-small'}",
            always,
            run
        ),
        cmd!(query "transcript.get", "Transcript Lines", [], None, "{}", always, |e, _| Ok(report(current(e, "transcript.get")?))),
        cmd!(query "transcript.models", "Speech Models", [], None, "{}", always, |_, _| {
            let dir = transcribe::models_dir();
            let list: Vec<Value> = models::catalogue()
                .iter()
                .map(|m| json!({"id": m.id, "bytes": m.size(), "installed": dir.as_ref().is_some_and(|d| models::installed(d, m))}))
                .collect();
            Ok(json!({"available": filmnova_speech::available(), "models": list}))
        }),
        cmd!(noundo "transcript.export", "Export Transcript", [], None, "{path, format?: 'txt'|'srt'}", always, export),
    ]
}
