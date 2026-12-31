use ratatui::widgets::ListState;

pub struct ApplicationState {
    pub list_items: Vec<Todo>,
    pub list_state: ListState,
}

impl ApplicationState {
    pub fn default() -> ApplicationState {
        return ApplicationState {
            list_items: Vec::from_fn(10, |i| Todo::default(i)),
            list_state: ListState::default(),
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
