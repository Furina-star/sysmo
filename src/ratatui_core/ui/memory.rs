use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Sparkline},
};

use crate::ratatui_core::{app::App, ui::panel_block};

/// Number of bytes in one Gibibyte.
const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;

/// Render the Memory panel, including usage percentage and used/total GiB.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let theme = &app.theme;
    let block = panel_block("  Memory ", theme);

    // Get the safe inner rectangle inside the rounded border, then draw the frame.
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Split the inside of the Memory box into top and bottom.
    let [summary_area, graph_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(inner);

    render_summary(app, frame, summary_area);
    render_graph(app, frame, graph_area);
}

/// Renders the bold memory percentage and the "used / total GiB" readout.
fn render_summary(app: &App, frame: &mut Frame, area: Rect) {
    let theme = &app.theme;
    let mem = &app.snapshot.mem;

    let percent = mem.used_ratio() * 100.0;
    let usage_color = theme.level(percent);

    let used_gib = bytes_to_gib(mem.used);
    let total_gib = bytes_to_gib(mem.total);

    let lines = vec![
        Line::from(Span::styled(
            format!("{:.0}%", percent),
            Style::default()
                .fg(usage_color)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("{:.1} / {:.1} GiB", used_gib, total_gib),
            Style::default().fg(theme.dim),
        )),
    ];

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, area);
}

/// Converts raw bytes into Gibibytes.
fn bytes_to_gib(bytes: u64) -> f64 {
    bytes as f64 / BYTES_PER_GIB
}

/// Renders the memory usage history as a filled sparkline wave.
fn render_graph(app: &App, frame: &mut Frame, area: Rect) {
    // Convert our decimal history (f64) into whole numbers (u64) for Ratatui's Sparkline.
    let data: Vec<u64> = app
        .history
        .mem_used
        .iter()
        .map(|v| v.round() as u64)
        .collect();

    let sparkline = Sparkline::default()
        .data(&data)
        .max(100)
        .style(Style::default().fg(app.theme.accent));

    frame.render_widget(sparkline, area);
}
