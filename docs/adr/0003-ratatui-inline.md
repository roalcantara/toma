# 0003. Ratatouille inline viewport over reedline

- Status: accepted
- Date: 2026-11-17

## Context

`toma` must keep the request editable while streaming tokens or reasoning onto an answer line directly beneath it, then
clear the inline viewport and leave a sealed or cancelled line in scrollback.

## Decision

Use `ratatui` with `Viewport::Inline` and `crossterm`'s async `EventStream` inside a `tokio::select!` loop, rather than
`reedline`.

## Consequences

- `reedline` was rejected because its synchronous `read_line` loop blocks and cannot redraw an answer line while a
  backend stream produces deltas.
- Raw mode and terminal state are owned explicitly by a RAII guard plus a panic hook so the terminal is always restored.
- Ideas from `reedline` (such as history storage) can still be borrowed later without coupling to its event loop.
