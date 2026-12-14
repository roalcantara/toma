# Design

> **Settled design (D9, round 3), not yet built.** The code still draws the earlier layout (`⇒` request line, `❯`
> answer line). Behaviour is [`docs/design.feature`](docs/design.feature), which wins wherever the two differ; the
> decisions that brought the two together are listed at the end. The living reference is the
> [toma · Recommended Write](https://claude.ai/artifact/XgMiVWMYc8oJAm5BFJExiG) design system: it plays every moment
> below, with a Rulers overlay.

Exact frames, copy and styles for `toma`. Every frame is the owner's Ghostty window, 90 columns, under the two-line
Powerlevel10k prompt; frames start at the prompt's top row. The example request is two lines (the zsh line held a
newline) so the box has to wrap:

```text
show the 5 biggest files under config
regular files only, skip .git and node_modules; use fd if Homebrew installed it, otherwise fall back to find
```

## Backends

Two backends from the start, and `fm` is the default: Apple's on-device Foundation Model, free, private, offline and
present on every Mac with Apple Intelligence, so toma needs nothing installed. `omp` is optional, for its larger models,
roles and fallback chains. With `!fm` the model and role pills are hidden (one model, no roles); stats say `free`. fm is
asked with `fm respond --no-stream --greedy --schema <alternatives> -i <toma's prompt> -- <request>`, checked with
`fm license --status` and `fm models`, and its tokens counted with `fm count-tokens`. Its small model is a known v1
limit (often wrong for macOS in the spike, now and then destructive); its own colour and pill make it visible, and
improving it is backlog work. Private Cloud Compute only runs from Terminal.app, so it is out of reach in Ghostty. See
[ADR 0004](docs/adr/0004-fm-default-backend.md).

## Requirements

- zsh and Ghostty are requirements, not targets. The design relies on what Ghostty draws and reads: kitty graphics
  (the mark), the kitty keyboard protocol (`⌃⇧` chords, `⌃⏎`), OSC 2, 9;4 and 12.
- Not goals: tmux, other terminals and shells, `NO_COLOR`.

## Rulers and lanes

Every element sits on one of nine rulers: five columns set by the window's width `W` and four rows that follow the
request. The table gives the columns at 90 (`W` = 90).

| # | Ruler        | Where                       | What sits on it                                                                                                              |
| - | ------------ | --------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| 1 | Left margin  | column 0                    | the gutter: the mark, `↑n` while the box has scrolled, `⌃⏎` on the suggestion's row                                          |
| 2 | Text ruler   | column 2                    | where the input lane starts: the request panel's edge, the boxes, the key row; the text inside starts one cell in (column 3) |
| 3 | Text end     | after column 79 (`W` − 11)  | where the input lane ends; the pills and the outcome segment end here                                                        |
| 4 | Aside ruler  | column 82 (`W` − 8)         | the p10k clock's column: state word, stats, counter; never wider than the clock (8 cells)                                    |
| 5 | Right margin | after column 89 (`W` − 1)   | only the clock's column reaches it                                                                                           |
| 6 | Prompt top   | p10k's top row              | path on the left; `@model`, `#role` and `⌃⇧K` pills ending on ruler 3; clock                                                 |
| 7 | Request      | the seed's own row          | the request's first row: it never moves until the box scrolls                                                                |
| 8 | Suggestion   | under the request box       | the suggestion's first row, its counter in the aside                                                                         |
| 9 | Keys         | only while `⌃⇧K` shows them | an error's reason or `refining n/5` from ruler 2; the keys right-aligned on ruler 3                                          |

Three lanes: the gutter (0–1), the input lane (2–79) and the aside (82–89), with a two-cell alley between input and
aside, the gap p10k leaves before its clock. Rows stack with no blank between them. zsh's own rows (the line before
`⌃X⌃X` and after leaving) start at column 0 and wrap at the window edge, mid-word; at `⌃X⌃X` the first row stays put and the rows
below reflow onto rulers 2 and 3. Below 60 columns the aside folds into a status row under the suggestion
(shown whether the keys are or not) and the input lane takes the full width; below 40 columns toma says it needs 40
and still lets the user leave. On a resize toma lays out again from these rules and recreates its area at the cursor.

