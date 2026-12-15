//! Renders the System panel with host metadata, live uptime, and distro artwork.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use super::distro_art;
use crate::{
    ratatui_core::{app::App, ui::panel_block},
    utils::theme::Theme,
};

/// Minimum width reserved for the 5 metadata rows before hiding artwork.
const MIN_INFO_WIDTH: u16 = 26;

/// Maximum byte size allowed for `~/.config/sysmo/art.txt`.
const MAX_CUSTOM_ART_BYTES: u64 = 64 * 1024;

/// Static host metadata collected once at startup for the System panel.
#[derive(Debug, Clone)]
pub struct SystemMeta {
    pub kernel: String,
    pub packages: String,
    pub shell: String,
    pub custom_art: Option<Vec<String>>,
}

impl SystemMeta {
    /// Collects kernel version, installed package count, shell, and optional custom art once.
    pub fn collect() -> Self {
        let kernel = sysinfo::System::kernel_version()
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "—".to_owned());

        Self {
            kernel,
            packages: detect_packages(),
            shell: detect_shell(),
            custom_art: load_custom_art(),
        }
    }
}

/// Renders the System panel inside its layout rectangle.
pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let panel_color = app.theme.panel_color(Theme::PANEL_SYSTEM);
    let block = panel_block("  System ", panel_color);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let os = format_os(&app.snapshot.sys.os);
    let uptime = format_uptime(app.snapshot.sys.uptime_in_secs);

    let lines = vec![
        info_row("OS", os, panel_color),
        info_row("Kernel", &app.sys_meta.kernel, panel_color),
        info_row("Uptime", &uptime, panel_color),
        info_row("Packages", &app.sys_meta.packages, panel_color),
        info_row("Shell", &app.sys_meta.shell, panel_color),
    ];

    if let Some(custom) = app.sys_meta.custom_art.as_deref() {
        render_with_art(frame, inner, lines, custom, panel_color);
    } else {
        let art = distro_art::for_os(&app.snapshot.sys.os);
        render_with_art(frame, inner, lines, art, panel_color);
    }
}

/// Renders the metadata rows alongside artwork when `inner` is large enough.
fn render_with_art<T: AsRef<str>>(
    frame: &mut Frame,
    inner: Rect,
    info_lines: Vec<Line<'static>>,
    art: &[T],
    color: Color,
) {
    let (art_w, _) = art_dimensions(art);

    if should_show_art(inner, art_w) {
        let [info_area, art_area] = Layout::horizontal([
            Constraint::Min(MIN_INFO_WIDTH),
            Constraint::Length(art_w + 4),
        ])
        .areas(inner);

        frame.render_widget(Paragraph::new(info_lines), info_area);
        render_art(frame, art_area, art, color);
    } else {
        frame.render_widget(Paragraph::new(info_lines), inner);
    }
}

/// Computes the `(width, height)` bounding box of an ASCII art slice.
fn art_dimensions<T: AsRef<str>>(lines: &[T]) -> (u16, u16) {
    let width = lines
        .iter()
        .map(|l| l.as_ref().chars().count())
        .max()
        .unwrap_or(0)
        .min(u16::MAX as usize) as u16;
    let height = lines.len().min(u16::MAX as usize) as u16;
    (width, height)
}

/// Checks whether the inner panel area can cleanly fit both metadata and artwork.
fn should_show_art(inner: Rect, art_w: u16) -> bool {
    inner.width >= MIN_INFO_WIDTH + art_w + 4 && inner.height >= 5
}

/// Centers and renders ASCII artwork left-aligned inside `area` to preserve line spacing.
fn render_art<T: AsRef<str>>(frame: &mut Frame, area: Rect, lines: &[T], color: Color) {
    let (art_w, art_h) = art_dimensions(lines);
    let centered = Rect {
        x: area.x + area.width.saturating_sub(art_w) / 2,
        y: area.y + area.height.saturating_sub(art_h) / 2,
        width: art_w.min(area.width),
        height: art_h.min(area.height),
    };

    let styled_lines: Vec<Line<'_>> = lines
        .iter()
        .map(|line| Line::from(Span::styled(line.as_ref(), Style::default().fg(color))))
        .collect();

    frame.render_widget(Paragraph::new(styled_lines), centered);
}

/// Resolves `$XDG_CONFIG_HOME/sysmo/art.txt` or `~/.config/sysmo/art.txt`.
fn art_config_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("sysmo").join("art.txt"));
    }

    std::env::var("HOME")
        .ok()
        .filter(|h| !h.is_empty())
        .map(|home| PathBuf::from(home).join(".config/sysmo/art.txt"))
}

