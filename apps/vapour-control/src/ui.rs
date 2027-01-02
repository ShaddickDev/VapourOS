use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;
use vapour_core::arch::BUILDING_BLOCKS;
use vapour_core::theme::{hex_to_rgb, NERD_FONTS, THEMES};

use crate::{CcApp, CATEGORIES, COMPOSITORS};

fn rgb(hex: &str) -> Color {
    let (r, g, b) = hex_to_rgb(hex);
    Color::Rgb(r, g, b)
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
            Constraint::Length(3),
            Constraint::Min(14),
            Constraint::Length(3),
        ])
        .split(f.area());

    // YaST2-style crisp header bar
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "  VAPOUROS ADMINISTRATOR SETTINGS  ",
            Style::default()
                .bg(accent)
                .fg(accent_fg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(
                "  {}  |  {} · r={}px · {}  |  {}",
                app.dossier.hostname,
                pal.title,
                app.geometry.corner_radius,
                app.geometry.bar_edge,
                app.geometry.font_family
            ),
            Style::default().fg(fg),
        ),
    ]))
    .style(Style::default().bg(bg))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border)),
    );
    f.render_widget(header, outer[0]);

    // Classic YaST2 split: left Categories list, right structured module workspace
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(24), Constraint::Min(48)])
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
            ListItem::new(format!(" {}  {}", c.icon, c.label)).style(style)
        })
        .collect();
    let sidebar = List::new(cat_items).block(
        Block::default()
            .title(" Categories ")
            .borders(Borders::ALL)
            .style(Style::default().bg(surface).fg(fg))
            .border_style(Style::default().fg(border)),
    );
    f.render_widget(sidebar, body[0]);

    let active_cat = &CATEGORIES[app.cat];
    let panel = Block::default()
        .title(format!(" {} — {} ", active_cat.label, active_cat.subtitle))
        .borders(Borders::ALL)
        .style(Style::default().bg(bg).fg(fg))
        .border_style(Style::default().fg(accent));

    match app.cat {
        0 => render_system(app, f, body[1], panel, pal, accent),
        1 => render_appearance(app, f, body[1], panel, fg, accent),
        2 => render_hardware(app, f, body[1], panel, accent),
        3 => render_software(app, f, body[1], panel, accent),
        4 => render_security(f, body[1], panel, accent),
        5 => render_gaming(app, f, body[1], panel, accent),
        _ => render_diagnostics(app, f, body[1], panel, accent),
    }

    let footer = Paragraph::new(format!("  {}", app.status))
        .style(Style::default().bg(surface).fg(fg))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border)),
        );
    f.render_widget(footer, outer[2]);
}