When everything does not fit the window, toma gives way in this order: the request box shrinks to its first row plus
`↑n`, then the reasoning or error box hides, then the key row folds. If the suggestion still cannot be shown whole,
`⌃⏎` accepts nothing and a toast says the window is too short.

## The frames

In these frames `t` stands for the mark, a picture (see Styles).

### 1 · Seed

The zsh line before `⌃X⌃X`, drawn by zsh.

```text
~/dots main                                                                       22:41:12
❯ show the 5 biggest files under config
regular files only, skip .git and node_modules; use fd if Homebrew installed it, otherwise
 fall back to find
```

### 2 · Write

`⌃X⌃X`: the mark replaces `❯`, the seed's rows become a four-row panel (columns 2–79, text one cell in), the pills fill
the top row. The user appends `, human sizes`; nothing is sent.

```text
~/dots main                         !omp    @mai-code-1.1-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                             WRITE
   regular files only, skip .git and node_modules; use fd if Homebrew installed
   it, otherwise fall back to find, human sizes
```

### 3 · Think

`⏎` asks. `THINK` and its dots are the only motion; the stats count up under it in `pink`; the reasoning's tail shows
under the box. `⌃⇧O` opens the whole reasoning in a box on the input lane.

```text
~/dots main                         !omp    @mai-code-1.1-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                           ⢿ THINK
   regular files only, skip .git and node_modules; use fd if Homebrew installed      … tok
   it, otherwise fall back to find, human sizes                                         $…
                                                                                      0.6s
   …ve largest files under config/, with human-readable sizes. du -h prints human
```

```text
~/dots main                         !omp    @mai-code-1.1-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                           ⢿ THINK
   regular files only, skip .git and node_modules; use fd if Homebrew installed      … tok
   it, otherwise fall back to find, human sizes                                         $…
                                                                                      0.9s
  ╭─ reasoning 0.9s ───────────────────────────────────────────────────────────╮
  │ The user wants the five largest files under config/, with human-readable   │
  │ sizes. du -h prints human sizes and sort -h understands them; -r puts      │
  ╰────────────────────────────────────────────────────────────────────────────╯
```

### 4 · Pick

The best alternative, whole and wrapped, in dim green on ruler 2; its counter in the aside. `⌃⏎` accepts.

```text
~/dots main                         !omp    @mai-code-1.1-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                              PICK
   regular files only, skip .git and node_modules; use fd if Homebrew installed    412 tok
   it, otherwise fall back to find, human sizes                                     $.0004
                                                                                      2.1s
⌃⏎ du -sh config/* | sort -hr | head -n 5                                              1/5
```

With `⌃⇧K` the pill lights and the key row appears:

```text
~/dots main                         !omp    @mai-code-1.1-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                              PICK
   regular files only, skip .git and node_modules; use fd if Homebrew installed    412 tok
   it, otherwise fall back to find, human sizes                                     $.0004
                                                                                      2.1s
⌃⏎ du -sh config/* | sort -hr | head -n 5                                              1/5
                                ⏎ ask  ⇥ next  ⇧⇥ prev  ⌃⇧O reasoning  Esc leave
```

### 5 · Browse

`⇥` and `⇧⇥` move through `2/5`, `3/5`, back; nothing is sent and the box does not move.

### 6 · Switch

`⌃@` moves to the next model: the `@` pill flashes on `accent` for about a second; the role and the reply stay. `⌃#`
does the same for the role.

```text
~/dots main                           !omp    @gemini-3.8-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                              PICK
   regular files only, skip .git and node_modules; use fd if Homebrew installed    412 tok
   it, otherwise fall back to find, human sizes                                     $.0004
                                                                                      2.1s
⌃⏎ find config -type f -exec du -h {} + | sort -hr | head -n 5                         2/5
```

### 7 · Refine

