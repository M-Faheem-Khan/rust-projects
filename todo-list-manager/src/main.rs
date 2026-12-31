mod events;
mod models;
mod render;

use color_eyre::install;
use models::ApplicationState;
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event},
    init, restore,
};

use crate::events::handle_keyboard_input;
use crate::render::render_callback;

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let mut state = ApplicationState::default();

    install()?;

    let terminal = init();
    let result = run(terminal, &mut state);
    restore();

    return result;
}

fn run(
    mut terminal: DefaultTerminal,
    application_state: &mut ApplicationState,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        terminal.draw(|f| render_callback(f, application_state))?;
        if let Event::Key(key) = event::read()? {
            if handle_keyboard_input(key, application_state) {
                break;
            }
        };
    }
    Ok(())
}
