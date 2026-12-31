use ratatui::widgets::ListState;

#[derive(Debug, PartialEq, Eq)]
pub enum Screen {
    DEFAULT,
    HELP,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    HELP,
    NORMAL,
    INPUT,
}

pub struct ApplicationState {
    pub list_items: Vec<Todo>,
    pub list_state: ListState,
    pub active_screen: Screen,
    pub active_mode: Mode,
    pub input: String,
    pub status: String,
    pub cursor: usize,
}

impl ApplicationState {
    pub fn default() -> ApplicationState {
        return ApplicationState {
            list_items: Vec::from_fn(10, |i| Todo::default(i)),
            list_state: ListState::default(),
            active_screen: Screen::DEFAULT,
            active_mode: Mode::NORMAL,
            input: String::new(),
            status: String::from("Mode: NORMAL"),
            cursor: 0,
        };
    }
}

pub struct Todo {
    pub todo: String,
    pub is_done: bool,
}

impl Todo {
    pub fn default(i: usize) -> Todo {
        return Todo {
            todo: format!("Item {}", i),
            is_done: false,
        };
    }
}