Editing turns `PICK` back to `WRITE`; `⏎` refines the shown alternative, which stays on screen while the ask runs.

```text
~/dots main                           !omp    @gemini-3.8-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                           ⢿ THINK
   regular files only, skip .git and node_modules; use fd if Homebrew installed      412+…
   it, otherwise fall back to find, human sizes - USING FD                        $.0004+…
                                                                                      2.4s
⌃⏎ find config -type f -exec du -h {} + | sort -hr | head -n 5                         2/5
```

### 8 · Error

`ERROR` in the aside, the short reason under the suggestion; the last reply stays but `⌃⏎` would give the request
back. `⌃⇧O` shows the full reason; `⏎` retries.

```text
~/dots main                           !omp    @gemini-3.8-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                           ✗ ERROR
   regular files only, skip .git and node_modules; use fd if Homebrew installed      412+?
   it, otherwise fall back to find, human sizes - USING FD                        $.0004+?
                                                                                      3.0s
⌃⏎ find config -type f -exec du -h {} + | sort -hr | head -n 5                         2/5
   ✗ 429 usage limit
```

```text
~/dots main                           !omp    @gemini-3.8-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                           ✗ ERROR
   regular files only, skip .git and node_modules; use fd if Homebrew installed      412+?
   it, otherwise fall back to find, human sizes - USING FD                        $.0004+?
                                                                                      3.0s
⌃⏎ find config -type f -exec du -h {} + | sort -hr | head -n 5                         2/5
  ╭─ 429 usage limit ──────────────────────────────────────────────────────────╮
  │ omp: every model in the fallback chain hit a usage cap                     │
  │ gemini-3.8-flash    429 Too Many Requests · retry after 4 s                │
  │ deepseek-v4-flash   429 quota exhausted for today                          │
  ╰────────────────────────────────────────────────────────────────────────────╯
```

### 9 · Accept

`⌃⏎` on a valid suggestion: toma clears its rows, prints the record, and the command waits on the zsh line. The prompt
segment says how it ended; with the transient prompt it goes when the next command runs.

```text
# show the 5 biggest files under config
# regular files only, skip .git and node_modules; use fd if Homebrew installed
# it, otherwise fall back to find, human sizes - USING FD
# !omp @gemini-3.8-flash #smol · 3 asks · 800+? tok · $0.0009+? · 4.7s
~/dots main                                                          t  accepted  22:41:12
❯ fd -t f . config -X du -h | sort -hr | head -n 5
```

### 10 · Leave

`Esc`, `Esc` within about 2 seconds (`LEAVE?` in the aside between them): the zsh line is back as it was.

```text
# show the 5 biggest files under config
# regular files only, skip .git and node_modules; use fd if Homebrew installed
# it, otherwise fall back to find, human sizes
# !omp @mai-code-1.1-flash #smol · 1 ask · 412 tok · $0.0004 · 2.1s
~/dots main                                                           t  aborted  22:41:12
❯ show the 5 biggest files under config
regular files only, skip .git and node_modules; use fd if Homebrew installed it, otherwise
 fall back to find
```

### 11 · Long request

Each `⌥⏎` adds a line: the box grows past four rows to eight, then scrolls with the cursor; `↑n` in the gutter counts
the rows above, and the mark stays on the first visible row. `⌃X⌃E` hands the request to `$EDITOR`. The box does not
shrink after an ask.

```text
~/dots main                         !omp    @mai-code-1.1-flash    #smol    ⌃⇧K   22:41:12
t  regular files only, skip .git and node_modules; use fd if Homebrew installed      WRITE
↑1 it, otherwise fall back to find, human sizes
   keep hidden files but never anything under .cache, .local/share or a
   node_modules folder at any depth
   print the size first, right-aligned, then the path relative to config
   if two files have the same size, sort them by path
   and if fd is missing, say so on stderr before falling back to find
   finally, show the total of those five sizes on a last line
```

### 12 · Error ending

