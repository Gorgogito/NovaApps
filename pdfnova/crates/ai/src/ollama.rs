//! A small client for the two Ollama calls used: the installed models and a streamed chat.

use std::io::{BufRead, BufReader, Read};
use std::time::Duration;

use serde_json::{Value, json};

use crate::TaskError;

/// Ollama's own address.
const ADDRESS: &str = "http://127.0.0.1:11434";
/// Context window asked for: fits an 8 B model on an 8 GB card. Ollama's default is much smaller
/// and silently drops the start of a long prompt.
pub(crate) const CONTEXT_TOKENS: u32 = 8192;
/// Longest accepted line of a streamed answer, and longest model list.
const MAX_LINE: u64 = 1 << 20;

/// A model installed in Ollama.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    pub name: String,
    /// It can look at pictures.
    pub vision: bool,
}

/// The connection to Ollama.
#[derive(Clone, Debug)]
pub struct Ollama {
    base: String,
}

impl Default for Ollama {
    fn default() -> Self {
        Self { base: ADDRESS.into() }
    }
}

impl Ollama {
    /// A server on another loopback port (tests).
    pub fn on_port(port: u16) -> Self {
        Self { base: format!("http://127.0.0.1:{port}") }
    }

    fn agent() -> ureq::Agent {
        ureq::Agent::config_builder()
            // A proxy from the environment must never see the document.
            .proxy(None)
            .max_redirects(0)
            .timeout_connect(Some(Duration::from_secs(3)))
            // Loading a model and reading a long prompt can take minutes on a CPU.
            .timeout_recv_response(Some(Duration::from_secs(600)))
            .http_status_as_error(false)
            .build()
            .into()
    }

    /// The models that run on this computer, by name.
    pub fn models(&self) -> Result<Vec<Model>, TaskError> {
        let mut response = Self::agent().get(format!("{}/api/tags", self.base)).call().map_err(|_| TaskError::NotRunning)?;
        if !response.status().is_success() {
            return Err(TaskError::Server(format!("HTTP {}", response.status().as_u16())));
        }
        let mut body = String::new();
        response.body_mut().as_reader().take(MAX_LINE).read_to_string(&mut body).map_err(|e| TaskError::Server(e.to_string()))?;
        let value: Value = serde_json::from_str(&body).map_err(|e| TaskError::Server(e.to_string()))?;
        Ok(local_models(&value))
    }

    /// Send one system and one user message; `token` receives the answer as it is written and
    /// returns `false` to stop. Returns the whole answer.
    pub(crate) fn chat(&self, model: &str, system: &str, user: &str, token: &mut dyn FnMut(&str) -> bool) -> Result<String, TaskError> {
        self.send(model, system, json!({"role": "user", "content": user}), token)
    }

    /// [`Ollama::chat`] with a picture (base64 of an image file) beside the user's message.
    pub(crate) fn chat_about_picture(
        &self,
        model: &str,
        system: &str,
        user: &str,
        picture: &str,
        token: &mut dyn FnMut(&str) -> bool,
    ) -> Result<String, TaskError> {
        self.send(model, system, json!({"role": "user", "content": user, "images": [picture]}), token)
    }

