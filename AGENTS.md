# AGENTS.md

Guidance for AI coding agents (and new contributors) working in this repository.

## Project layout

```text
src/tui/             The framework (self-contained module)
  mod.rs             Re-exports: everything apps import
  app.rs             App loop, AppConfig, run() / run_with_config()
  component.rs       Component trait and Context
  event.rs           Event and EventResult types
  terminal.rs        TerminalGuard (raw mode, alt screen, panic hook)
src/lib.rs           Thin re-export of src/tui/ (absent in --app-only projects)
src/main.rs          The application
examples/            Self-contained runnable examples (optional)
```

## Architecture in one paragraph

An app is one `Component`: it owns state, draws in `render`, reacts to terminal input
in `handle_event`, and reacts to typed messages in `update`. The `App` loop (in
`src/tui/app.rs`) owns the terminal, pumps crossterm input from a blocking task, fires
`Event::Tick` on an interval, and delivers messages sent through `Context`. Rendering
is event-driven: a redraw happens only when `handle_event` returns
`EventResult::Consumed`, a message arrives, or the terminal resizes — and queued
events are drained first so input bursts coalesce into one redraw. Background work is
plain `tokio::spawn`: move `context.sender()` into the task and `send` a message back;
never block inside `handle_event` or `render`.

Key behaviors to remember when editing or debugging:

- `Context::quit()` latches and wakes the loop; it can't be lost even when channels
  are full. `Context::fail(error)` does the same and makes `run` return the error.
- Key **release** events are filtered out before components see them; `Event::Key` is
  always a press.
- Stale `Tick` events are dropped when the UI is busy rather than queued.
  `Event::Tick(elapsed)` carries the real time since the previous delivered tick, so
  elapsed keeps accruing across drops.
- The component gets **first refusal** on Ctrl-C (quit) and Ctrl-Z (suspend): the
  defaults run only when `handle_event` returns `Propagate`. Ctrl-Z suspend raises
  SIGTSTP via `signal-hook` (Unix only; the flag is inert on Windows).
- `TerminalGuard` restores the terminal on drop **and** via a panic hook, so panics
  print readably. Don't add early exits that bypass it (e.g. `std::process::exit`).
  Its `suspend()`/`resume()` are the primitives behind Ctrl-Z; `resume()` rebuilds
  the ratatui terminal to re-anchor inline viewports and force a full repaint.
- Mouse capture and focus events are opt-in via `TerminalConfig`; bracketed paste is
  on by default. `TerminalConfig::viewport` selects fullscreen (alternate screen) or
  `Viewport::Inline(rows)` (draws in the scrollback; setup queries the cursor
  position through stdin, so inline needs a real terminal).
- Composition patterns live in examples, not the framework: `focus.rs` for child
  components inside one screen, `screens.rs` for a screen router and message-free
  reusable widgets.

## Testing patterns

Components are plain structs and test without a terminal. The three building blocks,
all re-exported from the crate root:

```rust
let (context, mut messages) = Context::test();          // context + message receiver
let event = Event::key_press(KeyCode::Char('q'));       // fabricate input
let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap(); // render checks
```

Assert on `context.quit_requested()`, on `messages.try_recv()`, and on the
`TestBackend` buffer contents. `src/main.rs` ships working tests in this style — copy
them for new components. Async `update`-path behavior can be tested with
`#[tokio::test]`.

## Style

- Rust 2024 edition; `unsafe_code = "forbid"` is enforced via `[lints.rust]`.
- Clippy runs with `-D warnings`; fix lints rather than `#[allow]`-ing them unless
  there's a documented reason.
- Write doc comments for anything `pub` — `cargo doc --no-deps` must stay warning-free.
- Match the existing comment style: explain *why* (constraints, invariants), not what
  the next line does.