The first `Esc` only hides the error (toma stays open, `WRITE` in the aside); `Esc` again asks to leave (`LEAVE?`); a
third `Esc`, or `⌃C` when no ask is running, closes toma. The last ask failed, so the ending is an error, whichever way toma
closes; the reason is kept once, in the record, in `error`.

```text
# show the 5 biggest files under config
# regular files only, skip .git and node_modules; use fd if Homebrew installed
# it, otherwise fall back to find, human sizes - USING FD
# 429 usage limit · !omp @gemini-3.8-flash #smol · 2 asks · 412+? tok · $0.0004+? · 3.0s
~/dots main                                                             t  error  22:41:12
❯ show the 5 biggest files under config
regular files only, skip .git and node_modules; use fd if Homebrew installed it, otherwise
 fall back to find
```

### 13 · Multi-line suggestion

A suggestion can hold real newlines, which go into `BUFFER` as they are. Each real line starts on ruler 2 with its own
indent; a row a long line wraps onto hangs two cells further in, so a wrap never looks like a newline. The suggestion is
always whole: no cap, no scrolling.

```text
~/dots main                         !omp    @mai-code-1.1-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                              PICK
   regular files only, skip .git and node_modules; use fd if Homebrew installed    412 tok
   it, otherwise fall back to find, human sizes                                     $.0004
                                                                                      2.1s
⌃⏎ if command -v fd >/dev/null; then                                                   1/3
     fd -t f -H -E .git -E node_modules . config -X du -h | sort -hr | head -n 5
   else
     find config -type f -not -path '*/.git/*' -not -path '*/node_modules/*'
       -exec du -h {} + | sort -hr | head -n 5
   fi
```

`⌃⏎` puts the same lines, newlines and indents included, on the zsh line; zsh draws them its own way.

```text
# show the 5 biggest files under config
# regular files only, skip .git and node_modules; use fd if Homebrew installed
# it, otherwise fall back to find, human sizes
# !omp @mai-code-1.1-flash #smol · 1 ask · 412 tok · $0.0004 · 2.1s
~/dots main                                                          t  accepted  22:41:12
❯ if command -v fd >/dev/null; then
  fd -t f -H -E .git -E node_modules . config -X du -h | sort -hr | head -n 5
else
  find config -type f -not -path '*/.git/*' -not -path '*/node_modules/*' -exec du -h {} +
 | sort -hr | head -n 5
fi
```

### 14 · Risky suggestion

A risky alternative (`rm -r…f`, `--force`, outside quotes) is drawn in dim yellow instead of dim green, with `⚠` by its
counter, so it is told apart by more than colour. Accepted, it is the user's command: the zsh line shows it in the
shell's own highlighting, and toma marks nothing on it. toma judges only what it suggests.

```text
~/dots main                         !omp    @mai-code-1.1-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                              PICK
   regular files only, skip .git and node_modules; use fd if Homebrew installed    412 tok
   it, otherwise fall back to find, human sizes                                     $.0004
                                                                                      2.1s
⌃⏎ find config -name '*.log' -exec rm -rf {} + ; du -sh config/* | sort -hr |   ⚠      2/3
     head -n 5
```

```text
# show the 5 biggest files under config
# regular files only, skip .git and node_modules; use fd if Homebrew installed
# it, otherwise fall back to find, human sizes
# !omp @mai-code-1.1-flash #smol · 1 ask · 412 tok · $0.0004 · 2.1s
~/dots main                                                          t  accepted  22:41:12
❯ find config -name '*.log' -exec rm -rf {} + ; du -sh config/* | sort -hr | head -n 5
```

### 15 · Backends

toma opens on `!fm`, the default: Apple's on-device model, free and private. With fm there is no model or role to pick,
so those pills are gone; its suggestions are dim lavender and its stats count tokens and say `free`. `⌃⏎` sits in the
gutter, bright `ok` while it would accept.

```text
~/dots main                                                          !fm    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                              PICK
   regular files only, skip .git and node_modules; use fd if Homebrew installed     96 tok
   it, otherwise fall back to find, human sizes                                       free
                                                                                      1.6s
⌃⏎ du -sh config/* | sort -hr | head -n 5                                              1/3
```

