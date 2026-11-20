# D9 brief, round 3: Recommended, under every premise

Date: 2026-11-19 · Status: **open design round** · For design tools and agents.
Follows [`d9-brief-2.md`](d9-brief-2.md). Behaviour: [`../design.feature`](../design.feature).

## Why a third round

Round 2 (result: the "toma Design System" artifact) drew eleven concepts of the whole flow and recommended a mix of
three: **Recommended**. Every concept used the brief's data correctly, but the data was short. The request fit on one
row, every suggestion fit on one row, toma always opened with room below it, and the window was always 90 columns
wide. So the round never tested length, position or width, and every layout looked tidier than it will be. Rendered
with a 211-character request, Recommended cuts the request off at column 90: 123 characters are out of sight, the
cursor sticks to the last column, and the state word drops to a row of its own.

The round's other findings stand, because they do not depend on length: GHOST concepts fight zsh-autosuggestions and
Lig for the same cells; FULL is too heavy for a one-line need; Ghostty's free signals cost no rows; a `#` comment is
the safest scrollback record; a suggestion must not change colour when it cannot be accepted.

This round therefore draws **one** concept, Recommended, and plays it against every premise round 2 left out.

## GOAL

Unchanged from round 2. In the owner's words, toma is right when it is **beautiful**, **intuitive**, **easy**,
**fast**, works in the owner's environment (zsh and Ghostty), and achieves toma's purpose: **given a need at the
terminal, the user picks a suggestion and runs it, and afterwards the need has been met.**

Everything below that is not a safety limit is a means to this GOAL and is negotiable. A drawing that gives up an
earlier preference or decision says so ("breaks: …").

## Safety: never broken

- toma never runs a command: accepting only puts it on the zsh line, ready to edit.
- The whole command is visible before it can be accepted, even on the last rows of the screen.
- The scrollback above toma's own rows is never overwritten.
- Leaving without accepting, or a crash, puts the zsh line back as it was before ⌃X⌃X.
- Accepting without a valid reply gives the typed request back.
- Shell start runs nothing and shows nothing.
- New for this round, from the same rule as the second line: **the whole request is visible while it is being
  edited**, or the user can reach every part of it without leaving toma. Text that exists but cannot be seen counts as
  lost.

## Behaviour

[`docs/design.feature`](../design.feature) is the behaviour. Where this brief and the feature file differ, the feature
file wins. Do not change behaviour to fit a look; if the drawing needs a behaviour change, name it as a "breaks:" and
add it to the proposed scenarios (see Deliverables).

## The baseline: Recommended as decided

Start from the Recommended card in the "toma Design System" artifact. These decisions are the owner's and are not
reopened, only stress-tested; a drawing that cannot keep one under a premise below says so with "breaks:".

| Part           | Decision                                                                                                                                                                                                   |
| -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Seed           | Stays on its own row and column. The ⌃X⌃X widget clears the `❯` row in place (`\r\e[0J`, as today) and a one-cell mark, a reverse-video `t` in accent, takes the place of `❯`.                             |
| Model and role | Two pills in Powerlevel10k's top row, left of the clock, model first (as ⌃T comes before ⌃R). On ⌃T or ⌃R the changed pill flashes.                                                                        |
| Suggestion     | On the row under the request: counter, then the command in teal, wrapped with an indent at column 2. It looks the same whether or not it can be accepted.                                                  |
| Key row        | Stats on the left in `muted`, without the ask count (the owner has another plan for it); on the right, every key that works now, the hot ones with labels.                                                 |
| State word     | One word at the end of the request's row: WRITE, THINK (with spinner and seconds), PICK, ERROR, LEAVE?.                                                                                                    |
| Motion         | While an ask runs, a pink and mauve wave crosses the request; Ghostty's progress bar runs (OSC 9;4) and turns red on an error.                                                                             |
| Carriers       | Cursor colour (OSC 12) and tab title (OSC 2), restored on every exit.                                                                                                                                      |
| Expansions     | ⌃O opens the reasoning, or the error's full reason, in a rounded box between the suggestion and the key row.                                                                                               |
| Record         | Hash's two `#` comment lines in scrollback (`# <request>` and `# ✓ accepted · <model> · <role> · 3 asks · <tok> · <cost> · <time>`), which keep the ask count; `# ↳ from toma` after the accepted command. |

## The stories every drawing plays

### Story A: ordinary

Round 2's ten moments, unchanged ([`d9-brief-2.md`](d9-brief-2.md), "The story every concept plays"). It is the
regression check: nothing drawn for story B may make story A worse.

### Story B: long

The same ten moments and keys as story A, with long text. Captions in the owner's notation.