    fn send(&self, model: &str, system: &str, message: Value, token: &mut dyn FnMut(&str) -> bool) -> Result<String, TaskError> {
        let request = json!({
            "model": model,
            "messages": [{"role": "system", "content": system}, message],
            "stream": true,
            "options": {"num_ctx": CONTEXT_TOKENS, "temperature": 0.2},
        });
        let mut response = Self::agent()
            .post(format!("{}/api/chat", self.base))
            .header("content-type", "application/json")
            .send(request.to_string())
            .map_err(|e| match e {
                ureq::Error::Timeout(t) => TaskError::Server(t.to_string()),
                _ => TaskError::NotRunning,
            })?;
        let status = response.status();
        let mut reader = BufReader::new(response.body_mut().as_reader());
        let mut answer = String::new();
        let mut line = String::new();
        loop {
            line.clear();
            let read = (&mut reader).take(MAX_LINE).read_line(&mut line).map_err(|e| TaskError::Server(e.to_string()))?;
            if read == 0 {
                return Err(TaskError::Server(if status.is_success() {
                    "the answer was cut off".into()
                } else {
                    format!("HTTP {}", status.as_u16())
                }));
            }
            let value: Value = serde_json::from_str(line.trim()).map_err(|e| TaskError::Server(e.to_string()))?;
            if let Some(error) = value.get("error").and_then(Value::as_str) {
                return Err(TaskError::Server(error.chars().take(300).collect()));
            }
            if let Some(piece) = value.pointer("/message/content").and_then(Value::as_str)
                && !piece.is_empty()
            {
                answer.push_str(piece);
                if !token(piece) {
                    return Err(TaskError::Cancelled);
                }
            }
            if value.get("done").and_then(Value::as_bool) == Some(true) {
                return Ok(answer);
            }
            // A reply without end is a broken server.
            if answer.len() > MAX_LINE as usize {
                return Err(TaskError::Server("the answer is too long".into()));
            }
        }
    }
}

/// The entries of `/api/tags` that run here and can chat.
fn local_models(value: &Value) -> Vec<Model> {
    let mut models: Vec<Model> = value
        .get("models")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|m| {
            let remote = ["remote_host", "remote_model"].iter().any(|k| m.get(k).and_then(Value::as_str).is_some_and(|s| !s.is_empty()));
            // Embedding models can't answer.
            let chats = m.get("capabilities").and_then(Value::as_array).is_none_or(|c| c.iter().any(|v| v == "completion"));
            !remote && chats
        })
        .filter_map(|m| {
            let name = m.get("name").and_then(Value::as_str)?;
            let vision = m.get("capabilities").and_then(Value::as_array).is_some_and(|c| c.iter().any(|v| v == "vision"));
            Some(Model { name: name.to_string(), vision })
        })
        .filter(|m| !m.name.ends_with("-cloud") && !m.name.ends_with(":cloud"))
        .collect();
    models.sort_by(|a, b| a.name.cmp(&b.name));
    models
}

/// The model to describe pictures with: a Qwen vision model if there is one, else any that sees.
pub fn vision_model(models: &[Model]) -> Option<&Model> {
    models.iter().find(|m| m.vision && m.name.starts_with("qwen3")).or_else(|| models.iter().find(|m| m.vision))
}

/// The model to start with: the first family in order of preference that is installed.
pub fn default_model(models: &[Model]) -> Option<&Model> {
    ["llama3.1", "qwen2.5", "qwen3", "llama3", "gemma", "mistral", "phi"]
        .iter()
        .find_map(|family| models.iter().find(|m| m.name.starts_with(family)))
        .or_else(|| models.first())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_and_embedding_models_are_not_offered() {
        let tags = json!({"models": [
            {"name": "qwen2.5:3b", "capabilities": ["completion", "tools"]},
            {"name": "big:120b-cloud"},
            {"name": "other:cloud"},
            {"name": "proxy:latest", "remote_host": "https://example.com"},
            {"name": "nomic-embed-text:latest", "capabilities": ["embedding"]},
            {"name": "llama3.1:latest"},
        ]});
        assert!(vision_model(&local_models(&tags)).is_none());
        let seeing = json!({"models": [
            {"name": "llava:7b", "capabilities": ["completion", "vision"]},
            {"name": "qwen3-vl:8b", "capabilities": ["completion", "vision"]},
            {"name": "qwen3-vl:cloud", "capabilities": ["completion", "vision"]},
        ]});
        assert_eq!(vision_model(&local_models(&seeing)).map(|m| m.name.as_str()), Some("qwen3-vl:8b"));
        let names: Vec<String> = local_models(&tags).into_iter().map(|m| m.name).collect();
        assert_eq!(names, ["llama3.1:latest", "qwen2.5:3b"]);
        assert_eq!(default_model(&local_models(&tags)).map(|m| m.name.as_str()), Some("llama3.1:latest"));
        assert!(local_models(&json!({})).is_empty());
        assert!(default_model(&[]).is_none());
    }
}
