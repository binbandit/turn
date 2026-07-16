use ratatui::{
    Frame, layout::{Constraint, Direction, Layout, Rect}, style::{Color, Style}, widgets::{Block, BorderType, Borders, Padding, Paragraph},
};

use crate::{app::KeyValue, tui::Component};

/// Shared footer rendered around the active screen.
#[derive(Debug, Default)]
enum FooterType {
    #[default]
    BaseFooter,
}

#[derive(Debug)]
pub struct Footer {
    current_footer: FooterType,
    base_footer: BaseFooter,
}

impl Footer {
    pub fn new() -> Self {
        Self {
            current_footer: FooterType::BaseFooter,
            base_footer: BaseFooter::new(),
        }
    }
}

impl Component for Footer {
    type Message = ();

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        match self.current_footer {
            FooterType::BaseFooter => self.base_footer.render(frame, area),
        }
    }
}

#[derive(Debug)]
struct BaseFooter {
    quit_key_value: KeyValue,
    help_key_value: KeyValue,
}

impl BaseFooter {
    pub fn new() -> Self {
        Self {
            quit_key_value: KeyValue::new("q".to_string(), "Quit".to_string()),
            help_key_value: KeyValue::new("h".to_string(), "Help".to_string()),
        }
    }
}

impl Component for BaseFooter {
    type Message = ();

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let block_padding = Padding::horizontal(3);
        let dim = Style::default().dim();
        let block = Block::default().border_type(BorderType::Rounded).borders(Borders::ALL).padding(block_padding).style(dim);

        let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Fill(1),
                Constraint::Fill(1),
            ]
        )
        .split(block.inner(area));

        frame.render_widget(block, area);

        self.quit_key_value.render(frame, layout[0]);
        self.help_key_value.render(frame, layout[1]);
    }
}