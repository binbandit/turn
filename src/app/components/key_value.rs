use ratatui::{Frame, layout::Rect, style::{Color, Style}, text::{Line, Span}};

use crate::tui::Component;

// Creates a colored key value string. This can be used to display a key and its description.
#[derive(Debug, Clone)]
pub struct KeyValue {
    key: String,
    value: String,
}

impl KeyValue {
    pub fn new(key: String, value: String) -> Self {
        Self { key, value }
    }
}

impl Component for KeyValue {
    type Message = ();

    fn render(&mut self, frame: &mut Frame, area: Rect) {
        // Color the key as blue, and leave the value as default.
        let left_square = Span::styled("[", Style::default().dim());
        let key_span = Span::styled(format!("{}", self.key), Style::default().fg(Color::Blue));
        let right_square = Span::styled("] ", Style::default().dim());
        let value_span = Span::styled(format!("{}", self.value), Style::default().dim());
        let widget = Line::from(vec![left_square, key_span, right_square, value_span]);
        frame.render_widget(widget, area);
    }
}