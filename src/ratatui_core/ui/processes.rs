//! Renders the sortable, selectable Processes table panel.

use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    widgets::{Cell, Row, Table},
};

use crate::{
    ratatui_core::{app::App, ui::panel_block},
    sysinfo_core::model::ratio,
    utils::theme::Theme,
};

/// Renders the Processes panel as a stateful table with a highlighted active row.
pub fn render(app: &mut App, frame: &mut Frame, area: Rect) {
    let theme = app.theme;
    let panel_color = theme.panel_color(Theme::PANEL_PROCESSES);
    let block = panel_block(" 󰒓 Processes ", panel_color);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let header = Row::new(["PID", "User", "CPU%", "MEM%", "Command"]).style(
        Style::default()
            .fg(panel_color)
            .add_modifier(Modifier::BOLD),
    );

    let total_mem = app.snapshot.mem.total;
    let rows: Vec<Row> = app
        .view
        .iter()
        .map(|&idx| {
            let p = &app.snapshot.procs[idx];
            let mem_pct = ratio(p.memory_used, total_mem) * 100.0;
            // Fall back to the executable name if the full command line is empty.
            let cmd = if p.cmd.is_empty() {
                p.name.as_str()
            } else {
                p.cmd.as_str()
            };

            Row::new([
                Cell::from(format!("{:<6}", p.pid)),
                Cell::from(p.user.as_str()),
                Cell::from(format!("{:>5.1}", p.cpu_used)),
                Cell::from(format!("{:>5.1}", mem_pct)),
                Cell::from(cmd),
            ])
        })
        .collect();

    let widths = [
        Constraint::Length(7),
        Constraint::Length(10),
        Constraint::Length(6),
        Constraint::Length(6),
        Constraint::Min(10),
    ];

    let highlight_bg = if theme.has_custom_accent {
        theme.highlight_bg
    } else {
        panel_color
    };

    let table = Table::new(rows, widths).header(header).row_highlight_style(
        Style::default()
            .fg(theme.highlight_fg)
            .bg(highlight_bg)
            .add_modifier(Modifier::BOLD),
    );

    frame.render_stateful_widget(table, inner, &mut app.table_state);
}
