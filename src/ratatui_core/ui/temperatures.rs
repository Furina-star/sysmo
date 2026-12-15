//! Renders the Temperatures panel with sensor labels, Celsius readings, and level bars.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{LineGauge, Paragraph},
};

use crate::{
    ratatui_core::{app::App, ui::panel_block},
    utils::theme::Theme,
};

/// Renders the Temperatures panel inside its layout rectangle.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let theme = app.theme;
    let panel_color = theme.panel_color(theme.accent);
    let block = panel_block("  Temperatures ", panel_color);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let temps = &app.snapshot.temps;
    let visible = (area.height as usize).min(temps.len());

    if visible == 0 {
        let msg = Paragraph::new("No temperature sensors").style(Style::default().fg(theme.dim));
        frame.render_widget(msg, inner);
        return;
    }

    let rows = Layout::vertical(vec![Constraint::Length(1); visible]).split(inner);

    for (sensor, &row_area) in temps.iter().zip(rows.iter()) {
        let ratio = (f64::from(sensor.temp_c) / 100.0).clamp(0.0, 1.0);
        let bar_color = temp_color(&theme, sensor.temp_c);
        let label = format!(" {:<14} {:>3.0}°C ", sensor.label, sensor.temp_c);

        let gauge = LineGauge::default()
            .ratio(ratio)
            .label(label)
            .filled_symbol("━")
            .unfilled_symbol("─")
            .filled_style(Style::default().fg(bar_color))
            .unfilled_style(Style::default().fg(theme.dim));

        frame.render_widget(gauge, row_area);
    }
}

/// Picks a color for Celsius readings using theme thresholds.
fn temp_color(theme: &Theme, temp_c: f32) -> Color {
    theme.level(f64::from(temp_c))
}
