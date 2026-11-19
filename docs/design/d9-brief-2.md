# D9 brief, round 2: toma's main flow, in 11 concepts

Date: 2026-11-19 · Status: **open design round** · For design tools (Claude Design, Stitch) and agents.
Replaces [`d9-brief.md`](d9-brief.md) for this round. Behaviour: [`../design.feature`](../design.feature).

## Why a second round

The first round ([`d9-brief.md`](d9-brief.md), result: the "toma D9 concepts" artifact) drew eight good-looking
ideas around the wrong story. Its seven moments were mostly edge cases: a risky command (`rm -rf build`), switching
with only one model, a stale reply and an error. No concept showed what toma is for: toma opening on the text
already on the zsh line, browsing the alternatives, refining one, accepting it and running it. This round fixes the
story first and then asks for concepts of the **whole** flow.

## GOAL

In the owner's words, toma is right when it is:

- **beautiful**,
- **intuitive**,
- **easy**,
- **fast**,
- working in the owner's environment (zsh and Ghostty),
- and it achieves toma's purpose: **given a need at the terminal, the user picks a suggestion and runs it, and
  afterwards the need has been met.**

Everything below that is not a safety limit is a means to this GOAL and is negotiable. A concept that breaks an
earlier preference says so ("breaks: small footprint").

## Safety: never broken

- toma never runs a command: accepting only puts it on the zsh line, ready to edit.
- The whole command is visible before it can be accepted, even on the last rows of the screen.
- The scrollback above toma's own rows is never overwritten.
- Leaving without accepting, or a crash, puts the zsh line back as it was before ⌃X⌃X.
- Accepting without a valid reply gives the typed request back.
- Shell start runs nothing and shows nothing.

## Behaviour

[`docs/design.feature`](../design.feature) is the behaviour for this round. It says what the user must be able to
see, tell or do in each state, never how, and it holds the keymap in one table. Read it whole. Where this brief and
the feature file differ, the feature file wins. Do not change behaviour to fit a look; if a concept needs a
behaviour change, name it as a "breaks:".

## The story every concept plays

The same ten moments, in this order, captioned in the owner's notation. The request is deliberately ordinary:
nothing in it is risky, so the main flow carries the weight. The only side moment is an error.

| #  | Moment                       | Caption                                                                                                                                                                                                                                                     |
| -- | ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | **Seed**                     | zsh line: `show the 5 biggest files under config`; `⌃X⌃X ⇒ toma opens; QUESTION = the zsh line; ASK = null`                                                                                                                                                 |
| 2  | **Write**                    | the user appends `, human sizes`; nothing is sent                                                                                                                                                                                                           |
| 3  | **Ask and think**            | `⏎ ⇒ ASK = 1; thinking` · elapsed time, the reasoning arriving, `⌃O` expands it and collapses it                                                                                                                                                            |
| 4  | **Reply**                    | `SUGGESTION: {ask:1, [1/5] "du -sh config/* \| sort -hr \| head -n 5"}; VALID() ⇒ TRUE`                                                                                                                                                                     |
| 5  | **Browse**                   | `⇥ ⇒ [2/5]` · `⇥ ⇒ [3/5]` · `⇧⇥ ⇒ [2/5]`; no ask is sent                                                                                                                                                                                                    |
| 6  | **Switch**                   | `⌃T ⇒ model: google-antigravity/gemini-3.8-flash`; role kept; no ask is sent; the reply stays                                                                                                                                                               |
| 7  | **Refine**                   | the user appends ` - USING FD`; `⏎ ⇒ ASK = 2` refines `[2/5]`; `SUGGESTION.ask = 1` stays on screen while it works                                                                                                                                          |
| 8  | **Error** (side moment)      | `ERROR: 429 usage limit; VALID() ⇒ FALSE`; the full reason on demand; the last reply still shown; `⏎ ⇒ ASK = 3` retries                                                                                                                                     |
| 9  | **Accept and run**           | `SUGGESTION: {ask:3, [1/4] "fd -t f . config -X du -h \| sort -hr \| head -n 5"}` · `⌃⏎ ⇒ zsh line = that command`; scrollback keeps the record (request, accepted, model and role, tokens, cost, seconds, 3 asks); the user presses ⏎ in zsh; **NEED met** |
| 10 | **Leave** (alternate ending) | from moment 4 instead: `Esc` · `Esc` (within about 2 s) `⇒ zsh line = "show the 5 biggest files under config"`; scrollback records the cancel and its stats                                                                                                 |

