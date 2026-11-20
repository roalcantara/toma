# D9 design brief: how toma looks

Date: 2026-11-18 (rewritten the same day) · Status: **open design round** · For design tools (Stitch, Claude
Design) and agents. **For this round it wins over `DESIGN.md`, `CONTEXT.md` and `PRODUCT.md`**, which describe
today's build. Source copy: the dots repo, `docs/superpowers/specs/2026-11-18-toma-d9-brief.md`.

> **Why this was rewritten.** The first version piled up principles, a fixed layout template, a list of design
> dimensions, three rounds of rules and fixed screens. Every proposal built on it, ours and the external tools',
> came out as the same few arrangements, and the owner rejected them as unclear, not pretty, or not new. This
> version keeps only what is truly settled and opens everything else.

## GOAL: the only hard limit

> A consistent, good, simple and beautiful UI/UX that wastes neither screen space nor the user's time.

Everything else is a means to the GOAL and is **negotiable**: rows, overlays, motion, alignment, where anything
sits, what it says. A proposal that breaks an earlier preference just names it ("breaks: no overlays").

## Safety: never broken

- Never run model output: accepting only puts the command on the user's zsh line.
- Never lose the user's typed text, on any exit path.
- Start no process at shell start.
- Nothing that would run may be hidden before accept: the whole command is visible.

## The product, in short

toma is a zsh companion (Rust, ratatui). At the prompt the user presses ⌃X⌃X, types a request in plain English,
toma asks an AI model (through omp), and shows a suggested shell command, one of up to N alternatives. Today it
draws inline under the prompt in about five rows: status (backend · model · role), the prompt input, the
suggestion, and a footer of keys and stats (tokens, cost, seconds). That is today's build, not a template.

**Target environment:** the owner's setup only (Ghostty 1.4, zsh 5.9, Powerlevel10k, Lig). tmux and other
terminals are not goals until toma is ready and useful.

## Settled behaviour (how it works, not how it looks)

- **Validity:** every Enter starts a new ask with a number `ASK`; a reply records the ask it answers.
  `VALID() = ASK != null && ERROR == null && SUGGESTION.ask == ASK`. There is no stale state to show.
- **The last reply stays on screen** while the user edits, while a new ask thinks, and after an error.
- **A suggestion never looks like something the user typed** (the request or a command), and its look never
  signals validity: valid or not, it looks the same. Today it is dimmed; that is one answer, not the rule.
- **⌃Enter:** if `VALID()`, the shell line gets the shown command; otherwise it gets the request back. toma
  offers ⌃⏎ only when it would work.
- **Tab / ⇧Tab only browse** the N alternatives of one reply (one call returns all N, best first); never an ask.
- **One backend today.** omp already falls back between models, so an error on screen means every model was tried.
  Cross-backend fallback is future work.
- **Switching backend, model and role:** with more than one choice, the user can switch at will; with one choice
  there is nothing to switch, and switching need not exist. A hotkey with feedback (a notice, toast or alert) is
  one answer. Each proposal brings one consistent answer for all three (backend switching arrives with a second
  backend).
- **What the footer is for:** showing the keys that work right now and the live stats (tokens, cost, seconds).
  Today's footer is one answer and is optional; each proposal finds its own way to meet that need, different from
  the others. A second Esc with text in the prompt input is confirmed before exit.
- **Keys:** (⌃X⌃X start, Enter ask, ⌥Enter new line, ⌃Enter accept, Tab browse, ⌃T model, ⌃R role,
  ⌃O thinking, Esc stop / close / exit, ⌃C stop or exit).
- **Colours follow the user's theme** (the owner's wish): the terminal's own palette and shades derived from it,
  never fixed hex values in toma's code.
- **Multi-line:** the prompt input will grow to several lines, with autocomplete (`@file`, `/skill`, `#command`),
  a history hint and Markdown; a suggestion may be several lines and keeps its newlines on the zsh line.

## Open: the whole point of the round

How toma shows, where, when and for how long:

1. a **risky** command (`rm -rf build`);
2. an **error** (`429 usage limit`);
3. **thinking** (reasoning streaming while the model works; ⌃O expands it);
4. **switching** backend, model or role, including when there is only one choice;
5. what the **footer** is for: the keys that work now and the live stats;

and all of today's parts (status, prompt input, suggestion, footer, scrollback line) are open: keep, change,
merge or drop them.

## The canvas: all allowed, all expected

Every item below was checked in the owner's setup on 2026-11-18, through Lig
(`tmp/design/message-placement/lig-check.txt`).

