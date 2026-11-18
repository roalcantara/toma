//! Pure ask-session state machine covering states 1–10.

pub mod event;
pub mod state;

pub use event::{BackendEvent, Effect, Input};
pub use state::{Phase, Stats};

use crate::selection::Selection;

/// Stateful transition machine for one `toma ask` invocation.
#[derive(Debug, Clone)]
pub struct Session {
    request: String,
    selection: Selection,
    phase: Phase,
    generation: u64,
    streamed: String,
    answering_model: Option<String>,
    pending_stats: Option<Stats>,
}

impl Session {
    /// Create a new session in [`Phase::Editing`] with `initial_request` and `selection`.
    #[must_use]
    pub fn new(initial_request: impl Into<String>, selection: Selection) -> Self {
        Self {
            request: initial_request.into(),
            selection,
            phase: Phase::Editing,
            generation: 0,
            streamed: String::new(),
            answering_model: None,
            pending_stats: None,
        }
    }

    /// Process a user input and return the side effect to execute.
    pub fn on_input(&mut self, input: Input) -> Effect {
        match input {
            Input::Edited(text) => {
                self.request = text;
                Effect::None
            }
            Input::Enter => self.handle_enter(),
            Input::Tab => self.handle_tab(),
            Input::BackTab => {
                if let Phase::Answered { candidates, index, .. } = &mut self.phase
                    && !candidates.is_empty()
                {
                    *index = if *index == 0 { candidates.len() - 1 } else { *index - 1 };
                }
                Effect::None
            }
            Input::Cancel => Effect::Cancel {
                request: self.request.clone(),
            },
            Input::RoleKey => {
                self.selection.next_role();
                Effect::None
            }
            Input::ModelKey => {
                self.selection.next_model();
                Effect::None
            }
        }
    }

    /// Apply a backend event tagged with `generation`; stale generations are ignored.
    pub fn on_backend(&mut self, generation: u64, event: BackendEvent) {
        if generation != self.generation {
            return;
        }
        match event {
            BackendEvent::Answering { model } => {
                self.answering_model = Some(model);
            }
            BackendEvent::Delta(chunk) => {
                self.streamed.push_str(&chunk);
            }
            BackendEvent::Candidates(candidates) => {
                let asked = self.current_asked();
                if candidates.is_empty() {
                    self.phase = Phase::Failed {
                        asked,
                        message: "no command returned".to_owned(),
                    };
                } else {
                    self.phase = Phase::Answered {
                        asked,
                        candidates,
                        index: 0,
                        stats: self.pending_stats.take(),
                    };
                }
            }
            BackendEvent::Stats(stats) => {
                if let Phase::Answered { stats: slot, .. } = &mut self.phase {
                    *slot = Some(stats);
                } else {
                    self.pending_stats = Some(stats);
                }
            }
            BackendEvent::Failed(message) => {
                let asked = self.current_asked();
                self.phase = Phase::Failed { asked, message };
            }
        }
    }

    fn current_asked(&self) -> String {
        match &self.phase {
            Phase::Asking { asked } | Phase::Answered { asked, .. } | Phase::Failed { asked, .. } => asked.clone(),
            Phase::Editing => self.request.clone(),
        }
    }

    fn handle_enter(&mut self) -> Effect {
        match &self.phase {
            Phase::Editing | Phase::Failed { .. } => self.start_ask(None),
            Phase::Asking { .. } => Effect::None,
            Phase::Answered { candidates, index, .. } => candidates
                .get(*index)
                .cloned()
                .map_or(Effect::None, |command| Effect::Seal { command }),
        }
    }

    fn handle_tab(&mut self) -> Effect {
        match &mut self.phase {
            Phase::Editing | Phase::Failed { .. } => self.start_ask(None),
            Phase::Asking { asked } => {
                if self.request == *asked {
                    Effect::None
                } else {
                    self.start_ask(None)
                }
            }
            Phase::Answered {
                asked,
                candidates,
                index,
                ..
            } => {
                if self.request == *asked {
                    if !candidates.is_empty() {
                        *index = (*index + 1) % candidates.len();
                    }
                    Effect::None
                } else {
                    let previous = candidates.get(*index).cloned();
                    self.start_ask(previous)
                }
            }
        }
    }

    fn start_ask(&mut self, previous: Option<String>) -> Effect {
        if self.request.trim().is_empty() {
            return Effect::None;
        }
        self.generation += 1;
        self.streamed.clear();
        self.answering_model = None;
        self.pending_stats = None;
        let request = self.request.clone();
        self.phase = Phase::Asking { asked: request.clone() };
        Effect::Ask {
            generation: self.generation,
            request,
            previous,
        }
    }