| #  | Moment             | Caption                                                                                                                                                                                                                                                                                                                                                                                                        |
| -- | ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | **Seed**           | zsh line, already wrapped over two rows at 90 columns: `show the 5 biggest files under config, human sizes - USING FD but only if installed via homebrew before 2025`; `⌃X⌃X ⇒ toma opens; QUESTION = the zsh line; ASK = null`; no stale copy of the first row stays on screen                                                                                                                                |
| 2  | **Write**          | the user appends `. Otherwise, use du from coreutils, skip anything under config/nvim/lazy and config/zsh/plugins, and print sizes with one decimal` (the request is now about 250 characters, three rows); nothing is sent; the cursor and every character stay visible                                                                                                                                       |
| 3  | **Ask and think**  | `⏎ ⇒ ASK = 1; thinking` · elapsed time, the reasoning arriving (long: 12 rows if shown whole), `⌃O` expands it and collapses it                                                                                                                                                                                                                                                                                |
| 4  | **Reply**          | `SUGGESTION: {ask:1, [1/5] "if brew list fd >/dev/null 2>&1 && [ \"$(brew info --json=v2 fd \| jq -r '.formulae[0].installed[0].time')\" -lt 1735689600 ]; then fd -t f . config -E nvim/lazy -E zsh/plugins -X du -h \| sort -hr \| head -n 5; else find config -type f -not -path '*/nvim/lazy/*' -not -path '*/zsh/plugins/*' -exec du -h {} + \| sort -hr \| head -n 5; fi"}; VALID() ⇒ TRUE` (three rows) |
| 5  | **Browse**         | `⇥ ⇒ [2/5]` (one row) · `⇥ ⇒ [3/5]` (two rows) · `⇧⇥ ⇒ [2/5]`; toma's area shrinks and grows with each; no ask is sent                                                                                                                                                                                                                                                                                         |
| 6  | **Switch**         | `⌃T ⇒ model: opencode-zen/deepseek-v4-pro` (the longest name); role kept; no ask is sent; the reply stays                                                                                                                                                                                                                                                                                                      |
| 7  | **Refine**         | the user moves the cursor into the middle of row 2 and inserts `, newest first if two are equal`; `⏎ ⇒ ASK = 2` refines `[2/5]`; `SUGGESTION.ask = 1` stays on screen while it works                                                                                                                                                                                                                           |
| 8  | **Error**          | `ERROR: 429 usage limit; VALID() ⇒ FALSE`; the full reason on demand (five lines, one longer than the window); the last reply still shown; `⏎ ⇒ ASK = 3` retries                                                                                                                                                                                                                                               |
| 9  | **Accept and run** | `SUGGESTION: {ask:3, [1/4] <a three-row command>}` · `⌃⏎ ⇒ zsh line = that command`, wrapped as zsh wraps it; scrollback keeps the record of the whole request; the user presses ⏎ in zsh; **NEED met**                                                                                                                                                                                                        |
| 10 | **Leave**          | from moment 4 instead: `Esc` · `Esc` (within about 2 s) `⇒ zsh line = the two-row seed of moment 1`, wrapped as before; scrollback records the cancel and its stats                                                                                                                                                                                                                                            |

### Side moments

Each is a short scene, one to four frames, starting from story A unless it says otherwise. They come from the
behaviour file or from the canvas; none was drawn in round 2.

| #   | Side moment              | What must be seen                                                                                                                                                           |
| --- | ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| S1  | **Last rows**            | toma opens with the prompt on the last two rows of a full screen; story B's moments 3 to 5 make it grow; the screen scrolls up and nothing above toma's rows is overwritten |
| S2  | **Narrow**               | story A's moments 4, 7 and 8, and story B's moment 4, at 60 columns                                                                                                         |
| S3  | **Resize**               | the window goes from 90 to 60 columns while story B's reply is shown, then back                                                                                             |
| S4  | **Paste with newlines**  | a three-line request pasted at once; real newlines and wrapped rows are told apart                                                                                          |
| S5  | **Very long paste**      | about 1,000 characters pasted; where the request's area stops growing and how the rest stays reachable                                                                      |
| S6  | **Wide characters**      | the request holds `日本語のファイル` and `📁`, two cells each; wrapping and the cursor stay right                                                                           |
| S7  | **Long path**            | the prompt's top row reads `~/Work/toma/crates/toma-core/src/session main` with a p10k status segment; there is no room left for the pills                                  |
| S8  | **Risky**                | the reply is `rm -rf build`: marked before accept, still recognisable on the zsh line after accept                                                                          |
| S9  | **Fallback**             | an ask starts with `github-copilot/mai-code-1.1-flash`; omp falls back to `opencode-zen/deepseek-v4-flash`; the user can tell which one is answering                        |
| S10 | **Role, and only one**   | `⌃R ⇒ role: default`; then a setup with one model, where `⌃T` does nothing and the user is in no doubt why                                                                  |
| S11 | **Open on empty**        | ⌃X⌃X on an empty zsh line; then the model and role shown while omp's settings are still loading, and once they are confirmed                                                |
| S12 | **Open with a problem**  | `omp not found`; then a broken config                                                                                                                                       |
| S13 | **Other failures**       | `timed out` after 30 s; `no command returned`                                                                                                                               |
| S14 | **Unknown stats**        | the backend reports no cost: shown as unknown, never as zero, on the key row and in the record                                                                              |
| S15 | **Request back**         | `⌃⏎` with no valid reply: toma closes and the zsh line holds the request as typed                                                                                           |
| S16 | **Esc expires**          | the second Esc is asked for, and about 2 s pass without one: LEAVE? goes away                                                                                               |
| S17 | **Input aids** (planned) | `@` opens a list of files while the request spans two rows; a history hint at the end of the request                                                                        |
| S18 | **Crash**                | toma crashes during story B's moment 3: the terminal works and the zsh line holds the seed of moment 1                                                                      |