fn render_system(
    app: &CcApp,
    f: &mut Frame,
    area: Rect,
    panel: Block<'_>,
    pal: &vapour_core::theme::ThemePalette,
    accent: Color,
) {
    let total_pkgs: usize = BUILDING_BLOCKS.iter().map(|b| b.packages.len()).sum();
    let lines = vec![
        Line::from("  System Summary")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(format!("  Distribution:       {}", app.dossier.distro)),
        Line::from(format!("  Kernel:             {}", app.dossier.kernel)),
        Line::from(format!(
            "  Memory:             {} MiB",
            app.dossier.total_mem_mib
        )),
        Line::from(format!(
            "  Firmware / TPM2:    UEFI={} · TPM2={}",
            app.dossier.uefi, app.dossier.tpm2
        )),
        Line::from(format!("  Kernel Lockdown:    {}", app.dossier.lockdown)),
        Line::from(format!(
            "  GPUs:               {}",
            app.dossier.gpu_vendors.join(", ")
        )),
        Line::from(""),
        Line::from("  Desktop & Administration")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(format!(
            "  Theme & Wallpaper:  {} ({}) · {}",
            pal.title,
            pal.slug,
            app.wallpaper_mode.as_str()
        )),
        Line::from(format!(
            "  Geometry:           corners={}px · border={}px · gaps={}/{}px · bar={}/{}",
            app.geometry.corner_radius,
            app.geometry.border_width,
            app.geometry.gaps_in,
            app.geometry.gaps_out,
            app.geometry.bar_edge,
            app.geometry.bar_style
        )),
        Line::from(format!(
            "  Typography:         {} {}pt + Symbols NF + Noto Color Emoji",
            app.geometry.font_family, app.geometry.font_size
        )),
        Line::from(format!(
            "  Desktop Right-Click: {}",
            if app.geometry.desktop_right_click {
                "enabled (~/.config/noctalia/context-menu.toml)"
            } else {
                "disabled"
            }
        )),
        Line::from(format!(
            "  Arch Building Blocks: {} groups ({total_pkgs} curated packages)",
            BUILDING_BLOCKS.len()
        )),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_appearance(
    app: &CcApp,
    f: &mut Frame,
    area: Rect,
    panel: Block<'_>,
    fg: Color,
    accent: Color,
) {
    let inner = panel.inner(area);
    f.render_widget(panel, area);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(52), Constraint::Percentage(48)])
        .split(inner);

    let theme_items: Vec<ListItem> = THEMES
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let mark = if i == app.theme_idx { "▸" } else { " " };
            let style = if i == app.theme_idx {
                Style::default().fg(accent).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg)
            };
            ListItem::new(format!(
                " {mark} {:11} {:5}  {}  {}  [{}]",
                t.title,
                if t.is_dark { "dark" } else { "light" },
                t.bg,
                t.accent,
                app.wallpaper_mode.as_str()
            ))
            .style(style)
        })
        .collect();
    let theme_list = List::new(theme_items).block(
        Block::default()
            .title(" Themes [j/k, Enter=Apply, m=Live/Still] ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(accent)),
    );
    f.render_widget(theme_list, cols[0]);

    let g = &app.geometry;
    let geom_lines = vec![
        Line::from("  Adjustable Corners & Edges")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(format!(
            "  [r] Corner Radius:      {}px ({})",
            g.corner_radius,
            if g.corner_radius == 0 {
                "sharp"
            } else if g.corner_radius <= 4 {
                "crisp"
            } else {
                "soft"
            }
        )),
        Line::from(format!("  [b] Border Width:       {}px", g.border_width)),
        Line::from(format!(
            "  [g] Window Gaps:        {}px in / {}px out",
            g.gaps_in, g.gaps_out
        )),
        Line::from(format!("  [e] Bar Screen Edge:    {}", g.bar_edge)),
        Line::from(format!("  [s] Bar Geometry Style: {}", g.bar_style)),
        Line::from(format!(
            "  [c] Desktop Right-Click: {}",
            if g.desktop_right_click { "on" } else { "off" }
        )),
        Line::from(""),
        Line::from("  Nerd Fonts & Emoji")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(format!("  [f] Font Family:        {}", g.font_family)),
        Line::from(format!(
            "  Installed Nerd Fonts:   {} families",
            NERD_FONTS.len()
        )),
        Line::from("  Fallbacks:              Symbols Nerd Font + Noto Color Emoji"),
        Line::from("  Glyph Sample:           󰣇      󰖩  󰕾  ⚡ 🌿 🌌"),
    ];
    f.render_widget(
        Paragraph::new(geom_lines)
            .block(
                Block::default()
                    .title(" Geometry & Typography ")
                    .borders(Borders::ALL),
            )
            .wrap(Wrap { trim: false }),
        cols[1],
    );
}

