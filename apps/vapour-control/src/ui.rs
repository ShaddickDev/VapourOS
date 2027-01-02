use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;
use vapour_core::arch::BUILDING_BLOCKS;
use vapour_core::theme::{hex_to_rgb, ThemePalette, WallpaperMode, THEMES};

use crate::{CcApp, COMPOSITORS, SECTIONS};

#[derive(Clone, Copy)]
struct UiColors {
    bg: Color,
    surface: Color,
    fg: Color,
    muted: Color,
    accent: Color,
    accent_fg: Color,
    border: Color,
}

fn rgb(hex: &str) -> Color {
    let (r, g, b) = hex_to_rgb(hex);
    Color::Rgb(r, g, b)
}

fn blend(a: Color, b: Color, t: f32) -> Color {
    if let (Color::Rgb(ar, ag, ab), Color::Rgb(br, bg, bb)) = (a, b) {
        let mix = |x: u8, y: u8| -> u8 {
            ((x as f32) * (1.0 - t) + (y as f32) * t)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Color::Rgb(mix(ar, br), mix(ag, bg), mix(ab, bb))
    } else {
        a
    }
}

impl UiColors {
    fn from_theme(pal: &ThemePalette) -> Self {
        let fg = rgb(pal.fg);
        let bg = rgb(pal.bg);
        Self {
            bg,
            surface: rgb(pal.surface),
            fg,
            muted: blend(fg, bg, 0.42),
            accent: rgb(pal.accent),
            accent_fg: rgb(pal.accent_fg),
            border: rgb(pal.border_unfocused),
        }
    }
}

fn on_off(v: bool) -> &'static str {
    if v {
        "On"
    } else {
        "Off"
    }
}

fn corner_label(r: u16) -> &'static str {
    match r {
        0 => "Sharp",
        1..=4 => "Crisp",
        _ => "Soft",
    }
}

fn bar_style_label(s: &str) -> &'static str {
    match s {
        "flush" => "Full width",
        "segmented" => "Floating",
        _ => "Docked",
    }
}

fn wallpaper_mode_label(mode: WallpaperMode) -> &'static str {
    if mode == WallpaperMode::Live {
        "Live"
    } else {
        "Still"
    }
}

fn gpu_label(vendors: &[String]) -> String {
    if vendors.is_empty() {
        "Not detected".to_string()
    } else {
        vendors.join(", ")
    }
}

fn compositor_label(idx: usize) -> &'static str {
    COMPOSITORS.get(idx).copied().unwrap_or(COMPOSITORS[0])
}

fn heading(title: &'static str, c: UiColors) -> Line<'static> {
    Line::from(Span::styled(
        title,
        Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
    ))
}

fn divider(width: u16, c: UiColors) -> Line<'static> {
    let len = (width as usize).clamp(8, 68);
    Line::from(Span::styled("─".repeat(len), Style::default().fg(c.border)))
}

fn row(
    label: &'static str,
    value: impl Into<String>,
    key: &'static str,
    c: UiColors,
) -> Line<'static> {
    let mut spans = vec![
        Span::styled(format!("  {label:<16}"), Style::default().fg(c.muted)),
        Span::styled(value.into(), Style::default().fg(c.fg)),
    ];
    if !key.is_empty() {
        spans.push(Span::styled(
            format!("   [{key}]"),
            Style::default().fg(c.muted),
        ));
    }
    Line::from(spans)
}

