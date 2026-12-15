use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    symbols::Marker,
    text::{Line, Span},
    widgets::{Axis, Chart, Dataset, GraphType, Paragraph},
};

use crate::{
    ratatui_core::{app::App, ui::panel_block},
    sysinfo_core::history::HISTORY_LEN,
};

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

/// Renders the memory usage history as a smooth Braille line chart.
fn render_graph(app: &App, frame: &mut Frame, area: Rect) {
    // Pair each memory sample with its index (x = time step, y = percentage).
    let points: Vec<(f64, f64)> = app
        .history
        .mem_used
        .iter()
        .enumerate()
        .map(|(i, &val)| (i as f64, val))
        .collect();

    let dataset = Dataset::default()
        .marker(Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(app.theme.accent))
        .data(&points);

    let x_max = HISTORY_LEN.saturating_sub(1) as f64;
    let chart = Chart::new(vec![dataset])
        .x_axis(Axis::default().bounds([0.0, x_max]))
        .y_axis(Axis::default().bounds([0.0, 100.0]));

    frame.render_widget(chart, area);
}