fn render_hardware(app: &CcApp, f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let lines = vec![
        Line::from(format!(
            "  Wayland Compositor [Enter to cycle]: {}",
            COMPOSITORS[app.compositor_idx]
        ))
        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from("  vapourwc:      Native compositor (wlroots 0.20, XWayland on-demand)"),
        Line::from("  hyprland/niri: Optional compositors synced with vapour/geometry.toml"),
        Line::from("  Color:         wp_color_manager_v1 (203 cd/m² SDR ref; sRGB UI)"),
        Line::from("  Safety:        15-second rollback on untested display mode changes"),
        Line::from(""),
        Line::from("  Audio & Radios")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from("  Audio:         PipeWire + WirePlumber + ALSA/Pulse/JACK"),
        Line::from("  Wi-Fi:         NetworkManager + iwd backend (5 GHz preference)"),
        Line::from("  Bluetooth:     BlueZ + bluez-utils"),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_software(app: &CcApp, f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let mut lines = vec![Line::from(format!(
        "  Component Inventory ({} items) — [j/k] select, [x] safe removal preview",
        app.inventory.len()
    ))
    .style(Style::default().fg(accent).add_modifier(Modifier::BOLD))];
    let start = app.inv_idx.saturating_sub(6);
    for (i, item) in app.inventory.iter().enumerate().skip(start).take(12) {
        let prefix = if i == app.inv_idx { "▸" } else { " " };
        lines.push(Line::from(format!(
            "  {prefix} [{:7}] {:24} {}",
            item.source.badge(),
            item.name,
            item.version
        )));
    }
    if let Some(prev) = &app.cached_preview {
        lines.push(Line::from(""));
        lines.push(Line::from(format!(
            "  Preview: {} (root={})",
            prev.command, prev.needs_root
        )));
        if prev.blocked {
            lines.push(Line::from(format!(
                "  GUARDRAIL BLOCKED: {}",
                if prev.dependents.is_empty() {
                    "inspection-only component".into()
                } else {
                    format!("required by: {}", prev.dependents.join(", "))
                }
            )));
        } else if app.removing {
            lines.push(Line::from(format!(
                "  Type exact name `{}` and Enter: {}_",
                prev.component, app.remove_confirm
            )));
        }
    }
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_security(f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let lines = vec![
        Line::from("  Btrfs Snapshots & System Rollback")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from("  Subvolumes:   @, @home (preserved), @snapshots, @log, @pkg"),
        Line::from("  Pacman Hook:  snap-pac pre/post snapshots on every system update"),
        Line::from("  Boot Menu:    Limine / systemd-boot snapshot entries (newest 5 kept)"),
        Line::from("  Rice Backup:  install.sh --uninstall restores ~/.local/state/vapour/"),
        Line::from(""),
        Line::from("  Firewall, MAC & Firmware")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from("  Firewall:     nftables (default-drop inbound, Steam LAN ports)"),
        Line::from("  MAC:          AppArmor (complain/enforce profiles)"),
        Line::from("  UEFI Action:  systemctl reboot --firmware-setup"),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_gaming(app: &CcApp, f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let lines = vec![
        Line::from("  Gaming, Vulkan & Anti-Cheat Readiness")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(format!(
            "  GPUs:              {}",
            app.dossier.gpu_vendors.join(", ")
        )),
        Line::from(format!(
            "  vm.max_map_count:  {} (target 2147483642)",
            app.dossier.max_map_count
        )),
        Line::from(format!(
            "  /dev/ntsync:       {}",
            app.dossier.ntsync_present
        )),
        Line::from(format!("  Kernel lockdown:   {}", app.dossier.lockdown)),
        Line::from("  Online Setup:      vapourised --on-connect --profile gaming"),
        Line::from(
            "  Note: Fortnite Linux EAC enablement is controlled server-side by Epic Games.",
        ),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_diagnostics(app: &CcApp, f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let mut lines = vec![Line::from("  VapourOS Doctor & AI Assistant")
        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD))];
    for c in &app.doctor_checks {
        let badge = if c.ok { "[OK]" } else { "[WARN]" };
        lines.push(Line::from(format!(
            "  {badge:6} {:24} {}",
            c.name, c.detail
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(
        "  AI Assistant: Grok (default) · Optional: Ollama, llama.cpp, OpenAI, Anthropic, Gemini",
    ));
    lines.push(Line::from(
        "  Privacy:      No API keys stored in repo; microphone stays off by default.",
    ));
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}
