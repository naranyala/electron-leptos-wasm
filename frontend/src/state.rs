use leptos::*;
use crate::models::MenuItem;

#[derive(Clone, Copy)]
pub struct AppState {
    pub search_query: RwSignal<String>,
    pub selected_item: RwSignal<Option<MenuItem>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            search_query: create_rw_signal(String::new()),
            selected_item: create_rw_signal(None),
        }
    }
}

#[derive(Clone, Copy)]
pub struct ErrorContext {
    pub error: RwSignal<Option<String>>,
}

impl ErrorContext {
    pub fn new() -> Self {
        Self {
            error: create_rw_signal(None),
        }
    }

    pub fn set_error(&self, msg: impl Into<String>) {
        self.error.set(Some(msg.into()));
    }

    pub fn clear(&self) {
        self.error.set(None);
    }
}
