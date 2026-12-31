use crate::models::ApplicationState;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    widgets::{Block, BorderType, List, ListItem, Widget},
};

pub fn render_callback(frame: &mut Frame, application_state: &mut ApplicationState) {
    let [area] = Layout::vertical([Constraint::Fill(1)])
        .margin(2)
        .areas(frame.area());

    Block::bordered()
        .border_type(BorderType::Rounded)
        .render(area, frame.buffer_mut());

    Block::bordered()
        .border_type(BorderType::Rounded)
        .render(area, frame.buffer_mut());

    render_block(frame, area, application_state);
}

fn render_block(frame: &mut Frame, area: Rect, application_state: &mut ApplicationState) {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .render(area, frame.buffer_mut());

    let list = List::new(application_state.list_items.iter().map(|t| {
        if t.is_done {
            ListItem::from(t.todo.clone()).crossed_out().dim()
        } else {
            ListItem::from(t.todo.clone())
        }
    }))
    .block(Block::bordered().title(" Todo ").bold())
    .highlight_style(Style::default().fg(Color::White).bold().bg(Color::Magenta));

    frame.render_stateful_widget(list, area, &mut application_state.list_state);
}