Every concept shows, at every moment: which model and role are in use; which keys work right now; the live stats.
How, where and when is the concept's to decide.

## The eleven concepts

Five families, by how much of the screen toma takes. Each concept **starts from one reference tool** no other
concept uses; it may borrow from any family after that. The reference is a starting point, not a template: say
what the concept takes from it and what it changes.

| #  | Family | Size                                      | Starts from                                                                                                                                                                          | What the reference does                                                                              |
| -- | ------ | ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------- |
| 1  | GHOST  | 0 rows: inside the zsh line               | [zsh-autosuggestions](https://github.com/zsh-users/zsh-autosuggestions) / [zsh-ai-cmd](https://github.com/kylesnowschwartz/zsh-ai-cmd)                                               | grey text after the cursor (`POSTDISPLAY`); a key takes it                                           |
| 2  | GHOST  | 0 rows                                    | [ghst](https://github.com/insprd/ghst) / [Lacy Shell](https://lacy.sh/)                                                                                                              | no mode: the user types the need on the zsh line itself and the answer appears in place              |
| 3  | GHOST  | 0 rows                                    | [smart-suggestion](https://github.com/yetone/smart-suggestion)                                                                                                                       | predicts the next command from context before anything is asked                                      |
| 4  | SHORT  | 1–3 rows under the prompt                 | [gum](https://github.com/charmbracelet/gum)                                                                                                                                          | styled `input`, `spin` and `choose`, one or two rows each                                            |
| 5  | SHORT  | 1–3 rows                                  | [zsh-ai](https://github.com/drshajul/zsh-ai)                                                                                                                                         | the request is a zsh comment (`# need`) that turns into the command                                  |
| 6  | SHORT  | 1–3 rows                                  | [zsh-ai-prompt](https://github.com/hex/zsh-ai-prompt)                                                                                                                                | a key switches the prompt into an AI mode; the command lands in the buffer (closest to today's toma) |
| 7  | FLOAT  | a box at the cursor, not full width       | Lig (the owner's completion popup)                                                                                                                                                   | an IDE-style popup at the cursor, opened and closed by the shell                                     |
| 8  | FLOAT  | a box at the cursor                       | [fzf-tab](https://github.com/Aloxaf/fzf-tab)                                                                                                                                         | a floating list: every alternative at once                                                           |
| 9  | FLOAT  | a box at the cursor                       | Fig / Amazon Q-style completion popups                                                                                                                                               | each item with a short description beside it                                                         |
| 10 | MID    | an inline panel, several rows, full width | [fzf `--height`](https://github.com/junegunn/fzf), [atuin `inline_height`](https://docs.atuin.sh/main/reference/search/), [television](https://github.com/alexpasmantier/television) | a framed panel under the prompt: list, preview, key bar                                              |
| 11 | FULL   | the whole window, restored on exit        | [posting](https://github.com/darrenburns/posting), Claude Code, [ralph-tui](https://github.com/subsy/ralph-tui)                                                                      | panels, a command palette, a status line and a log                                                   |

Aim for a modern, beautiful and rich result in every family: rich means the GOAL's "beautiful, intuitive", never
more rows for their own sake.

## What each concept delivers

1. **Name and one sentence.**
2. **The ten moments, drawn and animated** where anything moves, on the canvas below, each captioned as above.
3. **Pros and cons**, judged against the GOAL in plain words.
4. **Cost:** rows, time, attention.
5. **Breaks:** every earlier preference it gives up.
6. **A small logo** (see Logos), and whether the concept uses it in toma's UI, with why.
7. **Recommendation and reasoning:** keep, mix (with what), or drop.

## What the round delivers

- The eleven concepts, side by side, playing the same ten moments.
- One **overall recommendation** with its reasoning: one concept, or a named mix of parts of several, judged
  against the GOAL.

## The canvas

- **Frame:** draw inside the Ghostty window of [`terminal.html`](terminal.html) (picture:
  [`terminal.png`](terminal.png)): 90 columns of one monospace font, under the owner's two-line Powerlevel10k
  prompt. Say what changes when narrower. Rows are free: use as many as the idea needs, and say how many.
- **Environment:** the owner's only: Ghostty 1.4, zsh 5.9, Powerlevel10k, Lig. tmux and other terminals are not
  goals.
- **Colours:** follow the terminal's theme; name colours by role (text, dim, accent, warn, error, ok). The owner's
  theme is Catppuccin Mocha (background `#111116` in the window, text `#cdd6f4`, dim `#6c7086`, blue `#89b4fa`, pink
  `#f5c2e7`, teal `#94e2d5`, mauve `#cba6f7`, yellow `#f9e2af`, red `#f38ba8`, green `#a6e3a1`).
- **What the terminal can carry** (checked in the owner's setup on 2026-11-18):

| Carrier               | What it can do                                                                                                         | In this setup                |
| --------------------- | ---------------------------------------------------------------------------------------------------------------------- | ---------------------------- |
| toma's own cells      | Overlays, balloons, toasts, fades (a colour stepped each frame, true colour), motion; every cell redrawn each frame    | yes, within toma's own rows  |
| Free cells            | 40+ empty cells right of the command; blank rows                                                                       | yes                          |
| Text style            | Undercurl and coloured underlines, bold, italic, reverse, strikethrough, tinted backgrounds                            | yes                          |
| Cursor                | Colour (OSC 12), shape and blink (DECSCUSR); restored on every exit                                                    | yes                          |
| Tab title             | OSC 2, restored on exit                                                                                                | yes                          |
| Progress state        | OSC 9;4: busy, error, paused, cleared                                                                                  | yes                          |
| Hyperlink             | OSC 8: short text that opens a file or URL on ⌘-click                                                                  | yes                          |
| Desktop notification  | OSC 9 / OSC 777                                                                                                        | yes                          |
| Bell                  | BEL                                                                                                                    | no: off in the owner's setup |
| zsh line after accept | `region_highlight` (colour, bold, underline) and `POSTDISPLAY` (grey text after the command), cleared on the next edit | yes; no undercurl in zsh 5.9 |
| Scrollback            | The record toma leaves after it closes                                                                                 | yes                          |
| Alternate screen      | The whole window, with the prompt and scrollback restored on exit                                                      | yes                          |
| The model             | The prompt can ask for a short reason per alternative, or a risk tag                                                   | a prompt change              |
| Time                  | Before asking, while waiting, at accept, after exit                                                                    | yes                          |

## Logos

Each concept proposes a small mark for toma ("toma aí — your command"), in the spirit of the marks of similar
terminal tools: simple, one or two colours, recognisable at a glance. It must:

- read in **1–2 terminal cells** (a glyph or two, coloured by role) and also as a small **SVG** for the README;
- follow the theme: no fixed colours that clash with the terminal;
- say whether and where the concept shows it (the request line, a frame title, the scrollback record, nowhere).

## How to work

- Ideas first: draw every concept before judging any.
- Draw, don't describe; animate what moves; caption every step.
- Tag rule breaks instead of filtering ideas out.
- Write only under `tmp/design/round-2/` (gitignored). Change no source, docs or config.
