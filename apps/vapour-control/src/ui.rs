use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;
use vapour_core::arch::BUILDING_BLOCKS;
use vapour_core::theme::{hex_to_rgb, THEMES};

use crate::{CcApp, CATEGORIES, COMPOSITORS};

fn rgb(hex: &str) -> Color {
    let (r, g, b) = hex_to_rgb(hex);
    Color::Rgb(r, g, b)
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

pub fn render(app: &CcApp, f: &mut Frame) {
    let pal = &THEMES[app.theme_idx];
    let (bg, surface, fg) = (rgb(pal.bg), rgb(pal.surface), rgb(pal.fg));
    let (accent, accent_fg, border) = (
        rgb(pal.accent),
        rgb(pal.accent_fg),
        rgb(pal.border_unfocused),
    );

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(14),
            Constraint::Length(2),
        ])
        .split(f.area());

    // Clean, calm header — no ALL CAPS or technical readout clutter
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "  VapourOS Settings",
            Style::default().fg(fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("   ·   {}", CATEGORIES[app.cat].label),
            Style::default().fg(accent),
        ),
    ]))
    .style(Style::default().bg(surface))
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(border)),
    );
    f.render_widget(header, outer[0]);

    // Single crisp vertical divider between sidebar and content (no nested boxes)
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(22), Constraint::Min(44)])
        .split(outer[1]);

    let cat_items: Vec<ListItem> = CATEGORIES
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let style = if i == app.cat {
                Style::default()
                    .bg(accent)
                    .fg(accent_fg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg)
            };
            ListItem::new(format!("  {} ", c.label)).style(style)
        })
        .collect();
    let sidebar = List::new(cat_items).block(
        Block::default()
            .borders(Borders::RIGHT)
            .style(Style::default().bg(surface).fg(fg))
            .border_style(Style::default().fg(border)),
    );
    f.render_widget(sidebar, body[0]);

    let content_area = Rect {
        x: body[1].x + 2,
        y: body[1].y + 1,
        width: body[1].width.saturating_sub(4),
        height: body[1].height.saturating_sub(2),
    };
    f.render_widget(Block::default().style(Style::default().bg(bg)), body[1]);

    match app.cat {
        0 => render_system(app, f, content_area, pal, accent),
        1 => render_appearance(app, f, content_area, fg, accent),
        2 => render_hardware(app, f, content_area, accent),
        3 => render_software(app, f, content_area, accent),
        4 => render_security(f, content_area, accent),
        5 => render_gaming(app, f, content_area, accent),
        _ => render_diagnostics(app, f, content_area, accent),
    }

    let footer = Paragraph::new(format!("  {}", app.status))
        .style(Style::default().bg(surface).fg(fg))
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(border)),
        );
    f.render_widget(footer, outer[2]);
}

fn render_system(
    app: &CcApp,
    f: &mut Frame,
    area: Rect,
    pal: &vapour_core::theme::ThemePalette,
    accent: Color,
) {
    let total_pkgs: usize = BUILDING_BLOCKS.iter().map(|b| b.packages.len()).sum();
    let lines = vec![
        Line::from("Your Computer").style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!("  System         {}", app.dossier.distro)),
        Line::from(format!("  Kernel         {}", app.dossier.kernel)),
        Line::from(format!(
            "  Memory         {} MiB",
            app.dossier.total_mem_mib
        )),
        Line::from(format!(
            "  Graphics       {}",
            app.dossier.gpu_vendors.join(", ")
        )),
        Line::from(format!(
            "  Secure Boot    {}",
            if app.dossier.uefi {
                "UEFI ready"
            } else {
                "Legacy BIOS"
            }
        )),
        Line::from(""),
        Line::from("Current Desktop")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!(
            "  Theme          {} ({})",
            pal.title,
            if app.wallpaper_mode == vapour_core::theme::WallpaperMode::Live {
                "Live wallpaper"
            } else {
                "Still wallpaper"
            }
        )),
        Line::from(format!(
            "  Bar position   {} · {}",
            app.geometry.bar_edge,
            bar_style_label(&app.geometry.bar_style)
        )),
        Line::from(format!(
            "  Corners        {}",
            corner_label(app.geometry.corner_radius)
        )),
        Line::from(format!("  Packages       {total_pkgs} curated system apps")),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_appearance(app: &CcApp, f: &mut Frame, area: Rect, fg: Color, accent: Color) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(10), Constraint::Min(8)])
        .split(area);

    let mut theme_items = vec![ListItem::new(
        Line::from("Choose a Theme")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
    )];
    theme_items.push(ListItem::new(""));
    for (i, t) in THEMES.iter().enumerate() {
        let mark = if i == app.theme_idx { "●" } else { "○" };
        let style = if i == app.theme_idx {
            Style::default().fg(accent).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(fg)
        };
        theme_items.push(
            ListItem::new(format!(
                "  {mark}  {:<12}  {}",
                t.title,
                if t.is_dark { "Dark" } else { "Light" }
            ))
            .style(style),
        );
    }
    f.render_widget(List::new(theme_items), chunks[0]);

    let g = &app.geometry;
    let lines = vec![
        Line::from("Desktop Style").style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!(
            "  Wallpaper      {}   (press m to switch)",
            if app.wallpaper_mode == vapour_core::theme::WallpaperMode::Live {
                "Live"
            } else {
                "Still"
            }
        )),
        Line::from(format!(
            "  Corners        {}   (press r to change)",
            corner_label(g.corner_radius)
        )),
        Line::from(format!(
            "  Bar position   {}   (press e to move)",
            g.bar_edge
        )),
        Line::from(format!(
            "  Bar style      {}   (press s to change)",
            bar_style_label(&g.bar_style)
        )),
        Line::from(format!(
            "  Font           {}   (press f to change)",
            g.font_family
        )),
        Line::from(format!(
            "  Right-click    {}   (press c to toggle)",
            if g.desktop_right_click { "On" } else { "Off" }
        )),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), chunks[1]);
}

