//! Renders the System panel with OS and uptime readouts.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::{
    ratatui_core::{app::App, ui::panel_block},
    utils::theme::Theme,
};

/// Renders the System panel inside its layout rectangle.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let panel_color = app.theme.panel_color(Theme::PANEL_SYSTEM);
    let block = panel_block("  System ", panel_color);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let os = if app.snapshot.sys.os.is_empty() {
        "—"
    } else {
        app.snapshot.sys.os.as_str()
    };
    let uptime = format_uptime(app.snapshot.sys.uptime_in_secs);

    let lines = vec![
        info_row("OS", os, panel_color),
        info_row("Uptime", &uptime, panel_color),
    ];

    frame.render_widget(Paragraph::new(lines), inner);
}

/// Formats one aligned label-value row for the System panel.
fn info_row(label: &str, value: &str, label_color: Color) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{label:<10}"),
            Style::default()
                .fg(label_color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(value.to_owned()),
    ])
}

/// Formats raw uptime seconds into compact days, hours, and minutes.
fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;

    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

#[cfg(test)]
mod tests {
    use super::format_uptime;

    /// Verifies uptime formatting across minute, hour, and day boundaries.
    #[test]
    fn formats_uptime_ranges() {
        assert_eq!(format_uptime(0), "0m");
        assert_eq!(format_uptime(59), "0m");
        assert_eq!(format_uptime(60), "1m");
        assert_eq!(format_uptime(4_320), "1h 12m");
        assert_eq!(format_uptime(93_780), "1d 2h 3m");
    }
}
