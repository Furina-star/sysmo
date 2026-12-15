pub mod cpu;
pub mod splash;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, BorderType, Borders, Padding, Paragraph},
};

use crate::ratatui_core::app::App;
use crate::utils::theme::Theme;

/// Smallest terminal we lay out for.
pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;

pub fn render(app: &mut App, frame: &mut Frame) {
    let area = frame.area();

    // Guard against tiny terminal windows so boxes don't crush each other.
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let msg = Paragraph::new(format!(
            "Terminal too small ({}x{}), Minimum required: {}{}",
            area.width, area.height, MIN_WIDTH, MIN_HEIGHT
        ));
        frame.render_widget(msg, area);
        return;
    }

    // Slice the whole screen into 4 vertical rows.
    let [row_top, row_mid, row_bot, footer_area] = Layout::vertical([
        Constraint::Percentage(28),
        Constraint::Percentage(28),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);

    // SLice top row CPU (50%) | Memory (50%).
    let [cpu_area, mem_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(row_top);

    // Slice middle row Disc (50%) | Network (50%).
    let [disk_area, net_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(row_mid);

    // Slice bottom row Processes (65%) | Right Column (35%).
    let [proc_area, right_col] =
        Layout::horizontal([Constraint::Percentage(65), Constraint::Percentage(35)]).areas(row_bot);

    // Slice right columtn System (65%) /Temperatures (35%).
    let [sys_area, temp_area] =
        Layout::vertical([Constraint::Percentage(65), Constraint::Percentage(35)]).areas(right_col);

    // Draw empty rounded frames into every slice.
    let theme = &app.theme;
    cpu::render(app, frame, cpu_area);
    frame.render_widget(panel_block(" Memory ", theme), mem_area);
    frame.render_widget(panel_block(" Disk ", theme), disk_area);
    frame.render_widget(panel_block(" Network ", theme), net_area);
    frame.render_widget(panel_block(" Processes ", theme), proc_area);
    frame.render_widget(panel_block(" System ", theme), sys_area);
    frame.render_widget(panel_block(" Temperatures ", theme), temp_area);

    // Draw the 1-line placeholder footer.
    render_footer(frame, footer_area, theme);
}

/// Helper functions that builds a rounded, themed box wiith a title.
pub fn panel_block<'a>(title: &'a str, theme: &Theme) -> Block<'a> {
    Block::default()
        .title(title)
        .title_style(Style::default().fg(theme.accent))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.dim))
        .padding(Padding::uniform(1))
}

fn render_footer(frame: &mut Frame, area: Rect, theme: &Theme) {
    let footer = Paragraph::new(" ↑↓ Select   Enter Inspect   F9 Kill   F10 Quit ")
        .style(Style::default().fg(theme.dim));
    frame.render_widget(footer, area);
}
