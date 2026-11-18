//! Ratatui rendering for every ask state and scrollback summary formatting.

use ratatui::Frame;
use ratatui::layout::{Position, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use toma_core::selection::Selection;
use toma_core::session::{Phase, Session, Stats};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::config::Styles;
use crate::ui::spinner;

const GHOST_PREFIX: &str = "❯ ";

/// Snapshot of UI state drawn onto the 2-line inline viewport.
#[derive(Debug)]
pub struct View<'a> {
    /// Active session state machine.
    pub session: &'a Session,
    /// Single-line display text for the request editor.
    pub request_display: &'a str,
    /// Display column of the editor cursor within `request_display`.
    pub cursor_col: usize,
    /// Prompt symbol prefix (default `"⇒ "`).
    pub symbol: &'a str,
    /// Current spinner tick index.
    pub spinner_tick: usize,
    /// Visual styles from configuration.
    pub styles: &'a Styles,
    /// Whether the currently shown candidate is risky.
    pub risky: bool,
    /// One-key hint shown on the answer line in place of its usual content, such as why ⌃P did nothing.
    pub notice: Option<&'a str>,
    /// Whole seconds since the running ask was sent, shown next to the spinner.
    pub elapsed_secs: u64,
}

/// Render the 2-line ask viewport into `frame`.
pub fn render(frame: &mut Frame, view: &View<'_>) {
    let area = frame.area();
    if area.height == 0 || area.width == 0 {
        return;
    }

    render_request_line(frame, Rect::new(area.x, area.y, area.width, 1), view);

    if area.height >= 2 {
        let answer = Rect::new(area.x, area.y + 1, area.width, area.height - 1);
        render_answer_line(frame, answer, view);
    }
}

/// Rows the answer area needs at `width`: the shown suggestion wrapped whole, else one row.
#[must_use]
pub fn answer_rows(view: &View<'_>, width: u16) -> u16 {
    match suggestion_lines(view, usize::from(width)) {
        Some(lines) => u16::try_from(lines.len()).unwrap_or(u16::MAX).max(1),
        None => 1,
    }
}

/// The shown suggestion as `❯ [i/N] <command>`, wrapped at `width` under the command's first column. Nothing
/// that will run is cut: the caller grows the viewport to fit. `None` outside the answered phase or under a notice.
fn suggestion_lines(view: &View<'_>, width: usize) -> Option<Vec<String>> {
    if view.notice.is_some() {
        return None;
    }
    let Phase::Answered { candidates, index, .. } = view.session.phase() else {
        return None;
    };
    let cmd = candidates.get(*index).map_or("", String::as_str);
    let text = format!("{GHOST_PREFIX}[{}/{}] {cmd}", index + 1, candidates.len());
    Some(wrap_with_indent(&text, width, GHOST_PREFIX.width()))
}

/// Break `text` into rows of at most `width` columns at spaces, splitting a word only when it is wider than a row;
/// rows after the first start with `indent` spaces.
fn wrap_with_indent(text: &str, width: usize, indent: usize) -> Vec<String> {
    let width = width.max(1);
    let indent = if indent >= width { 0 } else { indent };
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut used = 0usize;
    for (n, word) in text.split(' ').enumerate() {
        let word_w = word.width();
        let sep = usize::from(n > 0);
        if n > 0 && used + sep + word_w > width && used > indent {
            lines.push(std::mem::take(&mut line));
            line.push_str(&" ".repeat(indent));
            used = indent;
        } else if n > 0 {
            line.push(' ');
            used += 1;
        }
        // A word wider than a whole row is split where it overflows.
        for c in word.chars() {
            let w = c.width().unwrap_or(0);
            if used + w > width && used > indent {
                lines.push(std::mem::take(&mut line));
                line.push_str(&" ".repeat(indent));
                used = indent;
            }
            line.push(c);
            used += w;
        }
    }
    lines.push(line);
    lines
}