fn note_line(text: &'static str, c: UiColors) -> Line<'static> {
    Line::from(Span::styled(
        format!("  {text}"),
        Style::default().fg(c.muted),
    ))
}

/// Renders the flat, searchable `VapourOS Settings` interface.
pub fn render(app: &CcApp, f: &mut Frame) {
    let pal = THEMES.get(app.theme_idx).unwrap_or(&THEMES[0]);
    let c = UiColors::from_theme(pal);
    let active_label = SECTIONS.get(app.cat).map(|s| s.label).unwrap_or("Settings");

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(2),
        ])
        .split(f.area());

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "  VapourOS Settings",
            Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("   ·   {active_label}"),
            Style::default().fg(c.muted),
        ),
    ]))
    .style(Style::default().bg(c.surface))
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(c.border)),
    );
    f.render_widget(header, outer[0]);

    let sidebar_width = if outer[1].width < 60 { 18 } else { 24 }.min(outer[1].width);
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(sidebar_width), Constraint::Min(0)])
        .split(outer[1]);

    render_sidebar(app, f, body[0], c);

    let pad_x = 3.min(body[1].width / 2);
    let pad_y = 1.min(body[1].height / 2);
    let content = Rect {
        x: body[1].x + pad_x,
        y: body[1].y + pad_y,
        width: body[1].width.saturating_sub(pad_x * 2),
        height: body[1].height.saturating_sub(pad_y * 2),
    };
    f.render_widget(Block::default().style(Style::default().bg(c.bg)), body[1]);

    let content_split = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(content);

    match app.cat {
        0 => render_system(app, f, content_split[0], pal, c),
        1 => render_appearance(app, f, content_split[0], c),
        2 => render_bar_dock(app, f, content_split[0], c),
        3 => render_effects(app, f, content_split[0], c),
        4 => render_display_sound(app, f, content_split[0], c),
        5 => render_input(app, f, content_split[0], c),
        6 => render_apps(app, f, content_split[0], c),
        7 => render_safety(f, content_split[0], c),
        8 => render_gaming(app, f, content_split[0], c),
        _ => render_ai(app, f, content_split[0], c),
    }

    let source_path = if app.cat == 9 {
        "Config: ~/.config/vapour/ai.toml"
    } else {
        "Config: ~/.config/vapour/  ·  live-synced"
    };
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            source_path,
            Style::default().fg(c.muted),
        ))),
        content_split[1],
    );

    let footer = Paragraph::new(format!("  {}", app.status))
        .style(Style::default().bg(c.surface).fg(c.fg))
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(c.border)),
        );
    f.render_widget(footer, outer[2]);
}

fn render_sidebar(app: &CcApp, f: &mut Frame, area: Rect, c: UiColors) {
    let block = Block::default()
        .borders(Borders::RIGHT)
        .style(Style::default().bg(c.surface).fg(c.fg))
        .border_style(Style::default().fg(c.border));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(0)])
        .split(inner);

    let search_line = if app.searching {
        Line::from(Span::styled(
            format!("  / {}_", app.search_query),
            Style::default().fg(c.accent),
        ))
    } else if !app.search_query.is_empty() {
        Line::from(Span::styled(
            format!("  / {}", app.search_query),
            Style::default().fg(c.fg),
        ))
    } else {
        Line::from(Span::styled("  / Search...", Style::default().fg(c.muted)))
    };
    f.render_widget(
        Paragraph::new(search_line).block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(c.border)),
        ),
        parts[0],
    );

    let visible = app.filtered_sections();
    let items: Vec<ListItem> = if visible.is_empty() {
        vec![ListItem::new("  No matches").style(Style::default().fg(c.muted))]
    } else {
        visible
            .into_iter()
            .map(|i| {
                let label = SECTIONS[i].label;
                let style = if i == app.cat {
                    Style::default()
                        .bg(c.accent)
                        .fg(c.accent_fg)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(c.fg)
                };
                ListItem::new(format!("  {label} ")).style(style)
            })
            .collect()
    };
    f.render_widget(List::new(items), parts[1]);
}

