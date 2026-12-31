//! Slow work on a second thread: calls to a language model. One at a time.

use crate::shared::plural;
use craft_ai_core::chat::{self, Cancel, ChatMessage, ChatReply, ChatRequest};
use craft_ai_core::{deepseek, providers, CraftAiConfig};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use writercraft_core::advice::{advise, smooth, Advice, Passage, Smoothed};

pub enum Task {
    /// Write a draft with the model set up in `~/.craft/ai_config.json`.
    Draft { prompt: String },
    /// Ask the same model for a few things that could happen.
    Ideas { prompt: String },
    /// Search the web with DeepSeek. Leaves this computer and costs a little.
    Research { notes: String, excerpt: String },
    /// Read a scan with DeepSeek. The file leaves this computer.
    Ocr { path: PathBuf },
    /// Ask the model about marked passages, one after the other.
    Advice {
        chapter: String,
        text: String,
        passages: Vec<Passage>,
    },
}

/// Advice on one passage of a chapter. It arrives while the job still runs.
pub struct Advised {
    pub chapter: String,
    pub advice: Advice,
}

pub struct Done {
    pub title: String,
    pub result: Result<String, String>,
    /// What was done to a draft on the way, and what is left to do.
    pub note: String,
}

/// What is known about the model that would write a draft.
#[derive(Debug, Clone, Default)]
pub struct Model {
    pub label: String,
    pub local: bool,
    /// None while the check runs.
    pub ready: Option<bool>,
}

#[derive(Default)]
pub struct Jobs {
    running: Option<(String, Receiver<Done>, Cancel)>,
    advised: Option<Receiver<Advised>>,
    probe: Option<Receiver<bool>>,
    pub model: Model,
}

const RESEARCH_RULES: &str = "You are a research assistant for a manuscript. Search and read \
pages. Every factual claim needs a source URL. If you cannot cite it, write [construction: what \
to verify]. Do not write the chapter.";

fn draft(prompt: String, cancel: &Cancel) -> Result<String, String> {
    let request = ChatRequest {
        messages: vec![ChatMessage::user(prompt)],
        tools: Vec::new(),
        max_tokens: 6000,
        num_ctx: Some(16384),
    };
    let config = CraftAiConfig::load();
    // A local model now and then answers with nothing, so it is asked once more.
    for _ in 0..2 {
        let outcome = chat::chat(&config, &request, cancel).map_err(|e| e.to_string())?;
        match outcome.reply {
            ChatReply::Text(text) if is_blank(&text) => {}
            ChatReply::Text(text) => return Ok(text),
            ChatReply::ToolCalls { .. } => {
                return Err("the model asked for tools and wrote no text".into())
            }
        }
    }
    Err("the model answered twice without any text; try again".into())
}

/// What the writer is told about the short sentences of a draft.
fn smoothing_note(s: &Smoothed) -> String {
    let mut note = Vec::new();
    if s.joined > 0 {
        let places = plural(s.joined, "place");
        note.push(format!("Short sentences in a row were joined in {places}."));
    }
    if !s.left.is_empty() {
        let left = s.left.join(".\" \"");
        note.push(format!("Still short sentences in a row: \"{left}.\""));
    }
    note.join(" ")
}

/// Sends each piece of advice on as it comes. Returns what to say at the end.
fn ask_about(
    chapter: &str,
    text: &str,
    passages: &[Passage],
    cancel: &Cancel,
    tx: &Sender<Advised>,
) -> Result<String, String> {
    let (mut edits, mut unread) = (0, 0);
    for passage in passages {
        let mut gone = None;
        let advice = advise(text, passage, |prompt| {
            draft(prompt, cancel).inspect_err(|e| gone = Some(e.clone()))
        });
        if let Some(e) = gone {
            return Err(e);
        }
        match advice {
            Ok(advice) => {
                edits += usize::from(advice.edit.is_some());
                let chapter = chapter.to_string();
                let _ = tx.send(Advised { chapter, advice });
            }
            Err(_) => unread += 1,
        }
    }
    let read = passages.len() - unread;
    let mut said = format!(
        "{} looked at, {} suggested",
        plural(read, "passage"),
        plural(edits, "edit")
    );
    if unread > 0 {
        said.push_str(&format!(", {} could not be read", plural(unread, "answer")));
    }
    Ok(said)
}

/// No prose at all, or only a heading.
fn is_blank(text: &str) -> bool {
    writercraft_core::text::Prose::read(text).words.is_empty()
}

