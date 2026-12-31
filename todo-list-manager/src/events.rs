use crate::models::{
    ApplicationState,
    Mode::{self, NORMAL},
    Screen, Todo,
};
use crossterm::event::KeyEvent;
use ratatui::crossterm::event::{self};

pub fn handle_normal_mode_keyboard_input(
    key: KeyEvent,
    application_state: &mut ApplicationState,
) -> bool {
    match key.code {
        event::KeyCode::Esc => return true,
        event::KeyCode::Char(char) => match char {
            // List Movement
            'j' => application_state.list_state.select_next(),
            'k' => application_state.list_state.select_previous(),
            'g' => application_state.list_state.select_last(),
            'G' => application_state.list_state.select_first(),

            // Screens
            'a' => {
                application_state.active_mode = Mode::INPUT;
                application_state.status = String::from(":");
            }

            'h' => {
                application_state.active_screen = Screen::HELP;
                application_state.active_mode = Mode::HELP;
            }

            // List Item Actions
            'd' => {
                // remove an item
                if let Some(index) = application_state.list_state.selected() {
                    application_state.list_items.remove(index);
                }
            }
            'x' => {
                // change completion status
                if let Some(index) = application_state.list_state.selected() {
                    if let Some(item) = application_state.list_items.get_mut(index) {
                        item.is_done = !item.is_done;
                    }
                }
            }

            // Exit
            'q' => return true,

            _ => {}
        },
        _ => {}
    }

    return false;
}

pub fn handle_help_mode_keyboard_input(
    key: KeyEvent,
    application_state: &mut ApplicationState,
) -> bool {
    match key.code {
        event::KeyCode::Esc => return true,
        event::KeyCode::Char(char) => match char {
            'h' => {
                // change completion status
                application_state.active_screen = Screen::DEFAULT;
                application_state.active_mode = Mode::NORMAL;
            }

            // Exit
            'q' => return true,

            _ => {}
        },
        _ => {}
    }

    return false;
}

pub fn handle_input_mode_keyboard_input(
    key: KeyEvent,
    application_state: &mut ApplicationState,
) -> bool {
    match key.code {
        event::KeyCode::Esc => {
            application_state.active_mode = NORMAL;
            application_state.status = String::from("Mode: NORMAL");
            application_state.input.clear();
            application_state.cursor = 0;
        }
        event::KeyCode::Backspace => {
            application_state.input.pop();
            application_state.status =
                format!("{} {}", application_state.status, application_state.input);
        }
        event::KeyCode::Enter => {
            application_state.list_items.push(Todo {
                is_done: false,
                todo: application_state.input.clone().trim().to_string(),
            });
            application_state.active_mode = NORMAL;
            application_state.input.clear();
            application_state.cursor = 0;
            application_state.status = String::from(":");
        }
        event::KeyCode::Char(char) => match char {
            _ => {
                application_state.input.push(char);
                application_state.status =
                    format!("{} {}", application_state.status, application_state.input);
            }
        },
        _ => {}
    }

    return false;
}
