//! Your app starts here. Edit this file directly.

#[allow(dead_code, unused_imports)]
mod tui;

use crate::tui::layout::Alignment;
use crate::tui::widgets::{Block, Paragraph};
use crate::tui::{Component, Context, Event, EventResult, Frame, KeyCode, Rect, run};
use anyhow::Result;

/// Rename this, grow its fields, and make it your app's state.
struct Starter;

impl Component for Starter {
    /// Define an enum here once your app needs messages from background
    /// tasks. See `examples/async_task.rs`.
    type Message = ();

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let text = "Welcome to your new TUI!\n\n\
            Edit src/main.rs to build your app.\n\n\
            Press q or Esc to quit";

        let widget = Paragraph::new(text)
            .block(Block::bordered().title(" turn "))
            .alignment(Alignment::Center);

        frame.render_widget(widget, area);
    }

    fn handle_event(&mut self, event: Event, context: &Context<Self::Message>) -> EventResult {
        if event.is_key(KeyCode::Char('q')) || event.is_key(KeyCode::Esc) {
            context.quit();
            return EventResult::Consumed;
        }

        EventResult::Propagate
    }
}

fn main() -> Result<()> {
    run(Starter)
}

// Components are plain structs, so they test without a real terminal:
// feed events with `Event::key_press`, assert with `Context::test`, and
// render into a `TestBackend` to check what's on screen.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::Terminal;
    use crate::tui::backend::TestBackend;

    #[test]
    fn q_quits() {
        let (context, _messages) = Context::test();
        let mut app = Starter;

        let result = app.handle_event(Event::key_press(KeyCode::Char('q')), &context);

        assert_eq!(result, EventResult::Consumed);
        assert!(context.quit_requested());
    }

    #[test]
    fn other_keys_propagate() {
        let (context, _messages) = Context::test();
        let mut app = Starter;

        let result = app.handle_event(Event::key_press(KeyCode::Char('x')), &context);

        assert_eq!(result, EventResult::Propagate);
        assert!(!context.quit_requested());
    }

    #[test]
    fn renders_welcome_screen() {
        let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
        let mut app = Starter;

        terminal
            .draw(|frame| app.render(frame, frame.area()))
            .unwrap();

        let screen: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(screen.contains("Welcome to your new TUI!"));
    }
}
