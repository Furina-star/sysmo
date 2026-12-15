//! Renders the Memory panel with RAM/Swap readouts and a right-anchored 0-100% HalfBlock gradient graph.

use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::{
    ratatui_core::{app::App, ui::panel_block},
    utils::theme::Theme,
};

/// Number of bytes in one Gibibyte.
const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;

/// Render the Memory panel, including usage percentage and used/total GiB.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let panel_color = app.theme.panel_color(Theme::PANEL_MEMORY);
    let block = panel_block("  Memory ", panel_color);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [summary_area, graph_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(inner);

    render_summary(app, frame, summary_area, panel_color);
    render_graph(app, frame, graph_area, panel_color);
}

/// Renders the bold memory percentage and the "used / total GiB" readout.
fn render_summary(app: &App, frame: &mut Frame, area: Rect, panel_color: Color) {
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
            Style::default().fg(panel_color),
        )),
    ];

    if mem.swap_total > 0 && area.width >= 34 {
        let [left_area, swap_area] =
            Layout::horizontal([Constraint::Min(18), Constraint::Length(22)]).areas(area);
        frame.render_widget(Paragraph::new(lines), left_area);

        let swap_pct = mem.swap_ratio() * 100.0;
        let swap_lines = vec![
            Line::from(Span::styled(
                format!(
                    "Swap {:.1} / {:.1} GiB ",
                    bytes_to_gib(mem.swap_used),
                    bytes_to_gib(mem.swap_total)
                ),
                Style::default().fg(theme.dim),
            )),
            Line::from(Span::styled(
                format!("Swap {:.0}% ", swap_pct),
                Style::default().fg(theme.level(swap_pct)),
            )),
        ];
        let swap = Paragraph::new(swap_lines).alignment(Alignment::Right);
        frame.render_widget(swap, swap_area);
    } else {
        frame.render_widget(Paragraph::new(lines), area);
    }
}

/// Converts raw bytes into Gibibytes.
fn bytes_to_gib(bytes: u64) -> f64 {
    bytes as f64 / BYTES_PER_GIB
}

/// Renders the memory usage history as a true 0–100% HalfBlock gradient area graph.
fn render_graph(app: &App, frame: &mut Frame, area: Rect, panel_color: Color) {
    let values: Vec<f64> = app.history.mem_used.iter().copied().collect();

    let surface = match app.theme.surface {
        Color::Rgb(_, _, _) => app.theme.surface,
        _ => Color::Rgb(24, 18, 38),
    };

    let graph = AreaGraph {
        values: &values,
        y_max: 100.0,
        accent: panel_color,
        surface,
        guide: app.theme.dim,
    };

    frame.render_widget(graph, area);
}

/// Custom HalfBlock area graph widget with a bright top ridge and vertical RGB gradient fill.
struct AreaGraph<'a> {
    values: &'a [f64],
    y_max: f64,
    accent: Color,
    surface: Color,
    guide: Color,
}

impl AreaGraph<'_> {
    /// Returns the color for a sub-pixel height `py` relative to the column's peak `top_py`.
    fn color_at(&self, py: u16, top_py: u16) -> Option<Color> {
        if py > top_py {
            None
        } else if py == top_py {
            Some(self.accent)
        } else {
            let ratio = py as f32 / top_py.max(1) as f32;
            Some(Theme::blend(self.surface, self.accent, 0.15 + 0.45 * ratio))
        }
    }
}

impl Widget for AreaGraph<'_> {
    /// Paints one column per sample right-anchored from left to right using '▀' and '▄'.
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        if area.height >= 3 {
            let mid_y = area.y + area.height / 2;
            for col in 0..area.width {
                buf[(area.x + col, mid_y)].set_char('┄').set_fg(self.guide);
            }
        }

        if self.values.is_empty() {
            return;
        }

        // Each terminal row holds 2 vertical sub-pixels.
        let sub_h = area.height * 2;

        // Keep only the most recent samples and flush them against the right edge.
        let visible_len = self.values.len().min(area.width as usize);
        let start = self.values.len() - visible_len;
        let visible = &self.values[start..];
        let col_offset = area.width.saturating_sub(visible.len() as u16);

        for (col, &val) in visible.iter().enumerate() {
            let norm = (val / self.y_max).clamp(0.0, 1.0);
            let top_py = (norm * f64::from(sub_h - 1)).round() as u16;

            for row in 0..area.height {
                // Convert top-down screen row into bottom-up sub-pixel coordinates.
                let lower_py = (area.height - 1 - row) * 2;
                let upper_py = lower_py + 1;

                let upper = self.color_at(upper_py, top_py);
                let lower = self.color_at(lower_py, top_py);
                let cell = &mut buf[(area.x + col_offset + col as u16, area.y + row)];

                match (upper, lower) {
                    (Some(u), Some(l)) => {
                        cell.set_char('▀').set_fg(u).set_bg(l);
                    }
                    (Some(u), None) => {
                        cell.set_char('▀').set_fg(u);
                    }
                    (None, Some(l)) => {
                        cell.set_char('▄').set_fg(l);
                    }
                    (None, None) => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, atomic::AtomicU64, mpsc};

    use ratatui::{Terminal, backend::TestBackend};

    use super::{bytes_to_gib, render};
    use crate::{ratatui_core::app::App, sysinfo_core::model::sample, utils::theme::Theme};

    /// Verifies byte-to-GiB conversion at zero and whole-GiB boundaries.
    #[test]
    fn converts_bytes_to_gib() {
        assert_eq!(bytes_to_gib(0), 0.0);
        assert_eq!(bytes_to_gib(1 << 30), 1.0);
        assert_eq!(bytes_to_gib(16 << 30), 16.0);
    }

    /// Verifies Memory panel renders RAM percentage, GiB readout, and recorded history.
    #[test]
    fn renders_memory_readout_and_area_graph() {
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
        assert!(text.contains("Memory"));
        assert!(text.contains("38%"));
        assert!(text.contains("6.0 / 16.0 GiB"));
        assert!(text.contains("Swap 1.0 / 4.0 GiB"));
        assert!(text.contains("┄"));

        let buf = terminal.backend().buffer();
        // 1-sample fill should sit flush at the right inner edge (x = 47), not left edge (x = 2).
        assert_eq!(buf[(2, 7)].symbol(), " ");
        assert!(matches!(buf[(47, 7)].symbol(), "▀" | "▄"));
    }
}