## Questions this round must answer

Round 2 left these open. Answer each with a drawing, not a sentence.

1. **The long request.** How it wraps (indent, rows), where its area stops growing, and whether it folds to one row
   while toma thinks and while the user picks (folding while writing is out: see Safety). Round 2's sketches, to start
   from or reject: wrap with an indent; wrap up to a cap, then scroll with a "more rows" hint; wrap while writing and
   fold while picking; scroll sideways on one row (fish, readline); become a framed editor box past two rows.
2. **The wrapped seed.** What the ⌃X⌃X widget must do so that a seed wrapped over several rows is replaced in place,
   with no stale copy left on screen.
3. **Wrapped rows versus newlines** in the request, and in a multi-line suggestion (planned).
4. **The state word** when the request's last row has no room for it.
5. **The pills** when the prompt's top row has no room: where they go, and whether the top row is used at all.
6. **The long suggestion**: wrapping, the counter, how the area follows ⇥ between alternatives of different heights.
7. **The long reasoning and error boxes**: their cap and how the rest is reached.
8. **The record of a long request**: wrapped into several `#` lines, capped, or cut, and what is left in scrollback by
   the painted top row.
9. **60 columns**: what drops first on every row, in which order.

## The canvas

- **Frame:** the Ghostty window of [`terminal.html`](terminal.html) (picture: [`terminal.png`](terminal.png)), one
  monospace font, under the owner's two-line Powerlevel10k prompt. Draw at **90 columns**, and at **60 columns** where
  the stories say so. Rows are free: draw the screen as tall as the scene needs, and say how many rows toma takes at
  each moment.
- **Environment:** the owner's only: Ghostty 1.4, zsh 5.9, Powerlevel10k, Lig. tmux and other terminals are not goals.
- **Colours:** as round 2 and the "toma Design System" tokens: follow the terminal's theme (Catppuccin Mocha), named by
  role (`text`, `muted`, `dim`, `accent`, `blue`, `pink`, `teal`, `warn`, `error`, `ok`). `dim` is 3.9:1 on the ground:
  decoration and repeats only, never text the user must read.
- **What the terminal can carry:** round 2's table ([`d9-brief-2.md`](d9-brief-2.md), "The canvas") still holds.

## What the round delivers

1. **Recommended, revised**, playing story A, story B and every side moment, drawn and animated where anything moves,
   each frame captioned as above. Add the revision to the "toma Design System" artifact as its own card, beside the
   round 2 Recommended card, not over it.
2. **An answer to each of the nine questions**, as drawings, with the rule it implies ("the request wraps at column 2
   and stops growing at 4 rows; past that …").
3. **Breaks:** every decision from the baseline, and every earlier preference, it gives up, and why.
4. **Fallbacks:** where Recommended's answer runs out (S5's 1,000-character paste, say), the round 2 concept part it
   borrows, named (E's editor box, Stack's list, Panel's preview), and the trigger that switches to it.
5. **Cost**, at 90 and at 60 columns: rows at each moment, time, attention.
6. **Feasibility notes:** for each part, whether today's architecture can draw it (ratatui inline viewport, the zsh hook
   in [`crates/toma/src/shell/zsh.zsh`](../../crates/toma/src/shell/zsh.zsh)) or what must change.
7. **Proposed scenarios** for [`docs/design.feature`](../design.feature), in Gherkin, for every behaviour the drawings
   rely on that the feature file does not yet say (the new safety line above, the long request, the wrapped seed).
   Proposed only: do not edit the feature file.
8. **A recommendation:** build it, revise it again, or stop, with reasoning against the GOAL.

## How to work

- Draw story B and the side moments before changing anything in the baseline; then change only what a premise forces,
  and tag it.
- Draw, don't describe; animate what moves; caption every step.
- You may read [`d9-brief-2.md`](d9-brief-2.md), the round 2 artifact and its source under `tmp/design/round-2/`.
  You may read code only to check what is possible, never to copy how toma looks today.
- Write only under `tmp/design/round-3/` (gitignored) and to the "toma Design System" artifact. Change no source, docs
  or config.