impl Jobs {
    /// Looks up the model and asks its server, in the background, whether it is there.
    pub fn check_model(&mut self) {
        let config = CraftAiConfig::load();
        self.model = Model {
            label: chat::label(&config),
            local: chat::is_local(&config),
            ready: None,
        };
        let (tx, rx) = channel();
        self.probe = Some(rx);
        std::thread::spawn(move || {
            // The config names local servers "local"; the resolver knows that alias.
            let ready = providers::resolve_provider(&config.provider).is_some_and(|kind| {
                let report = providers::probe(&config, kind);
                report.reachable && report.models.contains(&config.model)
            });
            let _ = tx.send(ready);
        });
    }

    pub fn running(&self) -> Option<&str> {
        self.running.as_ref().map(|(title, ..)| title.as_str())
    }

    pub fn cancel(&mut self) {
        if let Some((_, _, cancel)) = &self.running {
            cancel.cancel();
        }
    }

    pub fn start(&mut self, task: Task, ctx: &eframe::egui::Context) -> Result<(), String> {
        if let Some(title) = self.running() {
            return Err(format!("{title} is still running"));
        }
        let title = match &task {
            Task::Draft { .. } => format!("Draft by {}", self.model.label),
            Task::Ideas { .. } => format!("Ideas by {}", self.model.label),
            Task::Research { .. } => "Research by DeepSeek".to_string(),
            Task::Ocr { .. } => "Page text by DeepSeek".to_string(),
            Task::Advice { .. } => format!("Advice by {}", self.model.label),
        };
        let cancel = Cancel::new();
        let (tx, rx) = channel();
        let (step, advised) = channel();
        self.advised = Some(advised);
        self.running = Some((title.clone(), rx, cancel.clone()));
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut note = String::new();
            let result = match task {
                Task::Draft { prompt } => draft(prompt, &cancel).map(|text| {
                    let smoothed = smooth(&text, |prompt| draft(prompt, &cancel));
                    note = smoothing_note(&smoothed);
                    smoothed.text
                }),
                Task::Ideas { prompt } => draft(prompt, &cancel),
                Task::Research { notes, excerpt } => {
                    let user = format!("Notes: {notes}\n\nChapter ending:\n{excerpt}");
                    deepseek::research(RESEARCH_RULES, &user)
                        .map(|r| {
                            format!(
                                "{}\n\n({} searches, {} pages read, about ${:.4})",
                                r.text,
                                r.search_requests,
                                r.fetch_requests,
                                r.estimate_usd()
                            )
                        })
                        .map_err(|e| e.to_string())
                }
                Task::Advice {
                    chapter,
                    text,
                    passages,
                } => ask_about(&chapter, &text, &passages, &cancel, &step),
                Task::Ocr { path } => deepseek::ocr_file(&path).map_err(|e| e.to_string()),
            };
            let _ = tx.send(Done {
                title,
                result,
                note,
            });
            ctx.request_repaint();
        });
        Ok(())
    }

    /// Advice that has arrived since the last frame.
    pub fn advised(&mut self) -> Vec<Advised> {
        self.advised.iter().flat_map(|rx| rx.try_iter()).collect()
    }

    /// Call once per frame. Returns a job that has just ended.
    pub fn poll(&mut self) -> Option<Done> {
        if let Some(ready) = self.probe.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.model.ready = Some(ready);
            self.probe = None;
        }
        let done = self.running.as_ref()?.1.try_recv().ok()?;
        self.running = None;
        Some(done)
    }
}

#[cfg(test)]
mod tests {
    use super::{is_blank, smoothing_note, Smoothed};

    #[test]
    fn the_note_tells_what_was_joined_and_what_is_left() {
        let mut s = Smoothed::default();
        assert_eq!(smoothing_note(&s), "");
        s.joined = 2;
        let joined = "Short sentences in a row were joined in 2 places.";
        assert_eq!(smoothing_note(&s), joined);
        s.left = vec!["He ran. He fell. He lay still".into()];
        let left = "Still short sentences in a row: \"He ran. He fell. He lay still.\"";
        assert_eq!(smoothing_note(&s), format!("{joined} {left}"));
    }

    #[test]
    fn an_answer_without_prose_is_blank() {
        assert!(is_blank(""));
        assert!(is_blank("\n# The light stops\n\n"));
        assert!(!is_blank("# The light stops\n\nShe wrote it down."));
    }
}
