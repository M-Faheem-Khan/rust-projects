use crate::models::{ApplicationState, Screen};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    widgets::{Block, BorderType, List, ListItem, Padding, Paragraph, Widget},
};

pub fn render_callback(frame: &mut Frame, application_state: &mut ApplicationState) {
    let [area, status_area] =
        Layout::vertical([Constraint::Percentage(90), Constraint::Percentage(10)])
            .margin(2)
            .areas(frame.area());

    Block::bordered()
        .border_type(BorderType::Rounded)
        .render(area, frame.buffer_mut());

    Block::bordered()
        .border_type(BorderType::Rounded)
        .render(area, frame.buffer_mut());

    render_status(frame, status_area, application_state);

    if application_state.active_screen == Screen::DEFAULT {
        render_default_screen(frame, area, application_state);
    } else if application_state.active_screen == Screen::HELP {
        render_help_screen(frame, area);
    }
}

fn render_status(frame: &mut Frame, area: Rect, application_state: &mut ApplicationState) {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .bold()
        .padding(Padding::uniform(2))
        .render(area, frame.buffer_mut());

    let [inner_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(2)
        .areas(area);

    let para = Paragraph::new(application_state.status.clone())
        .wrap(ratatui::widgets::Wrap { trim: true });
    frame.render_widget(para, inner_area);
}

fn render_default_screen(frame: &mut Frame, area: Rect, application_state: &mut ApplicationState) {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title("Todo List Manager: Todo List")
        .bold()
        .padding(Padding::uniform(2))
        .render(area, frame.buffer_mut());

    let [inner_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(2)
        .areas(area);

    Block::new().render(inner_area, frame.buffer_mut());

    let list = List::new(application_state.list_items.iter().map(|t| {
        if t.is_done {
            ListItem::from(t.todo.clone()).crossed_out().dim()
        } else {
            ListItem::from(t.todo.clone())
        }
    }))
    .highlight_style(Style::default().fg(Color::White).bold().bg(Color::Magenta));

    frame.render_stateful_widget(list, inner_area, &mut application_state.list_state);
}

fn render_help_screen(frame: &mut Frame, area: Rect) {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title("Todo List Manager: Help")
        .bold()
        .padding(Padding::uniform(2))
        .render(area, frame.buffer_mut());

    let [inner_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(2)
        .areas(area);

    Block::new().render(inner_area, frame.buffer_mut());

    let help = "# Todo List Manager(In-Progress)

    Using Ratatui framework built a todo list manager.

    # Keyboard Inputs
    ## Help
    'h' -> Toggle Help
    'ESC' -> Exit INPUT/HELP Mode or Quit application in NORMAL Mode.

    ## Actions
    'a' -> Add New todo item  
    'd' -> Delete todo item 
    'x' -> Toggle Status(Complete/Todo)  

    ## Movement
    'k' -> Up  
    'j' -> Down  
    'g' -> Select Last Item on List  
    'G' -> Select First Item on List  
    ";

    let para = Paragraph::new(help).wrap(ratatui::widgets::Wrap { trim: true });
    frame.render_widget(para, inner_area);
}