fn render_request_line(frame: &mut Frame, area: Rect, view: &View<'_>) {
    let width = usize::from(area.width);
    let left_full = format!("{}{}", view.symbol, view.request_display);
    let left_w = left_full.width();

    let sel = view.session.selection();
    let status_full = format!("ask · {} · [{}]", sel.model, sel.role);
    let status_w = status_full.width();

    let line = if left_w + 2 + status_w <= width {
        let gap = width - left_w - status_w;
        Line::from(vec![
            Span::raw(left_full),
            Span::raw(" ".repeat(gap)),
            Span::styled(status_full, view.styles.status),
        ])
    } else if width > left_w + 2 {
        let avail_status = width - left_w - 1;
        let truncated_status = truncate_with_ellipsis(&status_full, avail_status);
        let gap = width.saturating_sub(left_w + truncated_status.width());
        Line::from(vec![
            Span::raw(left_full),
            Span::raw(" ".repeat(gap)),
            Span::styled(truncated_status, view.styles.status),
        ])
    } else {
        Line::from(Span::raw(truncate_with_ellipsis(&left_full, width)))
    };

    frame.render_widget(Paragraph::new(line), area);

    let max_offset = usize::from(area.width.saturating_sub(1));
    let offset = (view.symbol.width() + view.cursor_col).min(max_offset);
    let cursor_x = area.x.saturating_add(u16::try_from(offset).unwrap_or(u16::MAX));
    frame.set_cursor_position(Position::new(cursor_x, area.y));
}

fn render_answer_line(frame: &mut Frame, area: Rect, view: &View<'_>) {
    let width = usize::from(area.width);
    let sel = view.session.selection();

    if let Some(notice) = view.notice {
        let text = truncate_with_ellipsis(&format!("{GHOST_PREFIX}{notice}"), width);
        frame.render_widget(Paragraph::new(Span::styled(text, view.styles.ghost)), area);
        return;
    }

    match view.session.phase() {
        Phase::Editing => {}
        Phase::Asking { .. } => {
            let glyph = spinner::frame(view.spinner_tick);
            let mut head = format!("{GHOST_PREFIX}{glyph} {}s", view.elapsed_secs);
            // The status line already names the chosen model; repeat it only after a fallback.
            if let Some(answering) = view.session.answering_model()
                && answering != sel.model.as_str()
            {
                head = format!("{head} · {answering}");
            }
            let stream = collapse_whitespace(&view.session.streamed().replace("**", ""));
            let text = if stream.is_empty() {
                truncate_with_ellipsis(&head, width)
            } else {
                // Show the newest text so the line visibly moves while the model thinks.
                let room = width.saturating_sub(head.width() + 3);
                format!("{head} · {}", tail_with_ellipsis(&stream, room))
            };
            let text = truncate_with_ellipsis(&text, width);
            frame.render_widget(Paragraph::new(Span::styled(text, view.styles.ghost)), area);
        }
        Phase::Answered { .. } => {
            let style = if view.risky {
                view.styles.warn
            } else {
                view.styles.ghost
            };
            let mut lines = suggestion_lines(view, width).unwrap_or_default();
            // Only a suggestion taller than the whole screen loses rows: keep its end, where pipes sit.
            let rows = usize::from(area.height);
            if lines.len() > rows {
                lines.drain(..lines.len() - rows);
            }
            let text: Vec<Line> = lines.into_iter().map(|l| Line::from(Span::styled(l, style))).collect();
            frame.render_widget(Paragraph::new(text), area);
        }
        Phase::Failed { message, .. } => {
            let model = view.session.answering_model().unwrap_or(sel.model.as_str());
            let raw = format!("{GHOST_PREFIX}{model}: {message} · Tab to retry");
            let text = truncate_with_ellipsis(&raw, width);
            frame.render_widget(Paragraph::new(Span::styled(text, view.styles.error)), area);
        }
    }
}

fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Keep the end of `input` within `max_width` columns, marking the cut with a leading `…`.
fn tail_with_ellipsis(input: &str, max_width: usize) -> String {
    if input.width() <= max_width {
        return input.to_owned();
    }
    if max_width == 0 {
        return String::new();
    }
    let mut kept: Vec<char> = Vec::new();
    let mut used = 1usize; // the leading ellipsis
    for c in input.chars().rev() {
        let w = c.width().unwrap_or(0);
        if used + w > max_width {
            break;
        }
        used += w;
        kept.push(c);
    }
    std::iter::once('…').chain(kept.into_iter().rev()).collect()
}