fn render_system(app: &CcApp, f: &mut Frame, area: Rect, pal: &ThemePalette, c: UiColors) {
    let total_pkgs: usize = BUILDING_BLOCKS.iter().map(|b| b.packages.len()).sum();
    let lines = vec![
        heading("System", c),
        divider(area.width, c),
        row("OS", &app.dossier.distro, "", c),
        row("Kernel", &app.dossier.kernel, "", c),
        row(
            "Memory",
            format!("{} MiB", app.dossier.total_mem_mib),
            "",
            c,
        ),
        row("Graphics", gpu_label(&app.dossier.gpu_vendors), "", c),
        row(
            "Boot mode",
            if app.dossier.uefi {
                "UEFI"
            } else {
                "Legacy BIOS"
            },
            "",
            c,
        ),
        Line::from(""),
        heading("Current desktop", c),
        divider(area.width, c),
        row(
            "Theme",
            format!(
                "{} ({})",
                pal.title,
                wallpaper_mode_label(app.wallpaper_mode)
            ),
            "",
            c,
        ),
        row("Compositor", compositor_label(app.compositor_idx), "", c),
        row(
            "Bar",
            format!(
                "{} · {}",
                app.geometry.bar_edge,
                bar_style_label(&app.geometry.bar_style)
            ),
            "",
            c,
        ),
        row("AI mode", app.ai.mode.label(), "", c),
        row("Packages", format!("{total_pkgs} system packages"), "", c),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_appearance(app: &CcApp, f: &mut Frame, area: Rect, c: UiColors) {
    let list = vapour_core::theme::visible_themes(app.ai.ajax_enabled);
    let theme_height = (list.len() + 3).min(area.height as usize) as u16;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(theme_height), Constraint::Min(0)])
        .split(area);

    let mut items = vec![
        ListItem::new(heading("Theme", c)),
        ListItem::new(divider(area.width, c)),
    ];
    for (i, t) in list.iter().enumerate() {
        let mark = if i == app.theme_idx { "●" } else { "○" };
        let style = if i == app.theme_idx {
            Style::default().fg(c.accent).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(c.fg)
        };
        let suffix = if t.slug == "dionysus" {
            "Dark · Ajax"
        } else if t.is_dark {
            "Dark"
        } else {
            "Light"
        };
        items.push(ListItem::new(format!("  {mark}  {:<12}  {suffix}", t.title)).style(style));
    }
    f.render_widget(List::new(items), chunks[0]);

    let lines = vec![
        heading("Style", c),
        divider(area.width, c),
        row(
            "Wallpaper",
            wallpaper_mode_label(app.wallpaper_mode),
            "m",
            c,
        ),
        row("Corners", corner_label(app.geometry.corner_radius), "r", c),
        row("Font", &app.geometry.font_family, "f", c),
        row(
            "Right-click",
            on_off(app.geometry.desktop_right_click),
            "c",
            c,
        ),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), chunks[1]);
}

