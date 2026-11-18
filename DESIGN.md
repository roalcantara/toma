# Design

> **Redesign in progress (D9, layout and colours):** [`docs/design/d9-brief.md`](docs/design/d9-brief.md) wins over
> this file wherever they differ. This file describes what is built today.

Exact visual states, copy, and styles for `toma`. Example request:
`show the 5 biggest files under config, human sizes`.

## States 0–10

### State 0 — Normal prompt

Unchanged shell prompt.

### State 1 — Ask mode (`⌃X⌃X`)

```text
⇒ show the 5 biggest files under config, human sizes   ask · deepseek/deepseek-v4-flash · [smol]
```

### State 2 — Asking (streaming)

```text
⇒ show the 5 biggest files under config, human sizes   ask · deepseek/deepseek-v4-flash · [smol]
❯ ⠋ deepseek/deepseek-v4-flash · du -sh config/* | sort…
```

### State 3 — Answer

```text
⇒ show the 5 biggest files under config, human sizes   ask · deepseek/deepseek-v4-flash · [smol]
❯ du -sh config/* | sort -hr | head -n 5  [1/5]
```

Risky candidates render the whole answer line in the warning style.

### State 4 — Tab (request unchanged, cycling alternatives)

```text
⇒ show the 5 biggest files under config, human sizes   ask · deepseek/deepseek-v4-flash · [smol]
❯ find config -maxdepth 2 -type f -exec du -h {} + | sort -hr | head -n 5  [2/5]
```

`Shift-Tab` cycles backwards; cycling wraps around.

### State 5 — Tab (request edited, refining)

```text
⇒ show the 5 biggest files under config, human sizes - USING FD   ask · deepseek/deepseek-v4-flash · [smol]
❯ ⠋ deepseek/deepseek-v4-flash · fd . config…
```

Sends the current alternative as `previous` so the model refines it, then shows `[1/M]`.

### State 6 — Enter with an answer (seal)

Viewport clears; scrollback receives:

```text
⇒ show the 5 biggest files under config, human sizes ✓ deepseek/deepseek-v4-flash · 312 tok · $0.0004 · 1.6s
```

(`lines` backends show `– tok · $– ·`.) The shell prompt redraws below with the command in `BUFFER` and cursor at the
end.

### State 7 — Esc or `⌃C` (cancel)

Running ask is cancelled; viewport clears; scrollback receives:

```text
⇒ show the 5 biggest files under config, human sizes ✗ cancelled
```

The shell prompt redraws below with the request restored in `BUFFER`.

### State 8 — Error (quota, network, no answer, timeout)

```text
⇒ show the 5 biggest files under config, human sizes   ask · deepseek/deepseek-v4-flash · [smol]
❯ deepseek/deepseek-v4-flash: 429 usage limit · Tab to retry
```

Still in `toma`; `Tab` or `Enter` retries.

### State 9 — Role key (`⌃T`)

Cycles the role through the backend's role list while keeping the chosen model; status updates to `[default]`, `[slow]`,
`[smol]`.

### State 10 — Model key (`⌃P`)

Cycles the model through the backend's model list while keeping the chosen role; status updates to the new model.

## Copy and truncation

- Status: `ask · <model> · [<role>]` (truncated on narrow terminals; never wraps onto the answer line).
- Counter: `[i/N]`.
- Sealed: `⇒ <request> ✓ <provider/model> · <n> tok · $<cost> · <s>s` (cost 4 decimals, seconds 1 decimal; `–` when
  unavailable).
- Cancelled: `⇒ <request> ✗ cancelled`.
- Error: `❯ <model>: <message> · Tab to retry`.

## Styles

Configurable in `[style]` (ANSI names or `#RRGGBB` hex); defaults readable on both light and dark terminals:

- `ghost`: dimmed/muted colour for answer candidates.
- `warn`: yellow/amber for risky commands.
- `error`: red for error messages on the answer line.
- `status`: muted colour for the right-aligned status.
