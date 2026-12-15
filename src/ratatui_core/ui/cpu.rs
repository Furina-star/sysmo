use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{LineGauge, Paragraph, Sparkline},
};

use crate::ratatui_core::{app::App, ui::panel_block};

/// Renders the CPU panel, including total usage and system load averages.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let theme = &app.theme;
    let block = panel_block("  CPU ", theme);

    // Get the safe inner rectangle inside the rounded border, then draw the frame.
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Split the inside of the CPU box into left and right.
    let [left_col, right_col] =
        Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)]).areas(inner);

    // Split the left column into top and bottom.
    let [summary_area, sparkline_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(left_col);

    render_summary(app, frame, summary_area);
    render_sparkline(app, frame, sparkline_area);
    render_cores(app, frame, right_col);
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

/// Renders the CPU usage history as a vertical bar sparkline.
fn render_sparkline(app: &App, frame: &mut Frame, area: Rect) {
    let data: Vec<u64> = app
        .history
        .cpu_total
        .iter()
        .map(|v| v.round() as u64)
        .collect();

    let sparkline = Sparkline::default()
        .data(&data)
        .max(100)
        .style(Style::default().fg(app.theme.accent));

    frame.render_widget(sparkline, area);
}

/// Renders one horizontal LineGauge bar per CPU core that fits in the available height.
fn render_cores(app: &App, frame: &mut Frame, area: Rect) {
    let cores = &app.snapshot.cpu_cores_usage;
    let visible = (area.height as usize).min(cores.len());

    // Stop early if there are no core readings yet or no vertical space.
    if visible == 0 {
        return;
    }

    // Slice the right column into 1-line-tall rows, one for each visible core.
    let rows = Layout::vertical(vec![Constraint::Length(1); visible]).split(area);

    for (idx, (&usage, &row_area)) in cores.iter().zip(rows.iter()).enumerate() {
        let ratio = (f64::from(usage) / 100.0).clamp(0.0, 1.0);
        let bar_color = app.theme.level(f64::from(usage));
        let label = format!(" CPU{:<2} {:>3.0}% ", idx, usage);

        let gauge = LineGauge::default()
            .ratio(ratio)
            .label(label)
            .filled_symbol("█")
            .unfilled_symbol("░")
            .filled_style(Style::default().fg(bar_color))
            .unfilled_style(Style::default().fg(app.theme.dim));

        frame.render_widget(gauge, row_area);
    }
}