fn render_bar_dock(app: &CcApp, f: &mut Frame, area: Rect, c: UiColors) {
    let lines = vec![
        heading("Bar & Dock", c),
        divider(area.width, c),
        row("Bar position", &app.geometry.bar_edge, "e", c),
        row(
            "Bar style",
            bar_style_label(&app.geometry.bar_style),
            "s",
            c,
        ),
        row("Auto-hide bar", on_off(app.wc.bar_auto_hide), "h", c),
        row("Bottom dock", on_off(app.wc.dock_enabled), "d", c),
        row("24-hour clock", on_off(app.wc.clock_24h), "t", c),
        row("Pop-up OSD", on_off(app.wc.osd_enabled), "o", c),
        row("Lock blur", on_off(app.wc.lock_blur), "l", c),
        row(
            "Clipboard",
            format!("Last {} items", app.wc.clipboard_history),
            "",
            c,
        ),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_effects(app: &CcApp, f: &mut Frame, area: Rect, c: UiColors) {
    let lines = vec![
        heading("Windows & Effects", c),
        divider(area.width, c),
        row("Layout", &app.wc.layout, "w", c),
        row("Blur", on_off(app.wc.blur), "b", c),
        row("Shadows", on_off(app.wc.shadows), "s", c),
        row("Dim inactive", on_off(app.wc.dim_inactive), "d", c),
        row("Animations", &app.wc.animations, "a", c),
        row(
            "Window gaps",
            format!("{} / {} px", app.geometry.gaps_in, app.geometry.gaps_out),
            "g",
            c,
        ),
        row("Adaptive sync", &app.wc.vrr, "v", c),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_display_sound(app: &CcApp, f: &mut Frame, area: Rect, c: UiColors) {
    let lines = vec![
        heading("Display & Sound", c),
        divider(area.width, c),
        row(
            "Compositor",
            compositor_label(app.compositor_idx),
            "Enter",
            c,
        ),
        row("Night light", app.wc.night_light_label(), "n", c),
        row(
            "Display safety",
            "Reverts untested changes after 15 s",
            "",
            c,
        ),
        row("Audio", "PipeWire (speakers, headset & Bluetooth)", "", c),
        row("Wi-Fi", "NetworkManager (prefers 5 GHz)", "", c),
        row("Bluetooth", "BlueZ ready", "", c),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_input(app: &CcApp, f: &mut Frame, area: Rect, c: UiColors) {
    let lines = vec![
        heading("Mouse, Touchpad & Keyboard", c),
        divider(area.width, c),
        row("Pointer feel", &app.wc.mouse_accel, "a", c),
        row("Natural scroll", on_off(app.wc.natural_scroll), "n", c),
        row("Tap to click", on_off(app.wc.tap_to_click), "t", c),
        row("Key repeat", format!("{} / sec", app.wc.repeat_rate), "", c),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_apps(app: &CcApp, f: &mut Frame, area: Rect, c: UiColors) {
    let mut lines = vec![
        Line::from(Span::styled(
            format!("Installed Apps ({} tracked)", app.inventory.len()),
            Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
        )),
        divider(area.width, c),
    ];
    if app.inventory.is_empty() {
        lines.push(note_line("No tracked apps found.", c));
    } else {
        let reserved = if app.cached_preview.is_some() { 4 } else { 2 };
        let visible_rows = area.height.saturating_sub(reserved).clamp(1, 14) as usize;
        let start = app.inv_idx.saturating_sub(visible_rows / 2);
        for (i, item) in app
            .inventory
            .iter()
            .enumerate()
            .skip(start)
            .take(visible_rows)
        {
            let selected = i == app.inv_idx;
            let prefix = if selected { "●" } else { " " };
            let style = if selected {
                Style::default().fg(c.accent).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(c.fg)
            };
            lines.push(
                Line::from(format!("  {prefix}  {:<24} {}", item.name, item.version)).style(style),
            );
        }
    }
    if let Some(prev) = &app.cached_preview {
        lines.push(Line::from(""));
        if prev.blocked {
            lines.push(note_line("Protected: required by the system.", c));
        } else if app.removing {
            lines.push(Line::from(format!(
                "  Type `{}` and press Enter to confirm: {}_",
                prev.component, app.remove_confirm
            )));
        } else {
            lines.push(note_line("Press x to preview safe removal.", c));
        }
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_safety(f: &mut Frame, area: Rect, c: UiColors) {
    let lines = vec![
        heading("Safety & Backups", c),
        divider(area.width, c),
        row("Snapshots", "Before and after every system update", "", c),
        row(
            "Home folder",
            "Separate subvolume so files stay safe",
            "",
            c,
        ),
        row(
            "Rollback",
            "Pick a recent snapshot from the boot menu",
            "",
            c,
        ),
        row("Firewall", "On by default (Steam LAN allowed)", "", c),
        row("AppArmor", "Active", "", c),
        Line::from(""),
        heading("Admin tools (separate)", c),
        divider(area.width, c),
        note_line(
            "Disk installs and bootloader changes stay outside Settings:",
            c,
        ),
        row("Installer", "vapour-installer", "", c),
        row("Bootloader", "vprboot", "", c),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_gaming(app: &CcApp, f: &mut Frame, area: Rect, c: UiColors) {
    let lines = vec![
        heading("Gaming", c),
        divider(area.width, c),
        row("Graphics", gpu_label(&app.dossier.gpu_vendors), "", c),
        row(
            "Memory limit",
            format!("{}  (target: 2147483642)", app.dossier.max_map_count),
            "",
            c,
        ),
        row(
            "Fast sync",
            if app.dossier.ntsync_present {
                "Ready (ntsync)"
            } else {
                "Not detected"
            },
            "",
            c,
        ),
        row(
            "Setup command",
            "vapourised --on-connect --profile gaming",
            "",
            c,
        ),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_ai(app: &CcApp, f: &mut Frame, area: Rect, c: UiColors) {
    let key_status = if app.ai.sub_key_present() {
        "Connected"
    } else {
        "Not set"
    };
    let key_val = if app.ai.sub_api_key_env.trim().is_empty() {
        key_status.to_string()
    } else {
        format!("{key_status} ({})", app.ai.sub_api_key_env)
    };
    let lines = vec![
        heading("AI Assistant", c),
        divider(area.width, c),
        row("Mode", app.ai.mode.label(), "m", c),
        row("Local engine", &app.ai.local_runtime, "l", c),
        row("Local model", &app.ai.local_model, "", c),
        row(
            "Odysseus",
            format!(
                "{} · {}",
                on_off(app.ai.odysseus_enabled),
                app.ai.odysseus_endpoint
            ),
            "o",
            c,
        ),
        row(
            "Ajax model",
            format!("{} · {}", on_off(app.ai.ajax_enabled), app.ai.ajax_model),
            "j",
            c,
        ),
        row("Run code", app.ai.exec_mode_label(), "x", c),
        row(
            "Cloud / sub",
            format!("{} · {}", app.ai.sub_provider, app.ai.sub_model),
            "p",
            c,
        ),
        row("API key", key_val, "", c),
        row(
            "Microphone",
            format!("{} (off by default)", on_off(app.ai.voice_mic_enabled)),
            "",
            c,
        ),
        Line::from(""),
        note_line("Press Enter or a to auto-pick a local and cloud setup.", c),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}
