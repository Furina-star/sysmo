//! Renders the Disk panel with aggregate space usage, per-mount gauges, and I/O sparkline.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{LineGauge, Paragraph, Sparkline},
};

use crate::{
    ratatui_core::{app::App, ui::panel_block},
    sysinfo_core::model::ratio,
    utils::theme::Theme,
};

/// Number of bytes in one Gibibyte.
const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;

/// Renders the Disk panel, including aggregate usage and per-mount progress bars.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let panel_color = app.theme.panel_color(Theme::PANEL_DISK);
    let block = panel_block(" 󰋊 Disk ", panel_color);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [left_col, right_col] =
        Layout::horizontal([Constraint::Percentage(65), Constraint::Percentage(35)]).areas(inner);

    let [summary_area, sparkline_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(left_col);

    render_summary(app, frame, summary_area, panel_color);
    render_mounts(app, frame, right_col);
    render_sparkline(app, frame, sparkline_area, panel_color);
}

/// Renders the aggregate disk usage percentage and total "used / total Gib" readout.
fn render_summary(app: &App, frame: &mut Frame, area: Rect, panel_color: Color) {
    let theme = &app.theme;

    // Sum used and total bytes across all reported disks.
    let total_used: u64 = app
        .snapshot
        .disks
        .iter()
        .fold(0u64, |acc, d| acc.saturating_add(d.used()));
    let total_space: u64 = app
        .snapshot
        .disks
        .iter()
        .fold(0u64, |acc, d| acc.saturating_add(d.total));

    let percent = ratio(total_used, total_space) * 100.0;
    let usage_color = theme.level(percent);

    let lines = vec![
        Line::from(Span::styled(
            format!("{:.0}%", percent),
            Style::default()
                .fg(usage_color)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!(
                "{:.1} / {:.1} GiB",
                bytes_to_gib(total_used),
                bytes_to_gib(total_space)
            ),
            Style::default().fg(panel_color),
        )),
    ];

    frame.render_widget(Paragraph::new(lines), area);
}

/// Renders one horizontal LineGauge bar per mounted disk that fits in the available height.
fn render_mounts(app: &App, frame: &mut Frame, area: Rect) {
    let disks = &app.snapshot.disks;
    let visible = (area.height as usize).min(disks.len());

    // Stop early if no disks are reported  yet or there is no vertical space.
    if visible == 0 {
        return;
    }

    let rows = Layout::vertical(vec![Constraint::Length(1); visible]).split(area);

    for (disk, &row_area) in disks.iter().zip(rows.iter()) {
        let used_ratio = disk.used_ratio();
        let percent = used_ratio * 100.0;
        let bar_color = app.theme.level(percent);

        // Fall back to the device name if a disk has a no mount path.
        let mount_name = if disk.mount.is_empty() {
            disk.name.as_str()
        } else {
            disk.mount.as_str()
        };
        let label = format!(" {:<10} {:>3.0}% ", mount_name, percent);

        let gauge = LineGauge::default()
            .ratio(used_ratio)
            .label(label)
            .filled_symbol("━")
            .unfilled_symbol("─")
            .filled_style(Style::default().fg(bar_color))
            .unfilled_style(Style::default().fg(app.theme.dim));

        frame.render_widget(gauge, row_area);
    }
}

/// Converts raw bytes into Gibibytes.
fn bytes_to_gib(bytes: u64) -> f64 {
    bytes as f64 / BYTES_PER_GIB
}

/// Renders aggregate disk read/write activity as an auto-scaling sparkline.
fn render_sparkline(app: &App, frame: &mut Frame, area: Rect, panel_color: Color) {
    let data: Vec<u64> = app.history.disk_io.iter().copied().collect();

    let sparkline = Sparkline::default()
        .data(&data)
        .style(Style::default().fg(panel_color));

    frame.render_widget(sparkline, area);
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, atomic::AtomicU64, mpsc};

    use ratatui::{Terminal, backend::TestBackend};

    use super::{bytes_to_gib, render};
    use crate::{ratatui_core::app::App, sysinfo_core::model::sample, utils::theme::Theme};

    /// Verifies raw byte counts convert cleanly into Gibibytes.
    #[test]
    fn converts_bytes_to_gib() {
        assert_eq!(bytes_to_gib(0), 0.0);
        assert_eq!(bytes_to_gib(500 << 30), 500.0);
    }

    /// Verifies Disk panel renders aggregate GiB usage and per-mount bars.
    #[test]
    fn renders_disk_summary_and_mount_gauge() {
        let (tx, _rx) = mpsc::channel();
        let mut app = App::new(Theme::dark(), Arc::new(AtomicU64::new(1000)), tx);
        app.apply_snapshot(sample::snapshot());

        let mut terminal = Terminal::new(TestBackend::new(60, 10)).unwrap();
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
        assert!(text.contains("Disk"));
        assert!(text.contains("60%"));
        assert!(text.contains("300.0 / 500.0 GiB"));
        assert!(text.contains("/"));
    }
}
