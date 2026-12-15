//! Renders the CPU panel with total usage, load averages, sparkline history, and per-core gauges.

use crate::utils::theme::Theme;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{LineGauge, Paragraph, Sparkline},
};

use crate::ratatui_core::{app::App, ui::panel_block};

/// Renders the CPU panel, including total usage and system load averages.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let panel_color = app.theme.panel_color(Theme::PANEL_CPU);
    let block = panel_block("  CPU ", panel_color);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [left_col, right_col] =
        Layout::horizontal([Constraint::Percentage(65), Constraint::Percentage(35)]).areas(inner);

    let [summary_area, sparkline_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(left_col);

    render_summary(app, frame, summary_area, panel_color);
    render_sparkline(app, frame, sparkline_area, panel_color);
    render_cores(app, frame, right_col);
}

/// Renders the bold total CPU percentage and the 1m / 5m / 15m load averages.
fn render_summary(app: &App, frame: &mut Frame, area: Rect, panel_color: Color) {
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
            Style::default().fg(panel_color),
        )),
    ];

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, area);
}

/// Renders the CPU usage history as a vertical bar sparkline.
fn render_sparkline(app: &App, frame: &mut Frame, area: Rect, panel_color: Color) {
    let data: Vec<u64> = app
        .history
        .cpu_total
        .iter()
        .map(|v| v.round() as u64)
        .collect();

    let sparkline = Sparkline::default()
        .data(&data)
        .max(100)
        .style(Style::default().fg(panel_color));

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

    let rows = Layout::vertical(vec![Constraint::Length(1); visible]).split(area);

    for (idx, (&usage, &row_area)) in cores.iter().zip(rows.iter()).enumerate() {
        let ratio = (f64::from(usage) / 100.0).clamp(0.0, 1.0);
        let bar_color = app.theme.level(f64::from(usage));
        let label = format!(" CPU{:<2} {:>3.0}% ", idx, usage);

        let gauge = LineGauge::default()
            .ratio(ratio)
            .label(label)
            .filled_symbol("━")
            .unfilled_symbol("─")
            .filled_style(Style::default().fg(bar_color))
            .unfilled_style(Style::default().fg(app.theme.dim));

        frame.render_widget(gauge, row_area);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, atomic::AtomicU64, mpsc};

    use ratatui::{Terminal, backend::TestBackend};

    use super::render;
    use crate::{ratatui_core::app::App, sysinfo_core::model::sample, utils::theme::Theme};

    /// Joins every cell of a test terminal buffer into one searchable string.
    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    /// Verifies CPU panel renders total percentage, load averages, and per-core labels.
    #[test]
    fn renders_cpu_summary_and_core_bars() {
        let (tx, _rx) = mpsc::channel();
        let mut app = App::new(Theme::dark(), Arc::new(AtomicU64::new(1000)), tx);
        app.apply_snapshot(sample::snapshot());

        let mut terminal = Terminal::new(TestBackend::new(60, 10)).unwrap();
        terminal
            .draw(|frame| render(&app, frame, frame.area()))
            .unwrap();

        let text = buffer_text(&terminal);
        assert!(text.contains("CPU"));
        assert!(text.contains("9%"));
        assert!(text.contains("0.30 0.20 0.10"));
        assert!(text.contains("CPU0"));
    }

    /// Verifies CPU panel handles an empty snapshot and tiny rectangle without panicking.
    #[test]
    fn handles_empty_snapshot_and_tiny_area() {
        let (tx, _rx) = mpsc::channel();
        let app = App::new(Theme::dark(), Arc::new(AtomicU64::new(1000)), tx);

        let mut terminal = Terminal::new(TestBackend::new(12, 2)).unwrap();
        terminal
            .draw(|frame| render(&app, frame, frame.area()))
            .unwrap();
    }
}
