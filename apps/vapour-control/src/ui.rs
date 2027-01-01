use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;
use vapour_core::arch::BUILDING_BLOCKS;
use vapour_core::theme::{hex_to_rgb, THEMES};

use crate::{CcApp, COMPOSITORS, ROOMS};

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
            Constraint::Min(12),
            Constraint::Length(3),
        ])
        .split(f.area());

    let title = Paragraph::new(Line::from(vec![
        Span::styled(
            "  VAPOUROS CONTROL CENTRE  ",
            Style::default()
                .bg(accent)
                .fg(accent_fg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(
                "  Omarchy · Noctalia · Ryoku 2  |  Theme: {}  |  Host: {}",
                pal.title, app.dossier.hostname
            ),
            Style::default().fg(fg),
        ),
    ]))
    .style(Style::default().bg(bg))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(accent)),
    );
    f.render_widget(title, outer[0]);

    let main = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(28), Constraint::Min(40)])
        .split(outer[1]);

    let nav_items: Vec<ListItem> = ROOMS
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let style = if i == app.room {
                Style::default()
                    .bg(accent)
                    .fg(accent_fg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg)
            };
            ListItem::new(format!(" {label}")).style(style)
        })
        .collect();
    let nav = List::new(nav_items).block(
        Block::default()
            .title(" Rooms ")
            .borders(Borders::ALL)
            .style(Style::default().bg(surface).fg(fg))
            .border_style(Style::default().fg(border)),
    );
    f.render_widget(nav, main[0]);

    let panel = Block::default()
        .title(format!(" {} ", ROOMS[app.room]))
        .borders(Borders::ALL)
        .style(Style::default().bg(bg).fg(fg))
        .border_style(Style::default().fg(accent));

    match app.room {
        0 => render_overview(app, f, main[1], panel, pal, accent),
        1 => render_themes(app, f, main[1], panel, fg, accent),
        2 => render_noctalia(app, f, main[1], panel, accent),
        3 => render_compositor(app, f, main[1], panel, accent),
        4 => render_inventory(app, f, main[1], panel, accent),
        5 => render_radios(f, main[1], panel, accent),
        6 => render_snapshots(f, main[1], panel, accent),
        7 => render_gaming(app, f, main[1], panel, accent),
        _ => render_doctor_ai(app, f, main[1], panel, accent),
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

fn render_overview(
    app: &CcApp,
    f: &mut Frame,
    area: Rect,
    panel: Block<'_>,
    pal: &vapour_core::theme::ThemePalette,
    accent: Color,
) {
    let total_pkgs: usize = BUILDING_BLOCKS.iter().map(|b| b.packages.len()).sum();
    let lines = vec![
        Line::from("  Rashin Machine Dossier (Ryoku 2 Standard)")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(format!("  Distro:      {}", app.dossier.distro)),
        Line::from(format!("  Kernel:      {}", app.dossier.kernel)),
        Line::from(format!("  Memory:      {} MiB", app.dossier.total_mem_mib)),
        Line::from(format!(
            "  UEFI / TPM2: {} / {}",
            app.dossier.uefi, app.dossier.tpm2
        )),
        Line::from(format!("  Lockdown:    {}", app.dossier.lockdown)),
        Line::from(format!(
            "  GPUs:        {}",
            app.dossier.gpu_vendors.join(", ")
        )),
        Line::from(""),
        Line::from(format!(
            "  Active Rice Theme:  {} ({})",
            pal.title, pal.slug
        )),
        Line::from(format!(
            "  Compositor:         {}",
            COMPOSITORS[app.compositor_idx]
        )),
        Line::from(format!(
            "  Noctalia Shell:     bar={} dock={} sync={}",
            app.noctalia.bar.enabled,
            app.noctalia.dock.enabled,
            app.noctalia.general.wallpaper_color_sync
        )),
        Line::from(format!(
            "  Arch Building Blocks: {} groups ({total_pkgs} curated packages)",
            BUILDING_BLOCKS.len()
        )),
        Line::from(format!(
            "  Tracked Components:   {} entries in Omarchy inventory",
            app.inventory.len()
        )),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_themes(
    app: &CcApp,
    f: &mut Frame,
    area: Rect,
    panel: Block<'_>,
    fg: Color,
    accent: Color,
) {
    let items: Vec<ListItem> = THEMES
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let mark = if i == app.theme_idx { "●" } else { "○" };
            let style = if i == app.theme_idx {
                Style::default().fg(accent).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg)
            };
            ListItem::new(format!(
                "  {mark} {:12}  {:5}  bg={}  accent={}  live={}@{}Hz  [{}]",
                t.title,
                if t.is_dark { "dark" } else { "light" },
                t.bg,
                t.accent,
                t.live_preset,
                t.live_hz,
                app.wallpaper_mode.as_str()
            ))
            .style(style)
        })
        .collect();
    f.render_widget(List::new(items).block(panel), area);
}

