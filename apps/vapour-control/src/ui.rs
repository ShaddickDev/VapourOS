use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;
use vapour_core::arch::BUILDING_BLOCKS;
use vapour_core::theme::{hex_to_rgb, WallpaperMode, THEMES};

use crate::{CcApp, COMPOSITORS, SECTIONS};

fn rgb(hex: &str) -> Color {
    let (r, g, b) = hex_to_rgb(hex);
    Color::Rgb(r, g, b)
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

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "  VapourOS Settings",
            Style::default().fg(fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("   ·   {}", SECTIONS[app.cat].label),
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

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(22), Constraint::Min(44)])
        .split(outer[1]);

    let cat_items: Vec<ListItem> = SECTIONS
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

    let content = Rect {
        x: body[1].x + 2,
        y: body[1].y + 1,
        width: body[1].width.saturating_sub(4),
        height: body[1].height.saturating_sub(2),
    };
    f.render_widget(Block::default().style(Style::default().bg(bg)), body[1]);

    match app.cat {
        0 => render_system(app, f, content, pal, accent),
        1 => render_appearance(app, f, content, fg, accent),
        2 => render_bar_dock(app, f, content, accent),
        3 => render_effects(app, f, content, accent),
        4 => render_display_sound(app, f, content, accent),
        5 => render_input(app, f, content, accent),
        6 => render_apps(app, f, content, accent),
        7 => render_safety(f, content, accent),
        8 => render_gaming(app, f, content, accent),
        _ => render_ai(app, f, content, accent),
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
            "  Boot Mode      {}",
            if app.dossier.uefi {
                "UEFI"
            } else {
                "Legacy BIOS"
            }
        )),
        Line::from(""),
        Line::from("Current Setup").style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!(
            "  Theme          {} ({})",
            pal.title,
            if app.wallpaper_mode == WallpaperMode::Live {
                "Live"
            } else {
                "Still"
            }
        )),
        Line::from(format!(
            "  Desktop        {}",
            COMPOSITORS[app.compositor_idx]
        )),
        Line::from(format!(
            "  Bar            {} · {}",
            app.geometry.bar_edge,
            bar_style_label(&app.geometry.bar_style)
        )),
        Line::from(format!("  AI Mode        {}", app.ai.mode.label())),
        Line::from(format!("  Packages       {total_pkgs} curated system apps")),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_appearance(app: &CcApp, f: &mut Frame, area: Rect, fg: Color, accent: Color) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(10), Constraint::Min(6)])
        .split(area);

    let mut items = vec![
        ListItem::new(
            Line::from("Theme").style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        ),
        ListItem::new(""),
    ];
    let list = vapour_core::theme::visible_themes(app.ai.ajax_enabled);
    for (i, t) in list.iter().enumerate() {
        let mark = if i == app.theme_idx { "●" } else { "○" };
        let style = if i == app.theme_idx {
            Style::default().fg(accent).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(fg)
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
        Line::from("Style").style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!(
            "  Wallpaper      {}   (m)",
            if app.wallpaper_mode == WallpaperMode::Live {
                "Live"
            } else {
                "Still"
            }
        )),
        Line::from(format!(
            "  Corners        {}   (r)",
            corner_label(app.geometry.corner_radius)
        )),
        Line::from(format!(
            "  Font           {}   (f)",
            app.geometry.font_family
        )),
        Line::from(format!(
            "  Right-click    {}   (c)",
            on_off(app.geometry.desktop_right_click)
        )),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), chunks[1]);
}