| Carrier               | What it can do                                                                                                              | In this setup                |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| toma's own cells      | Overlays, balloons, toasts, fades (a colour stepped each frame, true colour), motion; ratatui redraws every cell each frame | yes, within toma's own rows  |
| Free cells            | 40+ empty cells right of the command; blank rows                                                                            | yes                          |
| Text style            | Undercurl and coloured underlines, bold, italic, reverse, strikethrough, tinted backgrounds                                 | yes                          |
| Cursor                | Colour (OSC 12), shape and blink (DECSCUSR); restored on every exit                                                         | yes                          |
| Tab title             | OSC 2, restored on exit                                                                                                     | yes                          |
| Progress state        | OSC 9;4: busy, error (red), paused, cleared                                                                                 | yes                          |
| Hyperlink             | OSC 8: short text that opens a file or URL on ⌘-click                                                                       | yes                          |
| Desktop notification  | OSC 9 / OSC 777                                                                                                             | yes                          |
| Bell                  | BEL                                                                                                                         | no: off in the owner's setup |
| zsh line after accept | `region_highlight` (colour, bold, underline) and `POSTDISPLAY` (grey text after the command), cleared on the next edit      | yes; no undercurl in zsh 5.9 |
| Scrollback            | The line toma leaves after it closes                                                                                        | yes                          |
| The model             | The prompt can ask for the safest command first, a short reason, a risk tag                                                 | a prompt change              |
| Time                  | Before asking, while waiting, at accept, after exit, while the user is in another app                                       | yes                          |

Size: toma takes as many rows as an idea needs, from one row up to the whole window, and may grow and shrink.
Proposals should try different sizes: not all of them full-window. The one true limit: never draw over the
scrollback above toma's rows, because that would overwrite the user's history.

## Examples of the range (not a menu)

From a 2026-11-18 sketch (`.superpowers/brainstorm/47094-1795025635/content/ideas.html`, animated).
They show how wide the space is. Go beyond them, combine them, invent new ones.

- **Risky:** red undercurl under only `rm -rf`; the warning moves onto the zsh line after accept; the safest
  command first, the risky one a Tab away; a balloon in the free cells; words that fade into `▲`; a heat wash on
  the row; a red cursor; "3,410 files · 1.2 GB" read from disk; accept asks twice; `▲` kept in the scrollback line.
- **Error:** `✗ 429` as a link to the full text; a toast that decays to `✗ 429`; a red tab bar; a red cursor; a red
  undercurl on the request; a balloon at the model that fades to `✗`; the cancel line keeps the reason.
- **Thinking:** the answer types itself into place; a shimmer over the old reply; a scanner under the request; a
  breathing cursor; a busy tab; a reasoning ticker in the free cells; ⌃O drops a sheet over the rows.
- **Switching:** a toast that vanishes; the model name shakes or blinks; words beside it that fade; a balloon; make
  the feedback unnecessary (⌃T is not offered with one model).

## Owner feedback so far (seeds, not rules)

- **Liked:** model and role as small badges or boxes; a padded, labelled block for reasoning; a footer with the
  keys that work now and the live stats; rounded frames (beautiful, and a natural home for a multi-line editor);
  the "YES!" seeds above (warning on the zsh line, tab state, cursor state, marked words, safest first, error
  details on demand, the answer arriving as thinking, balloons, fades, toasts, notifications).

## How the round should run

1. Ideas first, rules later: no scoring before the owner has seen the ideas drawn.
2. Draw, don't describe: animated where things move, on the real character grid (90 columns as the example
   window; say what changes when narrower), in the owner's theme.
3. Tag rule breaks instead of filtering ideas out.
4. Converge with the owner, against the GOAL in plain words, into one consistent family.

## For design tools

- **Frame:** draw inside the Ghostty window of [`terminal.html`](terminal.html) (picture:
  [`terminal.png`](terminal.png)): 90 columns (the example width; say what changes when narrower) of one
  monospace font, under the owner's two-line p10k prompt. Rows are free: use as many as the idea needs, and say
  how many.
- **Medium:** everything is character cells. A cell has a glyph, a foreground, a background and text styles;
  overlays, motion and fades are redraws of cells over time. Terminal-level carriers (cursor, tab title, progress
  bar, notifications, links) and the zsh line after accept are drawn as they would appear in Ghostty.
- **Show:** risky, error, thinking, switching and the footer's need, each from the same starting moment, plus
  whatever else your idea changes. Animate what moves (an HTML prototype is ideal), and caption each step in the
  owner's style:
  `QUESTION: "delete the build folder"; SUGGESTION: {ask:1, "rm -rf build"}; risky ⇒ TRUE`.
- **For each idea:** a name, one sentence, what it costs (rows, time, attention), and the preferences it breaks.
- **Write only** under `tmp/design/` (gitignored). Change no source, docs or config.
- **Colours:** the owner's theme is Catppuccin Mocha (background `#111116` in the window, text `#cdd6f4`, dim
  `#6c7086`, accents blue `#89b4fa`, pink `#f5c2e7`, teal `#94e2d5`, mauve `#cba6f7`, yellow `#f9e2af`, red
  `#f38ba8`, green `#a6e3a1`). Name colours by role (text, dim, accent, warn, error, ok) so they can follow any
  theme.

## History

The first version of this brief (fixed screens, footer slots, a run-by-run review with rules) is in git history
before this rewrite. Earlier design runs live in `tmp/design/run-*`; they followed the old brief.
