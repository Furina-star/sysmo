use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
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
    let theme = &app.theme;
    let block = panel_block("  Memory ", theme);

    // Get the safe inner rectangle inside the rounded border, then draw the frame.
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Split the inside of the Memory box into top and bottom.
    let [summary_area, graph_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(inner);

    render_summary(app, frame, summary_area);
    render_graph(app, frame, graph_area);
}

/// Renders the bold memory percentage and the "used / total GiB" readout.
fn render_summary(app: &App, frame: &mut Frame, area: Rect) {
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
            Style::default().fg(theme.dim),
        )),
    ];

    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, area);
}

/// Converts raw bytes into Gibibytes.
fn bytes_to_gib(bytes: u64) -> f64 {
    bytes as f64 / BYTES_PER_GIB
}

/// Renders the memory usage history as a smooth HalfBlock gradient area graph.
fn render_graph(app: &App, frame: &mut Frame, area: Rect) {
    let values: Vec<f64> = app.history.mem_used.iter().copied().collect();

    // Scale the Y-axis to the recent peak so steady RAM still shows a visible wave contour.
    let peak = values.iter().copied().fold(0.0_f64, f64::max);
    let y_max = (peak * 1.35).clamp(30.0, 100.0);

    let graph = AreaGraph {
        values: &values,
        y_max,
        accent: app.theme.accent,
        surface: app.theme.surface,
    };

    frame.render_widget(graph, area);
}

/// Custom HalfBlock area graph widget with a bright top ridge and vertical RGB gradient fill.
struct AreaGraph<'a> {
    values: &'a [f64],
    y_max: f64,
    accent: Color,
    surface: Color,
}

impl AreaGraph<'_> {
    /// Returns the color for a sub-pixel height `py` relative to the column's peak `top_py`.
    fn color_at(&self, py: u16, top_py: u16) -> Option<Color> {
        if py > top_py {
            None
        } else if py == top_py {
            Some(self.accent)
        } else {
            // Fade from darker near the bottom (0.12) to brighter just under the ridge (0.44).
            let ratio = py as f32 / top_py.max(1) as f32;
            Some(Theme::blend(self.surface, self.accent, 0.12 + 0.32 * ratio))
        }
    }

    /// Linearly resamples `self.values` to find the value at screen column `col`.
    fn sample_at(&self, col: u16, width: u16) -> f64 {
        if self.values.len() == 1 || width <= 1 {
            return *self.values.last().unwrap_or(&0.0);
        }
        let t = f64::from(col) / f64::from(width - 1);
        let pos = t * (self.values.len() - 1) as f64;
        let lo = pos.floor() as usize;
        let hi = (lo + 1).min(self.values.len() - 1);
        let frac = pos - lo as f64;
        self.values[lo] + (self.values[hi] - self.values[lo]) * frac
    }
}

impl Widget for AreaGraph<'_> {
    /// Paints the area graph directly into Ratatui's terminal cell buffer using '▀' and '▄'.
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 || self.values.is_empty() {
            return;
        }

        // Each terminal row holds 2 vertical sub-pixels.
        let sub_h = area.height * 2;

        for col in 0..area.width {
            let val = self.sample_at(col, area.width);
            let norm = (val / self.y_max).clamp(0.0, 1.0);
            let top_py = (norm * f64::from(sub_h - 1)).round() as u16;

            for row in 0..area.height {
                // Convert top-down screen row into bottom-up sub-pixel coordinates.
                let lower_py = (area.height - 1 - row) * 2;
                let upper_py = lower_py + 1;

                let upper = self.color_at(upper_py, top_py);
                let lower = self.color_at(lower_py, top_py);
                let cell = &mut buf[(area.x + col, area.y + row)];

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