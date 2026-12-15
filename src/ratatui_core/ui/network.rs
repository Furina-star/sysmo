//! Renders the Network panel with live upload/download rates and aggregate traffic sparkline.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Sparkline},
};

use crate::{
    ratatui_core::{app::App, ui::panel_block},
    sysinfo_core::model::is_loopback,
    utils::theme::Theme,
};

/// Renders the Network panel, including live upload/download rates and history graph.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let panel_color = app.theme.panel_color(Theme::PANEL_NETWORK);
    let block = panel_block(" 󰛳 Network ", panel_color);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [summary_area, sparkline_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(inner);

    render_summary(app, frame, summary_area, panel_color);
    render_sparkline(app, frame, sparkline_area, panel_color);
}

/// Renders the aggregate upload (TX) and download (RX) rates across non-loopback interfaces.
fn render_summary(app: &App, frame: &mut Frame, area: Rect, panel_color: Color) {
    let (rx_rate, tx_rate) = app
        .snapshot
        .nets
        .iter()
        .filter(|n| !is_loopback(&n.name))
        .fold((0u64, 0u64), |(rx, tx), n| {
            (rx.saturating_add(n.rx_rate), tx.saturating_add(n.tx_rate))
        });

    let lines = vec![
        Line::from(vec![
            Span::styled("▲ ", Style::default().fg(panel_color)),
            Span::styled(
                format_rate(tx_rate),
                Style::default()
                    .fg(panel_color)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("▼ ", Style::default().fg(panel_color)),
            Span::styled(
                format_rate(rx_rate),
                Style::default()
                    .fg(panel_color)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ];

    frame.render_widget(Paragraph::new(lines), area);
}

/// Formats a bytes-per-second rate into a human-readable string (B/s, KiB/s, MiB/s, GiB/s).
fn format_rate(bytes_per_sec: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;

    let rate = bytes_per_sec as f64;
    if rate >= GIB {
        format!("{:.1} GiB/s", rate / GIB)
    } else if rate >= MIB {
        format!("{:.1} MiB/s", rate / MIB)
    } else if rate >= KIB {
        format!("{:.1} KiB/s", rate / KIB)
    } else {
        format!("{} B/s", bytes_per_sec)
    }
}

/// Renders aggregatre netwoork traffic as an auto-scaling sparkline.
fn render_sparkline(app: &App, frame: &mut Frame, area: Rect, panel_color: Color) {
    let data: Vec<u64> = app
        .history
        .net_rx
        .iter()
        .zip(app.history.net_tx.iter())
        .map(|(&rx, &tx)| rx.saturating_add(tx))
        .collect();

    let sparkline = Sparkline::default()
        .data(&data)
        .style(Style::default().fg(panel_color));

    frame.render_widget(sparkline, area);
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, atomic::AtomicU64, mpsc};

    use ratatui::{Terminal, backend::TestBackend};

    use super::{format_rate, render};
    use crate::{ratatui_core::app::App, sysinfo_core::model::sample, utils::theme::Theme};

    /// Verifies network throughput formatting across B/s, KiB/s, MiB/s, and GiB/s.
    #[test]
    fn formats_network_rates_across_units() {
        assert_eq!(format_rate(0), "0 B/s");
        assert_eq!(format_rate(2048), "2.0 KiB/s");
        assert_eq!(format_rate(5 << 20), "5.0 MiB/s");
        assert_eq!(format_rate(3 << 30), "3.0 GiB/s");
    }

    /// Verifies Network panel aggregates non-loopback interfaces and excludes loopback traffic.
    #[test]
    fn renders_non_loopback_rates_only() {
        let (tx, _rx) = mpsc::channel();
        let mut app = App::new(Theme::dark(), Arc::new(AtomicU64::new(1000)), tx);
        app.apply_snapshot(sample::snapshot());

        let mut terminal = Terminal::new(TestBackend::new(50, 10)).unwrap();
        terminal
            .draw(|frame| render(&app, frame, frame.area()))
            .unwrap();

        let text: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(text.contains("Network"));
        assert!(text.contains("512.0 KiB/s"));
        assert!(text.contains("2.0 MiB/s"));
        assert!(!text.contains("102.0 MiB/s"));
    }
}