`⏎` again, with the request unedited, sends nothing: a toast says what to do.

```text
~/dots main                                                          !fm    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                              PICK
   regular files only, skip .git and node_modules; use fd if Homebrew installed     96 tok
   it, otherwise fall back to find, human sizes                                       free
                                                                                      1.6s
⌃⏎ du -sh config/* | sort -hr | head -n 5                                              1/3
   ⌃⏎ accepts · edit the request to refine
```

`⌃!` switches to `!omp` and brings its pills back. The reply stays but turns stale: `⌃⏎` dims, and `⌃⏎` only shows a
toast until a new ask.

```text
~/dots main                         !omp    @mai-code-1.1-flash    #smol    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                             WRITE
   regular files only, skip .git and node_modules; use fd if Homebrew installed     96 tok
   it, otherwise fall back to find, human sizes                                       free
                                                                                      1.6s
⌃⏎ du -sh config/* | sort -hr | head -n 5                                              1/3
   nothing to accept yet · ⏎ asks !omp
```

### 16 · fm unavailable

When fm cannot run (licence not accepted, Apple Intelligence off), toma still opens on `!fm`, and an ask says why;
`⌃⇧O` shows the fix and `⌃!` asks omp instead. Nothing falls back silently.

```text
~/dots main                                                          !fm    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                           ✗ ERROR
   regular files only, skip .git and node_modules; use fd if Homebrew installed
   it, otherwise fall back to find, human sizes

   no suggestion yet
   ✗ fm license not accepted
```

```text
~/dots main                                                          !fm    ⌃⇧K   22:41:12
t  show the 5 biggest files under config                                           ✗ ERROR
   regular files only, skip .git and node_modules; use fd if Homebrew installed
   it, otherwise fall back to find, human sizes

   no suggestion yet
  ╭─ fm license not accepted ──────────────────────────────────────────────────╮
  │ fm: you have not agreed to the Foundation Models CLI Legal Notice & Terms  │
  │ run it once, as an administrator:  sudo fm license                         │
  │ or press ⌃! to ask with omp instead                                        │
  ╰────────────────────────────────────────────────────────────────────────────╯
```

## Keys

Two families, never mixed. Inside the box, editing keeps zsh's own meaning: `⌃A ⌃E ⌃B ⌃F ⌃K ⌃U ⌃W ⌃Y ⌃D`, `⌥B`/`⌥F`
and the arrows. toma's commands are `⌃⇧` chords, which only the kitty keyboard protocol reports.

| Action                               | Key                                                                               |
| ------------------------------------ | --------------------------------------------------------------------------------- |
| Ask or refine · retry                | `⏎` (in PICK with the request unedited: nothing is sent, a toast says what to do) |
| Accept the shown suggestion          | `⌃⏎`, shown in the gutter on the suggestion's row; only a fresh, valid suggestion |
| Next · previous alternative          | `⇥` · `⇧⇥`                                                                        |
| New line in the request              | `⌥⏎` (`⌃J` also works)                                                            |
| Open the request in `$EDITOR`        | `⌃X⌃E`                                                                            |
| Next backend · model · role          | `⌃!` · `⌃@` · `⌃#`, bound as the chords `⌃⇧1` · `⌃⇧2` · `⌃⇧3`, never legacy bytes |
| Reasoning, or an error's full reason | `⌃⇧O`                                                                             |
| Show or hide the key row             | `⌃⇧K` (hidden by default; the choice lasts for the session)                       |
| Leave                                | `Esc`, `Esc`                                                                      |
| Stop a running ask                   | `⌃C`                                                                              |

Ghostty on the owner's machine binds `⌃L` and most `⌃⌥` chords; toma uses neither.

Text in the input lane, the request inside the panel and the suggestion, the toasts and an error's reason under it,
starts one cell in, on column 3, so `⌃⏎` in the gutter has the same one-cell gap before the command that the mark has
before the request.

