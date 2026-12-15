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
    let panel_color = theme.panel_color(Theme::PANEL_TEMPERATURES);
    let block = panel_block("  Temperatures ", panel_color);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let sensors: Vec<(&'static str, f32)> = app
        .snapshot
        .temps
        .iter()
        .filter_map(|t| friendly_label(&t.label).map(|name| (name, t.temp_c)))
        .collect();

    let visible = (area.height as usize).min(sensors.len());

    if visible == 0 {
        let msg = Paragraph::new("No temperature sensors").style(Style::default().fg(theme.dim));
        frame.render_widget(msg, inner);
        return;
    }

    let rows = Layout::vertical(vec![Constraint::Length(1); visible]).split(inner);

    for ((name, temp_c), &row_area) in sensors.iter().zip(rows.iter()) {
        let ratio = (f64::from(*temp_c) / 100.0).clamp(0.0, 1.0);
        let bar_color = temp_color(&theme, *temp_c);
        let label = format!(" {:<6} {:>3.0}°C ", name, temp_c);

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

/// Maps verbose `hwmon` sensor names to short, uniform labels.
fn friendly_label(raw: &str) -> Option<&'static str> {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("k10temp") || lower.contains("coretemp") || lower.contains("cpu") {
        Some("CPU")
    } else if lower.contains("amdgpu") || lower.contains("nvidia") || lower.contains("gpu") {
        Some("GPU")
    } else if lower.contains("nvme") {
        Some("SSD")
    } else if lower.contains("mt79") || lower.contains("iwlwifi") || lower.contains("wifi") {
        Some("Wi-Fi")
    } else {
        None
    }
}