fn truncate_with_ellipsis(input: &str, max_width: usize) -> String {
    if input.width() <= max_width {
        return input.to_owned();
    }
    if max_width == 0 {
        return String::new();
    }
    if max_width == 1 {
        return "…".to_owned();
    }
    let target = max_width - 1;
    let mut out = String::new();
    let mut used = 0usize;
    for c in input.chars() {
        let w = c.width().unwrap_or(0);
        if used + w > target {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push('…');
    out
}

/// What one toma session spent across all its asks, refinements and retries included.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spent {
    /// Asks whose stats arrived.
    pub asks: u32,
    /// Model that answered the latest of them.
    pub model: Option<String>,
    /// Role the latest of them was asked with.
    pub role: Option<String>,
    /// Summed tokens, when any ask reported them.
    pub tokens: Option<u64>,
    /// Summed USD cost, when any ask reported it.
    pub cost: Option<f64>,
    /// Summed seconds the asks took.
    pub seconds: f64,
}

impl Spent {
    /// Add one ask's stats, with the role it was asked with.
    pub fn add(&mut self, stats: &Stats, role: &str) {
        self.asks += 1;
        self.model = Some(stats.model.clone());
        self.role = Some(role.to_owned());
        if let Some(tokens) = stats.tokens {
            self.tokens = Some(self.tokens.unwrap_or(0) + tokens);
        }
        if let Some(cost) = stats.cost {
            self.cost = Some(self.cost.unwrap_or(0.0) + cost);
        }
        self.seconds += stats.seconds;
    }

    /// `<provider/model>:<role> · <n> tok · $<cost> · <s>s`, plus ` · <n> asks` past one.
    fn describe(&self, fallback: &Selection) -> String {
        let model = self.model.as_deref().unwrap_or(fallback.model.as_str());
        let role = self.role.as_deref().unwrap_or(fallback.role.as_str());
        let tokens = self.tokens.map_or_else(|| "–".to_owned(), |n| n.to_string());
        let cost = self.cost.map_or_else(|| "–".to_owned(), |c| format!("{c:.4}"));
        let asks = if self.asks > 1 {
            format!(" · {} asks", self.asks)
        } else {
            String::new()
        };
        format!("{model}:{role} · {tokens} tok · ${cost} · {:.1}s{asks}", self.seconds)
    }
}

/// Format the sealed scrollback line: `⇒ <request> ✓ <spent>`.
#[must_use]
pub fn format_sealed(symbol: &str, request: &str, spent: &Spent, fallback: &Selection) -> String {
    format!("{symbol}{request} ✓ {}", spent.describe(fallback))
}

/// Format the cancelled scrollback line: `⇒ <request> ✗ cancelled`, then what was spent, if anything.
#[must_use]
pub fn format_cancelled(symbol: &str, request: &str, spent: &Spent, fallback: &Selection) -> String {
    if spent.asks == 0 {
        format!("{symbol}{request} ✗ cancelled")
    } else {
        format!("{symbol}{request} ✗ cancelled · {}", spent.describe(fallback))
    }
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use toma_core::selection::{Model, Role, Selection};
    use toma_core::session::{BackendEvent, Input, Session, Stats};

    use crate::config::Styles;

    use unicode_width::UnicodeWidthStr;

    use super::{
        Spent, View, answer_rows, format_cancelled, format_sealed, render, suggestion_lines, wrap_with_indent,
    };

    fn sample_session(req: &str) -> Session {
        let roles = ["smol", "default", "slow"].into_iter().map(Role::new).collect();
        let models = ["deepseek/deepseek-v4-flash", "openai/gpt-5"]
            .into_iter()
            .map(Model::new)
            .collect();
        let sel = Selection {
            roles,
            models,
            role: Role::new("smol"),
            model: Model::new("deepseek/deepseek-v4-flash"),
        };
        Session::new(req, sel)
    }

    fn draw_session(width: u16, session: &Session, risky: bool) -> (String, ratatui::buffer::Buffer) {
        let styles = Styles::default();
        let view = View {
            session,
            request_display: session.request(),
            cursor_col: session.request().len(),
            symbol: "⇒ ",
            spinner_tick: 0,
            styles: &styles,
            risky,
            notice: None,
            elapsed_secs: 3,
        };
        let backend = TestBackend::new(width, 2);
        let mut terminal = Terminal::new(backend).expect("test terminal");
        terminal.draw(|frame| render(frame, &view)).expect("draw");
        let buf = terminal.backend().buffer().clone();
        let mut lines = Vec::new();
        for y in 0..2 {
            let mut row = String::new();
            for x in 0..width {
                row.push_str(buf[(x, y)].symbol());
            }
            lines.push(row.trim_end().to_owned());
        }
        (lines.join("\n"), buf)
    }

    #[test]
    fn state_1_editing() {
        let s = sample_session("show the 5 biggest files");
        let (out, _) = draw_session(80, &s, false);
        assert!(out.contains("ask · deepseek/deepseek-v4-flash · [smol]"));
        insta::assert_snapshot!(out);
    }

    /// A session asking, with `answering` reported and `deltas` streamed.
    fn asking_session(answering: &str, deltas: &[&str]) -> Session {
        let mut s = sample_session("show the 5 biggest files");
        let _ = s.on_input(Input::Enter);
        let model = answering.to_owned();
        s.on_backend(1, BackendEvent::Answering { model });
        for delta in deltas {
            s.on_backend(1, BackendEvent::Delta((*delta).to_owned()));
        }
        s
    }

    fn fallback() -> Selection {
        Selection {
            roles: vec![Role::new("smol")],
            models: vec![Model::new("x/y")],
            role: Role::new("smol"),
            model: Model::new("x/y"),
        }
    }

    fn stats(model: &str, tokens: u64, cost: f64, seconds: f64) -> Stats {
        Stats {
            model: model.to_owned(),
            tokens: Some(tokens),
            cost: Some(cost),
            seconds,
        }
    }

    #[test]
    fn spent_sums_every_ask_and_names_the_latest_model() {
        let mut spent = Spent::default();
        spent.add(&stats("a/one", 100, 0.0001, 1.0), "smol");
        spent.add(&stats("b/two", 20, 0.0002, 0.5), "slow");
        assert_eq!(
            format_sealed("⇒ ", "req", &spent, &fallback()),
            "⇒ req ✓ b/two:slow · 120 tok · $0.0003 · 1.5s · 2 asks"
        );
    }

    #[test]
    fn cancelled_line_shows_what_was_spent_only_after_an_answer() {
        assert_eq!(
            format_cancelled("⇒ ", "req", &Spent::default(), &fallback()),
            "⇒ req ✗ cancelled"
        );
        let mut spent = Spent::default();
        spent.add(&stats("a/one", 100, 0.0001, 1.25), "default");
        assert_eq!(
            format_cancelled("⇒ ", "req", &spent, &fallback()),
            "⇒ req ✗ cancelled · a/one:default · 100 tok · $0.0001 · 1.2s"
        );
    }

    #[test]
    fn wrap_breaks_at_spaces_and_indents_continuations() {
        assert_eq!(
            wrap_with_indent("❯ [1/2] aaa bbb ccc ddd", 12, 2),
            vec!["❯ [1/2] aaa", "  bbb ccc", "  ddd"]
        );
        assert_eq!(wrap_with_indent("short", 80, 2), vec!["short"]);
    }

    #[test]
    fn wrap_splits_a_word_wider_than_a_row() {
        assert_eq!(wrap_with_indent("❯ abcdefghij", 6, 2), vec!["❯ abcd", "  efgh", "  ij"]);
    }

    #[test]
    fn answer_rows_fit_the_whole_suggestion_with_the_counter_first() {
        let mut s = sample_session("x");
        let _ = s.on_input(Input::Enter);
        let long = "echo ".repeat(30);
        s.on_backend(1, BackendEvent::Candidates(vec![long.trim_end().to_owned()]));
        let styles = Styles::default();
        let view = View {
            session: &s,
            request_display: "x",
            cursor_col: 1,
            symbol: "⇒ ",
            spinner_tick: 0,
            styles: &styles,
            risky: false,
            notice: None,
            elapsed_secs: 0,
        };
        assert_eq!(answer_rows(&view, 40), 5);
        let lines = suggestion_lines(&view, 40).unwrap_or_default();
        assert!(lines[0].starts_with("❯ [1/1] echo"), "{lines:?}");
        assert!(lines.iter().all(|l| l.width() <= 40), "{lines:?}");
    }

    #[test]
    fn state_2_asking_with_stream() {
        let s = asking_session("deepseek/deepseek-v4-flash", &["du -sh config/* | sort"]);
        let (out, _) = draw_session(80, &s, false);
        insta::assert_snapshot!(out);
    }

    #[test]
    fn state_3_answer_counter() {
        let mut s = sample_session("show the 5 biggest files");
        let _ = s.on_input(Input::Enter);
        s.on_backend(
            1,
            BackendEvent::Candidates(vec![
                "du -sh config/* | sort -hr | head -n 5".to_owned(),
                "cmd2".to_owned(),
                "cmd3".to_owned(),
                "cmd4".to_owned(),
                "cmd5".to_owned(),
            ]),
        );
        let (out, _) = draw_session(80, &s, false);
        assert!(out.contains("[1/5]"));
        insta::assert_snapshot!(out);
    }

    #[test]
    fn state_3_risky_answer() {
        let mut s = sample_session("delete build dir");
        let _ = s.on_input(Input::Enter);
        s.on_backend(1, BackendEvent::Candidates(vec!["rm -rf build".to_owned()]));
        let (out, buf) = draw_session(80, &s, true);
        assert_eq!(buf[(0, 1)].style().fg, Styles::default().warn.fg);
        insta::assert_snapshot!(out);
    }

    #[test]
    fn asking_shows_newest_stream_text_and_hides_the_chosen_model() {
        let s = asking_session(
            "deepseek/deepseek-v4-flash",
            &[
                "**Planning** first words ",
                "then a long tail of reasoning that ends here",
            ],
        );
        let (out, _) = draw_session(40, &s, false);
        let answer = out.lines().nth(1).unwrap_or_default();
        assert!(answer.contains("3s"), "{answer}");
        assert!(answer.trim_end().ends_with("ends here"), "{answer}");
        assert!(
            !answer.contains("deepseek"),
            "chosen model is on the status line: {answer}"
        );
        assert!(!answer.contains("**"), "{answer}");
    }

    #[test]
    fn asking_names_the_answering_model_after_a_fallback() {
        let s = asking_session("google/fallback", &[]);
        let (out, _) = draw_session(80, &s, false);
        assert!(
            out.lines().nth(1).unwrap_or_default().contains("google/fallback"),
            "{out}"
        );
    }

    #[test]
    fn state_8_error() {
        let mut s = sample_session("show the 5 biggest files");
        let _ = s.on_input(Input::Enter);
        s.on_backend(1, BackendEvent::Failed("429 usage limit".to_owned()));
        let (out, buf) = draw_session(80, &s, false);
        assert_eq!(buf[(0, 1)].style().fg, Styles::default().error.fg);
        insta::assert_snapshot!(out);
    }

    #[test]
    fn state_9_role_changed() {
        let mut s = sample_session("show the 5 biggest files");
        let _ = s.on_input(Input::RoleKey);
        let (out, _) = draw_session(80, &s, false);
        assert!(out.contains("[default]"));
        insta::assert_snapshot!(out);
    }

    #[test]
    fn narrow_terminal_truncates_status() {
        let s = sample_session("list files");
        let (out, _) = draw_session(30, &s, false);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 1, "status must truncate, never wrap to line 2: {out:?}");
        insta::assert_snapshot!(out);
    }
}