/// Loads custom ASCII artwork from the user's config directory if present.
fn load_custom_art() -> Option<Vec<String>> {
    art_config_path().and_then(|path| load_custom_art_from_path(&path))
}

/// Reads and parses custom ASCII art from `path`, ignoring oversized or empty files.
fn load_custom_art_from_path(path: &Path) -> Option<Vec<String>> {
    let meta = fs::metadata(path).ok()?;
    if meta.len() > MAX_CUSTOM_ART_BYTES {
        return None;
    }

    let contents = fs::read_to_string(path).ok()?;
    parse_custom_art(&contents)
}

/// Normalizes custom art lines while keeping leading alignment spaces and internal blank lines.
fn parse_custom_art(contents: &str) -> Option<Vec<String>> {
    let mut lines: Vec<String> = contents.lines().map(|l| l.trim_end().to_owned()).collect();

    while lines.first().is_some_and(|l| l.is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }

    (!lines.is_empty()).then_some(lines)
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

/// Cleans `sysinfo` OS strings like `"Linux (Arch Linux rolling)"` for display.
fn format_os(raw: &str) -> &str {
    if raw.is_empty() {
        return "—";
    }

    if let Some(inner) = raw
        .strip_prefix("Linux (")
        .and_then(|s| s.strip_suffix(')'))
    {
        return inner.strip_suffix(" rolling").unwrap_or(inner);
    }

    raw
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

/// Counts installed packages via fast package-database reads before falling back to `rpm`.
fn detect_packages() -> String {
    if let Ok(entries) = fs::read_dir("/var/lib/pacman/local") {
        let count = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|ft| ft.is_dir()))
            .count();
        if count > 0 {
            return format!("{count} (pacman)");
        }
    }

    if let Ok(contents) = fs::read_to_string("/var/lib/dpkg/status") {
        let count = count_dpkg_status(&contents);
        if count > 0 {
            return format!("{count} (dpkg)");
        }
    }

    if let Ok(contents) = fs::read_to_string("/lib/apk/db/installed") {
        let count = count_apk_installed(&contents);
        if count > 0 {
            return format!("{count} (apk)");
        }
    }

    if Path::new("/var/lib/rpm").exists()
        && let Ok(output) = Command::new("rpm").arg("-qa").output()
        && output.status.success()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let count = stdout.lines().filter(|l| !l.trim().is_empty()).count();
        if count > 0 {
            return format!("{count} (rpm)");
        }
    }

    "—".to_owned()
}

/// Counts installed packages in `/var/lib/dpkg/status`.
fn count_dpkg_status(contents: &str) -> usize {
    contents
        .lines()
        .filter(|line| *line == "Status: install ok installed")
        .count()
}

/// Counts installed packages in `/lib/apk/db/installed`.
fn count_apk_installed(contents: &str) -> usize {
    contents
        .lines()
        .filter(|line| line.starts_with("P:"))
        .count()
}

/// Detects the user's `$SHELL` name and version when supported.
fn detect_shell() -> String {
    let Ok(raw) = std::env::var("SHELL") else {
        return "—".to_owned();
    };
    let Some(name) = Path::new(&raw).file_name().and_then(|n| n.to_str()) else {
        return "—".to_owned();
    };
    if name.is_empty() {
        return "—".to_owned();
    }

    if matches!(name, "zsh" | "bash" | "fish" | "nu" | "elvish")
        && let Ok(output) = Command::new(&raw).arg("--version").output()
        && output.status.success()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Some(ver) = parse_shell_version(name, &stdout) {
            return format!("{name} {ver}");
        }
    }

    name.to_owned()
}

