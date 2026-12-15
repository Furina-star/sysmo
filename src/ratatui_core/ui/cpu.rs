use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::ratatui_core::{app::App, ui::panel_block};

/// Renders the CPU panel, including total usage and system load averages.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let theme = &app.theme;
    let block = panel_block(" CPU ", theme);

    // Get the safe inner rectangle inside the rounded border, then draw the frame.
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Split the inside of the CPU box into left and right.
    let [left_col, _right_col] =
        Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)]).areas(inner);

    // Split the left column into top and bottom.
    let [summary_area, _sparkline_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(left_col);

    render_summary(app, frame, summary_area);
}

/// Renders the bold total CPU percentage and the 1m / 5m / 15m load averages.
fn render_summary(app: &App, frame: &mut Frame, area: Rect) {
    let theme = &app.theme;
    let total = app.snapshot.cpu_usage_total;
    let [load1, load5, load15] = app.snapshot.sys.load;

    // Pick green, yellow, or red based on how busy the CPU is.
    let usage_color = theme.level(f64::from(total));

    let lines = vec![
        Line::from(Span::styled(
            format!(" {:.0}%", total),
            Style::default()
                .fg(usage_color)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!(" ◆ {:.2} {:.2} {:.2}", load1, load5, load15),
            Style::default().fg(theme.dim),
        )),
    ];

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, area);
}
