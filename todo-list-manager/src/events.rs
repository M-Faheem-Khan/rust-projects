use crate::models::ApplicationState;
use crossterm::event::KeyEvent;
use ratatui::crossterm::event::{self};

pub fn handle_keyboard_input(key: KeyEvent, application_state: &mut ApplicationState) -> bool {
    match key.code {
        event::KeyCode::Esc => return true,
        event::KeyCode::Char(char) => match char {
            // List Movement
            'j' => application_state.list_state.select_next(),
            'k' => application_state.list_state.select_previous(),
            'g' => application_state.list_state.select_last(),
            'G' => application_state.list_state.select_first(),

            // List Item Actions
            'd' => { // remove an item
                if let Some(index) = application_state.list_state.selected() {
                    application_state.list_items.remove(index);
                }
            },
            'x' => { // change completion status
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