fn render_hardware(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
    let lines = vec![
        Line::from("Display & Sound")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!(
            "  Desktop        {}   (Enter to switch)",
            COMPOSITORS[app.compositor_idx]
        )),
        Line::from("  Display safety Automatically reverts bad resolutions after 15 s"),
        Line::from("  Sound          PipeWire (speakers, headphones & Bluetooth)"),
        Line::from("  Wi-Fi          NetworkManager (prefers 5 GHz)"),
        Line::from("  Bluetooth      BlueZ ready"),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_software(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
    let mut lines = vec![
        Line::from(format!("Installed Apps ({} tracked)", app.inventory.len()))
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
    ];
    let start = app.inv_idx.saturating_sub(5);
    for (i, item) in app.inventory.iter().enumerate().skip(start).take(10) {
        let prefix = if i == app.inv_idx { "●" } else { " " };
        lines.push(Line::from(format!(
            "  {prefix}  {:<24} {}",
            item.name, item.version
        )));
    }
    if let Some(prev) = &app.cached_preview {
        lines.push(Line::from(""));
        if prev.blocked {
            lines.push(Line::from(
                "  Protected: required by the system and cannot be removed here.",
            ));
        } else if app.removing {
            lines.push(Line::from(format!(
                "  Type `{}` and press Enter to confirm: {}_",
                prev.component, app.remove_confirm
            )));
        } else {
            lines.push(Line::from("  Press x to preview safe removal."));
        }
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_security(f: &mut Frame, area: Rect, accent: Color) {
    let lines = vec![
        Line::from("Safety & Backups")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from("  Auto backups   Created before and after every system update"),
        Line::from("  Home folder    Kept separate so your files stay safe"),
        Line::from("  Boot rollback  Pick any recent snapshot from the boot menu"),
        Line::from("  Firewall       On by default (allows Steam LAN play)"),
        Line::from("  AppArmor       Active"),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_gaming(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
    let lines = vec![
        Line::from("Gaming Setup").style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!(
            "  Graphics       {}",
            app.dossier.gpu_vendors.join(", ")
        )),
        Line::from(format!(
            "  Memory limit   {}  (recommended: 2147483642)",
            app.dossier.max_map_count
        )),
        Line::from(format!(
            "  Fast sync      {}",
            if app.dossier.ntsync_present {
                "Ready (ntsync)"
            } else {
                "Not detected"
            }
        )),
        Line::from("  One-step setup vapourised --on-connect --profile gaming"),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_diagnostics(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
    let mut lines = vec![
        Line::from("Health Check").style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
    ];
    for c in &app.doctor_checks {
        let mark = if c.ok { "✓" } else { "!" };
        lines.push(Line::from(format!("  {mark}  {:<22} {}", c.name, c.detail)));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(
        "  AI Assistant: Grok by default · optional local models",
    ));
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}
