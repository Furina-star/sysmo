use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Sparkline},
};

use crate::{
    ratatui_core::{app::App, ui::panel_block},
    sysinfo_core::model::is_loopback,
};

/// Renders the Network panel, including live upload/download rates and history graph.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let theme = &app.theme;
    let block = panel_block(" 󰛳 Network ", theme);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [summary_area, sparkline_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(inner);

    render_summary(app, frame, summary_area);
    render_sparkline(app, frame, sparkline_area);
}

/// Renders the aggregate upload (TX) and download (RX) rates across non-loopback interfaces.
fn render_summary(app: &App, frame: &mut Frame, area: Rect) {
    let theme = &app.theme;

    // Sum download (rx) and upload (tx) bytes/s, skipping local loopback interfaces.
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
            Span::styled("▲ ", Style::default().fg(theme.tx)),
            Span::styled(
                format_rate(tx_rate),
                Style::default().fg(theme.tx).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("▼ ", Style::default().fg(theme.rx)),
            Span::styled(
                format_rate(rx_rate),
                Style::default().fg(theme.rx).add_modifier(Modifier::BOLD),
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
fn render_sparkline(app: &App, frame: &mut Frame, area: Rect) {
    let data: Vec<u64> = app
        .history
        .net_rx
        .iter()
        .zip(app.history.net_tx.iter())
        .map(|(&rx, &tx) | rx.saturating_add(tx))
        .collect();

    let sparkline = Sparkline::default()
        .data(&data)
        .style(Style::default().fg(app.theme.tx));

    frame.render_widget(sparkline, area);
}