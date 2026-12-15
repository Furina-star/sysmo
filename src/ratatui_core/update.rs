//! Handles keyboard events and updates application state.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::ratatui_core::app::{App, Mode};

/// Applies a single terminal key press to `App`.
pub fn update(app: &mut App, key_event: KeyEvent) {
    if matches!(key_event.code, KeyCode::Char('c') | KeyCode::Char('C'))
        && key_event.modifiers.contains(KeyModifiers::CONTROL)
    {
        app.quit();
        return;
    }

    match &app.mode {
        Mode::ConfirmKill { .. } => match key_event.code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => app.confirm_kill(),
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc | KeyCode::Char('q') => {
                app.close_modal();
            }
            KeyCode::F(10) => app.quit(),
            _ => {}
        },
        Mode::Inspect { pid } => {
            let pid = *pid;
            match key_event.code {
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') => app.close_modal(),
                KeyCode::F(9) => app.request_kill_pid(pid),
                KeyCode::F(10) => app.quit(),
                _ => {}
            }
        }
        _ => match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::F(10) => app.quit(),
            KeyCode::Up | KeyCode::Char('k') => app.select_move(-1),
            KeyCode::Down | KeyCode::Char('j') => app.select_move(1),
            KeyCode::PageUp => app.select_page(-1),
            KeyCode::PageDown => app.select_page(1),
            KeyCode::Home | KeyCode::Char('g') => app.select_first(),
            KeyCode::End | KeyCode::Char('G') => app.select_last(),
            KeyCode::Enter => app.open_inspect(),
            KeyCode::F(9) => app.request_kill(),
            _ => {}
        },
    }
}
