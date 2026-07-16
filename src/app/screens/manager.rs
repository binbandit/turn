use crossterm::event::KeyCode;
use ratatui::{Frame, layout::{Constraint, Direction, Layout, Rect}};

use crate::{app::{Footer, Header, HomeScreen, Screen}, tui::{Component, Context, Event, EventResult}};

pub struct ScreenManager {
    header: Header,
    footer: Footer,
    content: Screen,

    home: HomeScreen,
}

impl ScreenManager {
    pub fn new() -> Self {
        Self {
            header: Header::new(),
            footer: Footer::new(),
            content: Screen::Home,
            home: HomeScreen::default(),
        }
    }
}

impl Component for ScreenManager {
    type Message = ();

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Max(3),
                Constraint::Fill(1),
                Constraint::Max(3),
            ]
        );

        let chunks = layout.split(area);

        self.header.render(frame, chunks[0]);
        self.footer.render(frame, chunks[2]);

        match self.content {
            Screen::Home => self.home.render(frame, chunks[1]),
            _ => {}
        }
    }

    fn handle_event(&mut self, event: Event, context: &Context<Self::Message>) -> EventResult {
        if event.is_key(KeyCode::Char('q')) || event.is_key(KeyCode::Esc) {
            context.quit();
            return EventResult::Consumed;
        }

        EventResult::Propagate
    }
}