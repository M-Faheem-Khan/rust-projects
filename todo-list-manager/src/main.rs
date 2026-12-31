mod events;
mod models;
mod render;

use color_eyre::install;
use models::{ApplicationState, Mode};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event},
    init, restore,
};

use crate::events::{
    handle_help_mode_keyboard_input, handle_input_mode_keyboard_input,
    handle_normal_mode_keyboard_input,
};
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
            if application_state.active_mode == Mode::NORMAL {
                application_state.status = String::from("Mode: NORMAL");
                if handle_normal_mode_keyboard_input(key, application_state) {
                    break;
                }
            } else if application_state.active_mode == Mode::HELP {
                application_state.status = String::from("Mode: NORMAL");
                if handle_help_mode_keyboard_input(key, application_state) {
                    break;
                }
            } else if application_state.active_mode == Mode::INPUT {
                application_state.status = String::from(":");
                if handle_input_mode_keyboard_input(key, application_state) {
                    break;
                }
            }
        };
    }
    Ok(())
}
