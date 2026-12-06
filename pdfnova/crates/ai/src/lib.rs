//! The document assistant: summarise, answer questions with page numbers, and translate, using a
//! model that [Ollama](https://ollama.com) runs on this computer.
//!
//! Privacy: the only address contacted is Ollama's on the loopback interface, proxies and
//! redirects are refused, and Ollama's cloud models (which forward the text to a server) are
//! never offered. Nothing here runs until the user asks for it.
//!
//! Pictures can be described too, for alternate text ([`describe`]).
//!
//! The input is the text of each page, already extracted by the caller. It is untrusted: the model
//! is told to treat it as data, and has no tools it could be talked into using.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

mod ollama;
mod tasks;

pub use ollama::{Model, Ollama, default_model, vision_model};
pub use tasks::{Language, Outcome, Task, TaskError, cited_pages, describe, run};