    /// Current editable request text.
    #[must_use]
    pub fn request(&self) -> &str {
        &self.request
    }

    /// Current session phase.
    #[must_use]
    pub const fn phase(&self) -> &Phase {
        &self.phase
    }

    /// Accumulated streamed text for the active ask.
    #[must_use]
    pub fn streamed(&self) -> &str {
        &self.streamed
    }

    /// Concrete model answering the active ask, if already reported.
    #[must_use]
    pub fn answering_model(&self) -> Option<&str> {
        self.answering_model.as_deref()
    }

    /// Current role and model selection.
    #[must_use]
    pub const fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Current monotonic ask generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Currently visible command alternative, if in [`Phase::Answered`].
    #[must_use]
    pub fn current_candidate(&self) -> Option<&str> {
        match &self.phase {
            Phase::Answered { candidates, index, .. } => candidates.get(*index).map(String::as_str),
            _ => None,
        }
    }

    /// Stats for the current answer, if available.
    #[must_use]
    pub const fn stats(&self) -> Option<&Stats> {
        match &self.phase {
            Phase::Answered { stats, .. } => stats.as_ref(),
            _ => self.pending_stats.as_ref(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::selection::{Model, Role, Selection};

    use super::{BackendEvent, Effect, Input, Phase, Session, Stats};

    fn make_session(req: &str) -> Session {
        let sel = Selection {
            roles: vec![Role::new("smol"), Role::new("default"), Role::new("slow")],
            models: vec![Model::new("deepseek/v4-flash"), Model::new("openai/gpt-5")],
            role: Role::new("smol"),
            model: Model::new("deepseek/v4-flash"),
        };
        Session::new(req, sel)
    }

    fn answer_session(session: &mut Session, generation: u64, cmds: &[&str]) {
        session.on_backend(
            generation,
            BackendEvent::Answering {
                model: "deepseek/v4-flash".to_owned(),
            },
        );
        session.on_backend(
            generation,
            BackendEvent::Candidates(cmds.iter().map(|s| (*s).to_owned()).collect()),
        );
        session.on_backend(
            generation,
            BackendEvent::Stats(Stats {
                model: "deepseek/v4-flash".to_owned(),
                tokens: Some(120),
                cost: Some(0.0004),
                seconds: 1.5,
            }),
        );
    }

    #[test]
    fn enter_with_no_answer_asks() {
        let mut s = make_session("biggest files");
        let effect = s.on_input(Input::Enter);
        assert_eq!(
            effect,
            Effect::Ask {
                generation: 1,
                request: "biggest files".to_owned(),
                previous: None
            }
        );
        assert_eq!(
            s.phase(),
            &Phase::Asking {
                asked: "biggest files".to_owned()
            }
        );
    }

    #[test]
    fn tab_with_no_answer_asks() {
        let mut s = make_session("biggest files");
        let effect = s.on_input(Input::Tab);
        assert_eq!(
            effect,
            Effect::Ask {
                generation: 1,
                request: "biggest files".to_owned(),
                previous: None
            }
        );
    }

    #[test]
    fn tab_with_unchanged_request_cycles() {
        let mut s = make_session("biggest files");
        let _ = s.on_input(Input::Tab);
        answer_session(&mut s, 1, &["cmd1", "cmd2", "cmd3"]);
        assert_eq!(s.current_candidate(), Some("cmd1"));

        assert_eq!(s.on_input(Input::Tab), Effect::None);
        assert_eq!(s.current_candidate(), Some("cmd2"));

        assert_eq!(s.on_input(Input::Tab), Effect::None);
        assert_eq!(s.current_candidate(), Some("cmd3"));

        assert_eq!(s.on_input(Input::Tab), Effect::None);
        assert_eq!(s.current_candidate(), Some("cmd1"));
    }

    #[test]
    fn back_tab_cycles_back() {
        let mut s = make_session("biggest files");
        let _ = s.on_input(Input::Tab);
        answer_session(&mut s, 1, &["cmd1", "cmd2", "cmd3"]);

        assert_eq!(s.on_input(Input::BackTab), Effect::None);
        assert_eq!(s.current_candidate(), Some("cmd3"));

        assert_eq!(s.on_input(Input::BackTab), Effect::None);
        assert_eq!(s.current_candidate(), Some("cmd2"));
    }

    #[test]
    fn tab_with_edited_request_reasks_with_previous() {
        let mut s = make_session("biggest files");
        let _ = s.on_input(Input::Tab);
        answer_session(&mut s, 1, &["du -sh *", "find ."]);
        let _ = s.on_input(Input::Tab); // select "find ."

        assert_eq!(
            s.on_input(Input::Edited("biggest files - using fd".to_owned())),
            Effect::None
        );
        let effect = s.on_input(Input::Tab);
        assert_eq!(
            effect,
            Effect::Ask {
                generation: 2,
                request: "biggest files - using fd".to_owned(),
                previous: Some("find .".to_owned()),
            }
        );
    }

    #[test]
    fn enter_with_answer_seals_shown_even_if_edited() {
        let mut s = make_session("biggest files");
        let _ = s.on_input(Input::Tab);
        answer_session(&mut s, 1, &["du -sh *", "find ."]);
        let _ = s.on_input(Input::Tab); // show "find ."
        let _ = s.on_input(Input::Edited("biggest files edited".to_owned()));

        assert_eq!(
            s.on_input(Input::Enter),
            Effect::Seal {
                command: "find .".to_owned()
            }
        );
    }

    #[test]
    fn enter_while_asking_does_nothing() {
        let mut s = make_session("biggest files");
        let _ = s.on_input(Input::Enter);
        assert_eq!(s.on_input(Input::Enter), Effect::None);
        assert_eq!(s.generation(), 1);
    }

    #[test]
    fn enter_on_error_retries() {
        let mut s = make_session("biggest files");
        let _ = s.on_input(Input::Enter);
        s.on_backend(1, BackendEvent::Failed("429 usage limit".to_owned()));
        assert_eq!(
            s.phase(),
            &Phase::Failed {
                asked: "biggest files".to_owned(),
                message: "429 usage limit".to_owned()
            }
        );

        assert_eq!(
            s.on_input(Input::Enter),
            Effect::Ask {
                generation: 2,
                request: "biggest files".to_owned(),
                previous: None
            }
        );
    }

    #[test]
    fn tab_on_error_retries() {
        let mut s = make_session("biggest files");
        let _ = s.on_input(Input::Tab);
        s.on_backend(1, BackendEvent::Failed("timeout".to_owned()));

        assert_eq!(
            s.on_input(Input::Tab),
            Effect::Ask {
                generation: 2,
                request: "biggest files".to_owned(),
                previous: None
            }
        );
    }

    #[test]
    fn cancel_returns_request() {
        let mut s = make_session("biggest files");
        let _ = s.on_input(Input::Edited("edited request".to_owned()));
        assert_eq!(
            s.on_input(Input::Cancel),
            Effect::Cancel {
                request: "edited request".to_owned()
            }
        );
    }

    #[test]
    fn role_key_cycles_role_keeps_model() {
        let mut s = make_session("x");
        assert_eq!(s.on_input(Input::RoleKey), Effect::None);
        assert_eq!(s.selection().role, Role::new("default"));
        assert_eq!(s.selection().model, Model::new("deepseek/v4-flash"));
    }

    #[test]
    fn model_key_cycles_model_keeps_role() {
        let mut s = make_session("x");
        assert_eq!(s.on_input(Input::ModelKey), Effect::None);
        assert_eq!(s.selection().model, Model::new("openai/gpt-5"));
        assert_eq!(s.selection().role, Role::new("smol"));
    }

    #[test]
    fn stale_events_after_reask_are_ignored() {
        let mut s = make_session("first");
        let _ = s.on_input(Input::Enter); // gen 1
        let _ = s.on_input(Input::Edited("second".to_owned()));
        let _ = s.on_input(Input::Tab); // gen 2

        s.on_backend(
            1,
            BackendEvent::Answering {
                model: "old/model".to_owned(),
            },
        );
        s.on_backend(1, BackendEvent::Delta("stale".to_owned()));
        s.on_backend(1, BackendEvent::Candidates(vec!["stale cmd".to_owned()]));
        s.on_backend(1, BackendEvent::Failed("stale error".to_owned()));

        assert_eq!(
            s.phase(),
            &Phase::Asking {
                asked: "second".to_owned()
            }
        );
        assert_eq!(s.streamed(), "");
        assert_eq!(s.answering_model(), None);

        s.on_backend(2, BackendEvent::Delta("fresh".to_owned()));
        assert_eq!(s.streamed(), "fresh");
    }
}