fn render_noctalia(app: &CcApp, f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let n = &app.noctalia;
    let lines = vec![
        Line::from("  Noctalia Shell Standard (~/.config/noctalia/settings.toml)")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(format!(
            "  [b] Top Bar Floating:      {} (height={}px, radius={})",
            n.bar.floating, n.bar.height, n.bar.radius
        )),
        Line::from(format!("  [d] Bottom Auto-Hide Dock: {}", n.dock.enabled)),
        Line::from(format!(
            "  [w] Wallpaper Color Sync:  {}",
            n.general.wallpaper_color_sync
        )),
        Line::from(format!("  [o] OSD Overlays:          {}", n.osd.enabled)),
        Line::from(format!(
            "  [l] Lock Screen Blur:      {} ({})",
            n.lock_screen.blur, n.lock_screen.shortcut
        )),
        Line::from(format!(
            "  [c] Clipboard History:     {} ({} entries via {})",
            n.clipboard.enabled, n.clipboard.history_limit, n.clipboard.backend
        )),
        Line::from(format!(
            "  [u] Reboot-to-UEFI Action: {}",
            n.control_center.show_reboot_uefi
        )),
        Line::from(""),
        Line::from("  Press [b/d/w/o/l/c/u] to toggle and live-save settings.toml."),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_compositor(app: &CcApp, f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let lines = vec![
        Line::from(format!(
            "  Active Compositor (press Enter to cycle): {}",
            COMPOSITORS[app.compositor_idx]
        ))
        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from("  Native Blood Compositor: vapourwc (wlroots 0.20, XWayland on-demand, live gaps)"),
        Line::from("  Optional Compositors:    hyprland (vapouros.conf), niri (vapouros.kdl)"),
        Line::from("  Color Pipeline:          Plasma 6 wp_color_manager_v1 (203 cd/m² SDR ref; UI stays sRGB)"),
        Line::from("  Display Safety:          15-second rollback on untested mode changes"),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_inventory(app: &CcApp, f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let mut lines = vec![Line::from(format!(
        "  Omarchy Component Inventory ({} items) — [j/k] navigate, [x] safe removal preview",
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
                "  Type exact name `{}` and Enter (`yes` does nothing): {}_",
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

fn render_radios(f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let lines = vec![
        Line::from("  System, Audio & Radios")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from("  Audio:     PipeWire + WirePlumber + pipewire-alsa/pulse/jack"),
        Line::from("  Wi-Fi:     NetworkManager + iwd backend (5 GHz preference + regdom)"),
        Line::from("  Bluetooth: bluez + bluez-utils (enabled on first boot)"),
        Line::from("  Firewall:  nftables (default-drop inbound, Steam LAN ports)"),
        Line::from("  MAC:       AppArmor (complain/enforce profiles)"),
        Line::from("  Power:     systemctl reboot --firmware-setup (Reboot to UEFI)"),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_snapshots(f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let lines = vec![
        Line::from("  Btrfs Snapshots & Config Rollback (Ryoku 2 / Omarchy Standard)")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from("  Subvolume Layout: @, @home (never formatted), @snapshots, @log, @pkg"),
        Line::from("  Pacman Hook:      snap-pac creates pre/post snapshots on every update"),
        Line::from("  Boot Rollback:    Limine / systemd-boot snapshot entries (newest 5 kept)"),
        Line::from(
            "  Rice Rollback:    install.sh --uninstall restores ~/.local/state/vapour/backup-*",
        ),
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
        Line::from(format!("  GPUs:              {}", app.dossier.gpu_vendors.join(", "))),
        Line::from(format!(
            "  vm.max_map_count:  {} (target 2147483642)",
            app.dossier.max_map_count
        )),
        Line::from(format!("  /dev/ntsync:       {}", app.dossier.ntsync_present)),
        Line::from(format!("  Kernel lockdown:   {}", app.dossier.lockdown)),
        Line::from("  Online Provisioner: vapourised --on-connect --profile gaming (Steam, GameMode, MangoHud, scx-scheds)"),
        Line::from("  Note: Fortnite Linux EAC enablement is controlled server-side by Epic Games."),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(panel)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_doctor_ai(app: &CcApp, f: &mut Frame, area: Rect, panel: Block<'_>, accent: Color) {
    let mut lines =
        vec![
            Line::from("  VapourOS Doctor (Ryoku 2 Health Diagnostics) & AI Assistant")
                .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        ];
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