A suggestion is **fresh** while it answers the latest ask, that ask did not fail, and since then the request was not
edited and the backend was not switched. toma never accepts a stale suggestion: `⌃⏎` in the gutter is bright `ok`
while the suggestion is fresh and `dim` when it is stale, and `⌃⏎` on a stale one only shows a toast.

## Copy

- State words: `WRITE`, `⣾ THINK`, `PICK`, `✗ ERROR`, `LEAVE?`.
- Pills: `!<backend>`, then with omp `@<model>` (provider dropped) and `#<role>`, then `⌃⇧K`.
- Aside stats, one per row, at most 8 cells: tokens ``412 tok``, ``1.2k tok``, ``12k tok``, ``123k tok``, ``1.2M tok``, and
  with a marker the unit goes (``800+?``, ``1.2k+…``); cost ``$.0004`` under $1, `$1.23`, `$123` from $100, a marker appended
  (`$.0009+?``); ``free``with fm; time``4.7s``. ``+…``still arriving,``+?` partly unknown; never show an unknown as zero.
- Counter: `n/N` in the aside on the suggestion's first row; `⚠` in the alley (column 80) when that alternative is
  risky.
- Toasts: one line in the row under the suggestion, where an error's reason goes, in `warn` (or `muted` for plain
  facts), gone after about 2 seconds or the next key: `⌃⏎ accepts · edit the request to refine`, `type a request
  first`, `nothing to accept yet · ⏎ asks !omp`, `fm has one model`, `stopped`, `the window is too short`. Anything
  that stops an ask (omp not found, a broken config, fm unavailable, a timeout) is an `ERROR`, not a toast.
- fm while thinking: the tail row reads `on-device · no reasoning`.
- Suggestion: whole, never capped; each real line on ruler 2 with its own indent, wrapped rows hanging two cells
  further in.
- Placeholder (empty request): `describe what you need · ⌥⏎ new line · ⌃X⌃E $EDITOR`.
- Record: the request as `#` lines (every row), then `# !omp @<model> #<role> · <n> asks · <tok> tok · $<cost> · <s>s` (`# !fm · <n> asks · <tok> tok · free · <s>s` with fm);
  an error's short reason first, in `error`. A row too long for the window splits, never cut.
- Outcome segment: the mark on the outcome's colour, then `accepted`, `aborted` or `error`. Said once, there; the record
  repeats none of it.

## Styles