fn render_bar_dock(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
    let lines = vec![
        Line::from("Bar & Dock (Noctalia-level)")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!("  Bar position   {}   (e)", app.geometry.bar_edge)),
        Line::from(format!(
            "  Bar style      {}   (s)",
            bar_style_label(&app.geometry.bar_style)
        )),
        Line::from(format!(
            "  Auto-hide bar  {}   (h)",
            on_off(app.wc.bar_auto_hide)
        )),
        Line::from(format!(
            "  Bottom dock    {}   (d)",
            on_off(app.wc.dock_enabled)
        )),
        Line::from(format!(
            "  24-hour clock  {}   (t)",
            on_off(app.wc.clock_24h)
        )),
        Line::from(format!(
            "  Pop-up OSD     {}   (o)",
            on_off(app.wc.osd_enabled)
        )),
        Line::from(format!(
            "  Lock blur      {}   (l)",
            on_off(app.wc.lock_blur)
        )),
        Line::from(format!(
            "  Clipboard      Last {} items",
            app.wc.clipboard_history
        )),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_effects(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
    let lines = vec![
        Line::from("Windows & Effects (vapourwc)")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!("  Layout         {}   (w)", app.wc.layout)),
        Line::from(format!("  Blur           {}   (b)", on_off(app.wc.blur))),
        Line::from(format!("  Shadows        {}   (s)", on_off(app.wc.shadows))),
        Line::from(format!(
            "  Dim inactive   {}   (d)",
            on_off(app.wc.dim_inactive)
        )),
        Line::from(format!("  Animations     {}   (a)", app.wc.animations)),
        Line::from(format!(
            "  Window gaps    {} / {} px   (g)",
            app.geometry.gaps_in, app.geometry.gaps_out
        )),
        Line::from(format!("  Adaptive sync  {}   (v)", app.wc.vrr)),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_display_sound(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
    let lines = vec![
        Line::from("Display & Sound")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!(
            "  Desktop        {}   (Enter)",
            COMPOSITORS[app.compositor_idx]
        )),
        Line::from(format!(
            "  Night Light    {}   (n)",
            app.wc.night_light_label()
        )),
        Line::from("  Display safety Reverts untested changes after 15 s"),
        Line::from("  Sound          PipeWire (speakers, headset & Bluetooth)"),
        Line::from("  Wi-Fi          NetworkManager (prefers 5 GHz)"),
        Line::from("  Bluetooth      BlueZ ready"),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_input(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
    let lines = vec![
        Line::from("Mouse, Touchpad & Keyboard")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!("  Pointer feel     {}   (a)", app.wc.mouse_accel)),
        Line::from(format!(
            "  Natural scroll   {}   (n)",
            on_off(app.wc.natural_scroll)
        )),
        Line::from(format!(
            "  Tap to click     {}   (t)",
            on_off(app.wc.tap_to_click)
        )),
        Line::from(format!("  Key repeat rate  {} / sec", app.wc.repeat_rate)),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_apps(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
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
            lines.push(Line::from("  Protected: required by the system."));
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

fn render_safety(f: &mut Frame, area: Rect, accent: Color) {
    let lines = vec![
        Line::from("Safety & Backups")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from("  Auto backups   Before and after every system update"),
        Line::from("  Home folder    Kept separate so your files stay safe"),
        Line::from("  Boot rollback  Pick any recent snapshot from the boot menu"),
        Line::from("  Firewall       On by default (Steam LAN allowed)"),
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
            "  Memory limit   {}  (target: 2147483642)",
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

fn render_ai(app: &CcApp, f: &mut Frame, area: Rect, accent: Color) {
    let key_status = if app.ai.sub_key_present() {
        "Connected"
    } else {
        "Not set yet"
    };
    let lines = vec![
        Line::from("AI Assistant (Local & Cloud)")
            .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(""),
        Line::from(format!("  Mode           {}   (m)", app.ai.mode.label())),
        Line::from(format!("  Local engine   {}   (l)", app.ai.local_runtime)),
        Line::from(format!("  Local model    {}", app.ai.local_model)),
        Line::from(format!(
            "  Odysseus       {} · {}   (o)",
            on_off(app.ai.odysseus_enabled),
            app.ai.odysseus_endpoint
        )),
        Line::from(format!(
            "  Ajax model     {} · {}   (j)",
            on_off(app.ai.ajax_enabled),
            app.ai.ajax_model
        )),
        Line::from(format!(
            "  Run code       {}   (x)",
            app.ai.exec_mode_label()
        )),
        Line::from(format!(
            "  Cloud / Sub    {} · {}   (p)",
            app.ai.sub_provider, app.ai.sub_model
        )),
        Line::from(format!(
            "  API key        {} ({})",
            key_status, app.ai.sub_api_key_env
        )),
        Line::from(format!(
            "  Microphone     {} (private by default)",
            on_off(app.ai.voice_mic_enabled)
        )),
        Line::from(""),
        Line::from("  Press Enter or a to auto-pick the best local & cloud setup."),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}
