# D9 design brief for Claude Design

Status: the brief for the D9 design round (layout and colours), 2026-11-18. **For this round it wins over
everything else in this repository.** Run prompts are at the end; the owner asks for one run at a time.

## Read first

| File                                                                                                     | Why                                                                                                                                                                                                                                                                           |
| -------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| This brief                                                                                               | The elements, keys, screens and rules of the redesign.                                                                                                                                                                                                                        |
| [`terminal.html`](terminal.html), [`terminal.png`](terminal.png)                                         | The Ghostty window every screen is drawn in.                                                                                                                                                                                                                                  |
| [`DESIGN.md`](../../DESIGN.md), [`CONTEXT.md`](../../CONTEXT.md)                                         | What is built **today**, before this redesign. Where they differ from this brief, the brief wins: keys (⌃P, ⌃T, Enter accepting and Tab refining are replaced), words (alternative → suggestion, request line → prompt input), and single-line alternatives (now multi-line). |
| [`PRODUCT.md`](../../PRODUCT.md)                                                                         | Principles that still hold: inline, never modal (a frame drawn in the shell's rows is still inline); never lose typed text; never run model output.                                                                                                                           |
| [`crates/toma/src/ui/render.rs`](../../crates/toma/src/ui/render.rs) and `crates/toma/src/ui/snapshots/` | How screens are drawn today, cell by cell: what ratatui gives you.                                                                                                                                                                                                            |
| [`crates/toma/src/config.rs`](../../crates/toma/src/config.rs) (`[style]`)                               | Today's colour slots; the roles below replace and extend them.                                                                                                                                                                                                                |
| [`crates/toma-core/src/risky.rs`](../../crates/toma-core/src/risky.rs)                                   | What counts as a risky command.                                                                                                                                                                                                                                               |
| [`TODO.md`](../../TODO.md)                                                                               | The roadmap behind WHAT COMES LATER.                                                                                                                                                                                                                                          |

## Output (every run)

- Write **only** under `tmp/design/run-<n>/` (gitignored). Change nothing else: no source code, no docs, no
  config, no commits.
- `screens.json`: `{"name", "idea", "tradeoff", "screens": {"S1": [...], ..., "S12": [...]}}`. Each screen is
  exactly 16 rows; each row is a list of spans `{"t": text, "fg": role, "bg": role, "m": [modifiers]}`, where `fg`
  and `bg` are colour **roles** (below), never hex, and `null` means the terminal default. Rows 1 and 2 hold the
  prompt exactly as given. A row's width, counting a wide glyph as two cells, is at most 90.
- `index.html`: self-contained (fonts may load from Google Fonts), it draws `screens.json`'s screens inside the
  Ghostty window, maps roles to the Catppuccin Mocha hex values below, and shows the screen named in the URL
  hash (`index.html#S6`; `S1` by default), with a row of buttons above the window to switch screens.
- Colour roles: `text`, `dim`, `accent1` (blue), `accent2` (pink), `accent3` (teal), `warn`, `error`, `ok`, `band`
  (a faint background derived from the terminal background). Roles are what lets toma follow any terminal theme.
- In your reply: the concept's name, one sentence on its idea, and its trade-off.

## Owner review of Run 1 (rules for every run)

These four rules come from the owner's review of Run 1 ("Masthead") and bind every run, Run 1's revision
included. Where they differ from anything below, they win.

1. **"More than one" is one compact mark, never one mark per item.** Dots per model break with 20 models and push
   the status line past the edge. Use a fixed-width mark such as `2/6` or `‹›` beside the backend, model or role,
   or none when there is only one. The status line uses the short model name and never touches the right edge.
2. **The prompt input is Markdown source.** Markers stay visible, dimmed, and their content is styled: `` `.git` ``
   keeps its backticks, `**bold**` its asterisks, a list its `- `. Hiding markers makes the cursor jump over
   invisible cells. `@file`, `/skill` and `#command` tokens stay as typed, styled as tokens.
3. **The footer has fixed slots in a fixed order.** Slot 1 is the main action, and only its label changes (ask,
   accept, pick); then cycle, then switch (⌃B ⌃T ⌃R), then `esc` (always last); stats on the right. At most five
   slots. A slot that does not apply is left out, but the rest keep their order. No filler such as "any other key
   keeps editing".
4. **Everything reads left to right**, the summary included: the request first, then model:role and stats on the
   same line when they fit, otherwise on the next line, indented under the request. Nothing is right-aligned except
   the live stats in the footer.

## Shared context

```text
toma is a small companion for the zsh command line. You type what you want in plain English, it asks an AI
model, and it proposes a shell command. It never runs anything: the command lands on your normal prompt, where you
can edit it or press Enter to run it yourself. It must feel like a native shell plugin, not a separate app.

=== THE MEDIUM: A TERMINAL, DRAWN CELL BY CELL ===
toma is built with Rust and ratatui (an inline viewport). Design screens that ratatui can reproduce exactly.
- Build the prototype in HTML on a CHARACTER GRID: every screen is exactly 90 columns x 16 rows of monospace cells
  (JetBrains Mono, one character per cell), drawn inside the Ghostty window of docs/design/terminal.html
  (picture: terminal.png). Reuse its CSS for the frame: title bar, traffic lights, cyan focus glow, background
  #111116.
- A cell has one glyph, a foreground colour, a background colour, and these modifiers only: bold, dim, italic,
  underline, reversed, crossed-out. Nothing is smaller than a cell: no pixel padding, no line height, no font
  sizes, no shadows, gradients, blur, transparency, or CSS borders and rounded rectangles.
- Shapes come only from Unicode glyphs: box drawing (including rounded corners ╭╮╰╯ and dashed lines ┄┆),
  blocks (▎▌█), powerline separators. A border costs a whole row or column. Prefer single-width symbols; emoji
  take two cells.
- Rows 1-2 are the user's Powerlevel10k prompt: "~/dots main" on the left, "22:41:12" on the right. Row 2 ends in
  "❯". toma takes over from row 2 (the ❯ line) downwards. It never draws above it and never floats over text: no
  overlays, pop-ups or dialogs. It grows downwards only, and uses as few rows as each state needs.
- Check every row: no row may be wider than 90 cells.
- Each screen is a static frame; no animation in this round.

=== THE ELEMENTS ===
1. The prompt input: the user's request in their own words, typed where the shell prompt line was. It is an
   EDITOR, and it grows:
   - Multi-line: ⌥Enter adds a line; a long line wraps. It can grow to 3+ lines without the layout around it
     breaking.
   - The arrow keys and End edit it (move along a line, ↑ ↓ between lines); they never accept or cycle anything,
     except where they would otherwise do nothing or a list is open (see THE KEYS).
   - History hint: as the user types, a completion from their past requests appears as ghost text after the
     cursor, ONLY when the cursor is at the very end of the prompt input. There, → or End accepts it; anywhere
     else they move the cursor and no ghost text shows. It must look different from a suggestion, which is also a
     proposal.
   - Autocomplete: typing @ (a file), / (a skill) or # (a shell command) opens a short list of matches. toma
     cannot draw over text, so the list takes real rows under the cursor and pushes everything below it down.
     While the list is open, ↑ ↓ (or ⌃N ⌃P) move in it, Tab or Enter picks, Esc closes it; once it closes, ↑ ↓
     move between request lines again. The open list must look clearly in charge of ↑ ↓ (a selected row, a
     border or band), so the user knows the arrows are not moving the cursor.
   - The same list look is reused later for history search and for model and role pickers.
   - References and Markdown: a picked @file, /skill or #command becomes a highlighted token inside the request;
     `code` and **bold** in the request render as Markdown.
2. The backend, the model answering, and its role. The backend is how toma reaches models: native, omp or llm.
   A role is a speed/cost profile: smol, default or slow.
   - Model names are long. Design for both of these, at full length and in the layout's shortened form, if it
     has one (for example "mai-flash-1.1"):
       github-copilot/mai-code-1.1-flash      (33 cells)
       google-antigravity/gemini-3.8-flash    (35 cells)
   - The same model can come from two providers (opencode-zen/deepseek-v4-flash and deepseek/deepseek-v4-flash),
     so a shortened name must still tell the providers apart (for example a provider initial or icon).
   - ⌃B cycles backends, ⌃T cycles models and ⌃R cycles roles, but ONLY when more than one is available. When
     it can cycle, the screen must convey "there are more" (for example, a position like 2/4, arrows or dots:
     your call). When there is only one, it shows no cycling affordance and no key.
3. Thinking: while the model works, it shows the elapsed seconds and the tokens streamed, once each, never twice.
   - The model's reasoning text streams in. It is COLLAPSED by default (at most one line, or just an indicator),
     and ⌃O EXPANDS it to show several lines; ⌃O again collapses it. Expanded reasoning pushes the rows below it
     down. The screen must show that it can be expanded.
4. The suggestions: up to 5 alternative commands, one shown at a time, with a counter (1 of 3).
   - A suggestion can be MULTI-LINE: a long command wraps, and a script has several real lines, kept as lines
     when it lands on the shell prompt. Show both.
   - The whole command is ALWAYS shown, never cut with "…": the part that would be hidden may be what matters
     (a trailing "| xargs rm"). Wrapped rows break at spaces and the area grows with the answer.
   - The counter appears once, in one predictable place, never at the end of the command. (Today it sits before
     the command: "[1/3] du -sh ...".)
   - A suggestion is a proposal, not yet typed: dimmed, never bold, and never mistaken for the request. Always
     one blank row between the prompt input and the suggestion.
   - STALE: when the user edits the prompt input after an answer, the suggestions are stale (shown dimmer still)
     and cannot be accepted until Enter asks again.
5. Messages: a risky-command warning (rm -rf and the like), errors (429 usage limit), short notices. Each one uses
   colour AND a shape or word, so it still reads without colour. A risky answer is coloured in the theme's
   warning colour (as the shell colours it after Enter), plus its shape.
   - With only one backend, model or role, ⌃B, ⌃T or ⌃R shows a short notice ("only one model; add more in
     omp's enabledModels") instead of doing nothing.
6. The footer: a row at the bottom showing the keys that work RIGHT NOW. It changes with the state (typing,
   thinking, an answer, a stale answer, the autocomplete list open, "Esc again to exit"), and never offers a key
   that would do nothing. The live stats (tokens, cost, seconds) may sit on its right. It stays in the same place
   relative to the rows above it on every screen.
7. The summary: when toma ends, its rows disappear and one line stays in the scrollback: the request and what it
   cost (model:role, tokens, USD cost, seconds), or that it was cancelled.
8. Settings cue: toma draws at once when opened, while its settings (which model, which role) load in the
   background, first from a cache, then refreshed. A small cue tells "loading", "from cache" and "ready" apart,
   and the model and role fill in (or change) when they arrive. It must be quiet: it shows for a fraction of a
   second most of the time.

=== WHAT COMES LATER (leave room; no screens for these) ===
- An explanation of the answer, in Markdown, and a preview of what the command would do, under the answer.
- Syntax highlighting of the answer (still dimmed, still a proposal).
- Pickers for model and role, and a history search, as inline lists like the autocomplete list.
- Other backends that may not report tokens or cost: the stats must still look right with a value missing.
- bash and fish, with other prompts than Powerlevel10k: nothing may depend on the prompt's look.

=== THE KEYS (settled) ===
⌃X⌃X        start toma (from the shell)
⌥Enter      add a line to the prompt input
Enter       list open: pick the item · else, with content in the prompt input: ask
⌃Enter (⌃J) accept the shown suggestion: it lands on the shell prompt and is NOT run (not while stale)
Tab ⇧Tab    list open: pick the item · else next / previous suggestion, when there are any
⌃B ⌃T ⌃R    next backend / model / role, when there is more than one
⌃O          expand or collapse thinking, when it is shown
↑ ↓         list open: move in it (also ⌃N ⌃P) · else move between lines · ↑ on the first line: previous
            request from history
→ End       at the very end of the prompt input: accept the history hint · else move the cursor
Esc         model working: stop it · else close the list · else hide the alert · else, with content in the
            prompt input: "Esc again to exit" in the footer · else exit
⌃C          model working: stop it · else exit at once
⌃A ⌃E ⌃U ⌃K ⌃W ⌥⌫ ⌥B ⌥F   edit the prompt input, as in the shell (⌃U ⌃K act on the current line)
Pasting inserts text, newlines included, and never asks. A key that would do nothing is not offered.

=== THE TWELVE SCREENS (exact content; the same for every concept) ===
S1  First entry. The prompt input is empty, with a short placeholder as ghost text: "describe a command in plain
    English". Backend omp, model github-copilot/mai-code-1.1-flash, role smol; ONLY ONE backend, ONE model and
    ONE role are available, so there is no cycling affordance and the footer offers no ⌃B ⌃T ⌃R. The settings
    came from the cache and are still refreshing: show the settings cue.
S2  A three-line request, typed with ⌥Enter, the cursor at the end of the last line; "@config/" is a picked
    file reference (a highlighted token) and "`.git`" is Markdown code:
      show the 5 biggest files under @config/
      skip anything inside `.git` or node_modules
      print the size before the path
    3 backends, 6 models and 3 roles are available (show that they can cycle).
S3  Autocomplete open. The request so far is "show the 5 biggest files under @con", the cursor after "@con".
    The list under it shows three matches, the first selected: "@config/", "@config/zsh/", "@containers/".
    Also show a history hint on a second line of the prompt input, as ghost text: the user typed
    "list the largest" and the ghost text completes it with " files in this repo".
S4  Thinking, collapsed: 1.2s, 380 tokens. Reasoning (collapsed form of it):
    "the user wants the largest files under config, so du over find, then sort -hr and keep five"
S5  Thinking, expanded with ⌃O, same moment, reasoning lines:
    "The user wants the five largest files under config, with human-readable sizes."
    "du -sh on each entry gives human sizes; sort -hr orders them largest first."
    "They also want .git and node_modules skipped, so fd is simpler than find here."
    "Keep five with head -5; the size column comes first by default."
S6  The answer, suggestion 1 of 3, single line:  du -sh config/* | sort -hr | head -5
    Request: "show the 5 biggest files under config, human sizes".
    Backend omp, model google-antigravity/gemini-3.8-flash, role default; 3 backends, 6 models, 3 roles available.
S7  Suggestion 2 of 3, a multi-line script (show it exactly as these four lines):
      for f in config/*/; do
        printf '%s\t%s\n' "$(du -sh "$f" | cut -f1)" "$f"
      done |
        sort -hr | head -5
S8  Risky suggestion, 1 of 1, for the request "clean the build output": rm -rf build
S9  Error, for the same request as S6: "429 usage limit", no answer.
S10 Stale: on S6, the user edited the prompt input, adding " excluding .git" at its end. Suggestion 1 of 3 is
    stale; the footer offers Enter to ask again, and no ⌃Enter.
S11 The scrollback after it ends: two summary lines stacked, as they would appear after two separate uses.
    First, accepted: request "show the 5 biggest files under config, human sizes", model:role
    "github-copilot/mai-code-1.1-flash:smol", stats "1224 tok · $0.0001 · 1.6s". Together they are longer than
    90 cells: show how your design wraps or shortens them.
    Then, cancelled: request "clean the build output", cancelled.
    Below them, the normal p10k prompt with "du -sh config/* | sort -hr | head -5" typed on the ❯ line.
S12 Esc pressed once on S10 (the prompt input has content): the footer says "Esc again to exit".

=== COLOURS ===
Colours follow the user's terminal theme; here Catppuccin Mocha. Never invent colours outside it:
- Background #111116 (the window) · text: Soft Lavender #cdd6f4
- dim: Overlay Grey #585b70, for dim and secondary text (the shell's usual ghost-text colour)
- accent1: Blue #89b4fa · accent2: Pink #f5c2e7 · accent3: Teal #94e2d5
- warn: Yellow #f9e2af · error: Red #f38ba8 · ok: Green #a6e3a1
- band: a faint background derived from the background, for example #1e1e2a (a slightly lighter row).
In screens.json, use the role names (text, dim, accent1-3, warn, error, ok, band), never the hex values.

=== WHAT WORKED BEFORE (seeds, not limits) ===
- Model and role as small badges or boxes, with play on their shape, order and colour; a short model name such
  as "mai-flash-1.1".
- Reasoning as a padded, labelled block, without repeating anything shown elsewhere.
- A faint background band behind the answer, with a thin bar (▎) on its left.
- Generous spacing; every element clearly different from the others; margins that never mix elements.
- A layout where nothing moves when something else changes (a status line that stays put).
- A footer with the keys that work now and the live stats on its right (adopted for every concept).
```

## Runs

### Run 1 · Status line on top

```text
Design ONE concept for toma and build it as the twelve-screen prototype described above.

Follow this layout template:
1. A status line (backend, model, role, counter, small icons for collapsed messages), anchored to the RIGHT edge
   and growing leftwards. It never moves when other things change.
2. The prompt input, starting at the LEFT edge, with the whole width for itself, and its autocomplete list under
   it when open.
3. An optional message row (thinking, errors, notices) that can collapse into a small icon on the status line.
4. The suggestion, growing downwards.
5. The footer: the keys that work now, and the live stats.

Give the concept a name, one sentence on its idea, and its trade-off.
```

### Run 2 · Within the template, different from Run 1

```text
Design ONE more concept within the same template, and build its twelve screens. Make it clearly different from
Run 1 in at least three ways: the shape of the backend, model and role, how thinking is shown and expanded, how
the suggestion and its counter are presented, how "more than one" and "stale" are conveyed, or the use of
background bands.

Give it a name, one sentence on its idea, and its trade-off.
```

### Run 3 · Framed editor

```text
Design ONE more concept, different from Runs 1 and 2, and build its twelve screens. Its idea: the request is an
editor in a rounded frame of box-drawing characters (╭─╮ │ ╰─╯, or dashed ┄ ┆), like the input box of the AI
coding CLIs. The frame grows with the request's lines and contains the autocomplete list. The rest (status,
thinking, suggestion, footer) sits OUTSIDE the frame, unboxed.

Count the cost: a frame takes two rows and two columns, so spend the remaining rows carefully.

Give it a name, one sentence on its idea, and its trade-off.
```

### Run 4 · Framed whole

```text
Design ONE more concept, different from Runs 1-3, and build its twelve screens. Its idea: toma as one framed
block of box-drawing characters, holding the prompt input, thinking and the suggestion, with at most one inner
frame (for example around the reasoning). Backend, model and role sit in the frame's top edge
(╭─ toma ── omp · mai-flash-1.1 · smol ─╮), and the footer's keys and stats in its bottom edge, rather than on
rows of their own.

Every word in the frame must be real information from the elements above: no decorative status text.

Give it a name, one sentence on its idea, and its trade-off.
```

### Run 5 · Totally free

```text
Forget every layout so far. Design ONE concept that is entirely your own idea, different from Runs 1-4, and build
its twelve screens. The only constraints are the medium, the elements, the keys and the screens, all described
above. Everything else is yours: where things sit, how many rows, shapes, symbols, how state and progress are
shown.

Surprise us. Give it a name, one sentence on its idea, and its trade-off.
```

## Self-check before finishing a run

- **Grid:** every row fits 90 cells; the ❯ line is where toma starts; nothing is drawn above it.
- **S1 against S6:** S1 shows no cycling and offers no ⌃B ⌃T ⌃R; S6 shows that backends, models and roles can
  cycle, and the long model name fits.
- **S2 and S3:** the three-line request, the @config/ token, the autocomplete list and the history ghost text all
  fit, and the history hint cannot be mistaken for a suggestion.
- **S4 against S5:** the screens look like the same moment, collapsed and expanded, and S4 shows that it can
  expand.
- **S6 and S7:** the counter stays in the same place, and the multi-line answer does not break the layout.
- **S8, S9 without colour:** the warning and the error still read in grey.
- **S6 against S10, S12:** stale reads at a glance, and the footer changes with the state.
- **Stillness:** the status line and the footer sit in the same place on every screen.