Catppuccin Mocha, by role (the design system's `tokens.json` has every value and contrast):

- `panel` (`#1e1e2e`): the request box, columns 2–79, every row of the box as one solid block.
- `text` the request; `muted` stats, counter, placeholder, record; `dim` only the clock.
- `accent` (mauve): the mark, the lit `⌃⇧K` pill, the model pill's flash, `WRITE`.
- `suggest-fm` (dim lavender, `#8b93c4`) a suggestion from fm, and `lavender` fills the `!fm` pill; `suggest` (dim green,
  `#81ae7e`) a suggestion from omp, and `ok` fills the `!omp` pill (dark
  `on-accent` ink on both); `suggest-risky` (dim yellow, `#bfae89`) a risky
  suggestion, only while it is a suggestion; `pink` `THINK`, its dots and the stats while an ask runs; `blue` the `@model` pill.
- `warn` `LEAVE?` and `aborted`; `error` `ERROR`, the reason and `error`; `ok` `accepted`.
- The mark: a picture over the gutter's two cells (kitty graphics), the `t` in Fraunces ExtraBold on `accent`, centred.
  In the outcome segment the same `t` sits on `ok`, `warn` or `error`.
- Motion: only `THINK`'s dots and the counting stats, and the pill's one-second flash.

## Build notes

- The prompt's top row belongs to p10k: the widget passes its rendered first prompt row to toma as it is, and toma
  draws its pills over the cells right of it, never re-creating p10k's segments; the clock is frozen at `⌃X⌃X`. The
  widget calls `zle -I` before handing over the terminal, so zle never redraws over toma's record.
- Install: `toma init zsh` defines the widget, the `prompt_toma` segment and a `preexec` hook that clears it (none
  starts a process); `toma setup` prints the one line to add to the user's Powerlevel10k configuration and changes no
  file. The outcome is that segment, drawn by `zle reset-prompt`, never a faked `$?`; in it the `t` is text on its
  colour, not a picture. `toma.plugin.zsh` loads the same hook for zimfw, from a cache it refreshes when the binary
  changes (ADR 0006).
- `toma doctor` checks every requirement and prints `✓` or `✗` with the fix: zsh and the widget and segment loaded;
  Ghostty with its keyboard protocol and `macos-option-as-alt`; the p10k line; fm (macOS, Apple Intelligence,
  `fm license --status`, `fm models`); omp on the `PATH` when configured.
- Hand the accepted command over by setting `BUFFER` inside the widget, then `zle reset-prompt`: the owner's highlighter
  (zsh-patina) recolours on `line-pre-redraw`, so the command appears in the shell's own highlighting with nothing
  forced.
- Restore on every way out, in two layers. Inside toma, a guard and a panic hook undo all it turned on. After toma
  exits by any path, even a hard kill, the widget always prints one reset: pop the kitty keyboard flags (`CSI < u`),
  delete the mark's image by id, turn the progress bar off (`OSC 9;4;0`), reset the cursor colour and shape
  (`OSC 112`, `CSI 0 q`); then `zle reset-prompt` lets p10k set the title.
- The viewport grows with the box (4–8 rows), the suggestion, a box and the key row; recreate or resize it, and clear
  rows it gives back.
- Sanitise: strip colour and escape codes and control characters but newline and tab; drop an alternative holding a
  carriage return, C1 controls, bidi overrides (U+202A–U+202E, U+2066–U+2069), zero-width characters (U+200B–U+200D,
  U+FEFF) or unbalanced quotes; what is drawn is what goes into `BUFFER`; the tab title gets the request with controls
  stripped, cut to 40 characters.
- Colours: query the terminal's palette at open (OSC 4/10/11) and fall back to the Mocha values here. The mark is
  rendered from its SVG at build time at 1×, 2× and 3× and picked by the cell size.
- Wrap at ruler 3 by grapheme and cell width.

## Decisions that settled the differences with `docs/design.feature`

- Precedence for v1: `docs/design.feature` wins, then this file; `docs/toma.feature` is to be brought in line.
- Keys: `⌃!` the backend, `⌃@` the model, `⌃#` the role, `⌃⇧O` the reasoning; `⌥⏎` a new line (zsh's own
  `self-insert-unmeta`; Ghostty takes `⇧⏎`); `⌃⏎` lives in the gutter. No `⌃B`.
- Leaving gives back the zsh line from before `⌃X⌃X`: a request written in toma is no use on the zsh line; the record
  keeps it. A crash prints no record, so until request history exists that request is gone.
- toma never accepts a stale suggestion: an ask running, a failed ask, an edited request or a backend switch make it
  stale, and `⌃⏎` then only shows a toast.
- Outcome: said once, in the prompt the user returns to (`accepted`, `aborted`, `error`), until the next command runs;
  the record keeps the request and the facts; the shell's exit status is never touched.
- Backends: `!fm` (default) and `!omp`, switched with `⌃!`; with fm the model and role are hidden.
- Error ending: the ending is an error when the last ask failed, whichever key closes toma.
- Suggestions are dim green (omp) or dim lavender (fm); risky ones dim yellow with `⚠` in the alley, only while
  suggested. The risky check stays narrow (`rm -r…f`, `--force`) plus the user's own patterns: toma runs nothing.
- Future work: showing the model omp fell back to; fm's correctness (few-shot examples, a local RAG or MCP).
- [`docs/toma.feature`](docs/toma.feature), the full specification, still uses `⌃T`, `⌃R`, `⌃O`, `⌃B`, a `cancelled`
  record and omp as the default; it is brought in line before the code changes.
