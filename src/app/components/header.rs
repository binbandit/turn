use ratatui::{
    Frame, layout::{Constraint, Direction, Layout, Rect}, style::{Color, Style}, widgets::{Block, BorderType, Borders, Padding, Paragraph, Widget},
};

use crate::{app::KeyValue, tui::Component};

/// Shared header rendered around the active screen.
#[derive(Debug)]
pub struct Header {
    current_header: HeaderType,

    base_header: BaseHeader,
}

#[derive(Debug, Default)]
enum HeaderType {
    #[default]
    BaseHeader,
}

pub enum HeaderMessage {
    ChangeHeader(HeaderType),
}

impl Header {
    pub fn new() -> Self {
        Self {
            current_header: HeaderType::BaseHeader,
            base_header: BaseHeader::new(),
        }
    }
}

impl Component for Header {
    type Message = HeaderMessage;

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let block_padding = Padding::horizontal(3);
        let block = Block::default().border_type(BorderType::Rounded).borders(Borders::ALL).padding(block_padding);
        frame.render_widget(block, area.clone());

        match self.current_header {
            HeaderType::BaseHeader => self.base_header.render(frame, area),
        }
    }
}

#[derive(Debug, Clone)]
struct BaseHeader {
    my_prs: KeyValue,
    their_prs: KeyValue,
}

impl BaseHeader {
    pub fn new() -> Self {
        Self {
            my_prs: KeyValue::new("[1]".to_string(), "My PRs".to_string()),
            their_prs: KeyValue::new("[2]".to_string(), "Their PRs".to_string()),
        }
    }
}

impl Component for BaseHeader {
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

        self.my_prs.render(frame, layout[0]);
        self.their_prs.render(frame, layout[1]);
    }
}