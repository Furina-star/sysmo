//! Handles keyboard events and updates application state.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::ratatui_core::app::App;

/// Applies a single terminal key press to `App`.
pub fn update(app: &mut App, key_event: KeyEvent) {
    match key_event.code {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::F(10) => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C')
            if key_event.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            app.quit();
        }
        KeyCode::Up | KeyCode::Char('k') => app.select_move(-1),
        KeyCode::Down | KeyCode::Char('j') => app.select_move(1),
        KeyCode::PageUp => app.select_page(-1),
        KeyCode::PageDown => app.select_page(1),
        KeyCode::Home | KeyCode::Char('g') => app.select_first(),
        KeyCode::End | KeyCode::Char('G') => app.select_last(),
        _ => {}
    }
}
