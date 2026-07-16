use ratatui::{
    Frame, layout::Rect, style::{Color, Style}, widgets::{Block, BorderType, Borders},
};

use crate::{
    tui::Component,
};

/// Main application screen.
#[derive(Debug, Default)]
pub struct HomeScreen;

impl Component for HomeScreen {
    type Message = ();

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let block = Block::default()
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .title(" Home ")
            .border_style(Style::default().fg(Color::White));
        frame.render_widget(block, area);
    }
}