/// Extracts a clean version number from a shell's `--version` output.
fn parse_shell_version(name: &str, stdout: &str) -> Option<String> {
    let line = stdout.lines().next()?.trim();
    if line.is_empty() {
        return None;
    }

    match name {
        "bash" => {
            let after = line.split_once("version ")?.1;
            let token = after.split_whitespace().next()?;
            let ver = token.split('(').next()?.trim();
            (!ver.is_empty()).then(|| ver.to_owned())
        }
        "fish" => {
            let after = line.split_once("version ")?.1;
            let token = after.split_whitespace().next()?;
            let ver = token.trim_end_matches(|c: char| !c.is_alphanumeric());
            (!ver.is_empty()).then(|| ver.to_owned())
        }
        _ => {
            let token = line
                .split_whitespace()
                .find(|t| t.chars().next().is_some_and(|c| c.is_ascii_digit()))?;
            let ver = token.trim_end_matches(|c: char| !c.is_alphanumeric());
            (!ver.is_empty()).then(|| ver.to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use ratatui::layout::Rect;

    use super::{
        art_dimensions, count_apk_installed, count_dpkg_status, format_os, format_uptime,
        load_custom_art_from_path, parse_custom_art, parse_shell_version, should_show_art,
    };

    /// Verifies uptime formatting across minute, hour, and day boundaries.
    #[test]
    fn formats_uptime_ranges() {
        assert_eq!(format_uptime(0), "0m");
        assert_eq!(format_uptime(59), "0m");
        assert_eq!(format_uptime(60), "1m");
        assert_eq!(format_uptime(4_320), "1h 12m");
        assert_eq!(format_uptime(93_780), "1d 2h 3m");
    }

    /// Verifies OS string unwrapping and empty fallback.
    #[test]
    fn formats_os_names() {
        assert_eq!(format_os(""), "—");
        assert_eq!(format_os("Linux (Arch Linux rolling)"), "Arch Linux");
        assert_eq!(format_os("NixOS 24.05"), "NixOS 24.05");
    }

    /// Verifies version extraction for supported shells and fallback cases.
    #[test]
    fn parses_shell_versions() {
        assert_eq!(
            parse_shell_version("zsh", "zsh 5.9 (x86_64-pc-linux-gnu)"),
            Some("5.9".to_owned())
        );
        assert_eq!(
            parse_shell_version("bash", "GNU bash, version 5.2.37(1)-release"),
            Some("5.2.37".to_owned())
        );
        assert_eq!(
            parse_shell_version("fish", "fish, version 4.0.2"),
            Some("4.0.2".to_owned())
        );
        assert_eq!(parse_shell_version("sh", ""), None);
        assert_eq!(parse_shell_version("nu", "nushell"), None);
    }

    /// Verifies dpkg and apk installed-package line counters.
    #[test]
    fn counts_dpkg_and_apk_packages() {
        let dpkg = "\
Package: bash
Status: install ok installed

Package: oldpkg
Status: deinstall ok config-files

Package: zsh
Status: install ok installed
";
        assert_eq!(count_dpkg_status(dpkg), 2);

        let apk = "\
C:Q1abc
P:alpine-baselayout
V:3.6.5-r0

C:Q1def
P:busybox
V:1.36.1-r29
";
        assert_eq!(count_apk_installed(apk), 2);
    }

    /// Verifies artwork hides when the panel width or height is too small.
    #[test]
    fn hides_art_when_panel_too_narrow() {
        assert!(!should_show_art(Rect::new(0, 0, 30, 8), 14));
        assert!(!should_show_art(Rect::new(0, 0, 50, 4), 14));
        assert!(should_show_art(Rect::new(0, 0, 50, 8), 14));
    }

    /// Verifies custom art trimming preserves leading alignment and falls back when blank.
    #[test]
    fn parses_custom_art_and_falls_back_on_blank() {
        assert_eq!(parse_custom_art(""), None);
        assert_eq!(parse_custom_art("   \n\t\n  "), None);

        let raw = "\n   \n  /\\   \n\n /__\\  \n   \n";
        assert_eq!(
            parse_custom_art(raw),
            Some(vec!["  /\\".to_owned(), "".to_owned(), " /__\\".to_owned()])
        );
    }

    /// Verifies custom art loading from a file path and missing-path fallback.
    #[test]
    fn loads_custom_art_from_file() {
        let unique = format!("sysmo_custom_art_test_{}.txt", std::process::id());
        let path = std::env::temp_dir().join(unique);
        fs::write(&path, "\n  /\\\n /  \\\n\n").expect("write temp art file");

        let loaded = load_custom_art_from_path(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(loaded, Some(vec!["  /\\".to_owned(), " /  \\".to_owned()]));
        assert_eq!(load_custom_art_from_path(&path), None);
    }

    /// Verifies art dimensions work for both static `&str` slices and owned `String` lines.
    #[test]
    fn art_dimensions_handles_borrowed_and_owned() {
        let static_art = ["  /\\", " /__\\"];
        let owned_art = vec!["  /\\".to_owned(), " /__\\".to_owned()];

        assert_eq!(art_dimensions(&static_art), (5, 2));
        assert_eq!(art_dimensions(&owned_art), (5, 2));
    }
}
