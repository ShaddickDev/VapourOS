use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Tabs, Wrap};
use ratatui::Frame;
use vapour_core::arch::BUILDING_BLOCKS;
use vapour_core::install_plan::InstallMode;
use vapour_core::theme::{hex_to_rgb, theme_or_default};

use crate::{InstallerApp, STEPS};

fn rgb(hex: &str) -> Color {
    let (r, g, b) = hex_to_rgb(hex);
    Color::Rgb(r, g, b)
}

pub fn render(app: &InstallerApp, f: &mut Frame) {
    let pal = theme_or_default(&app.cfg.theme);
    let (bg, surface, fg) = (rgb(pal.bg), rgb(pal.surface), rgb(pal.fg));
    let (accent, accent_fg, border) = (
        rgb(pal.accent),
        rgb(pal.accent_fg),
        rgb(pal.border_unfocused),
    );

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(f.area());

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "  VAPOUROS 2.1  ",
            Style::default()
                .bg(accent)
                .fg(accent_fg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(
                "  Independent Omarchy/Ryoku2 Installer  ·  Theme: {}  ·  {} pkgs",
                pal.title,
                app.cfg.selected_packages().len()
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
    f.render_widget(header, root[0]);

    let tabs = Tabs::new(STEPS.iter().copied())
        .select(app.step)
        .style(Style::default().bg(surface).fg(fg))
        .highlight_style(Style::default().fg(accent).add_modifier(Modifier::BOLD))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border)),
        );
    f.render_widget(tabs, root[1]);

    let body_block = Block::default()
        .title(format!(" {} ", STEPS[app.step]))
        .borders(Borders::ALL)
        .style(Style::default().bg(bg).fg(fg))
        .border_style(Style::default().fg(accent));

    match app.step {
        0 => render_mode(app, f, root[2], body_block, fg, accent),
        1 => render_preflight(app, f, root[2], body_block),
        2 => render_blocks(app, f, root[2], body_block, accent),
        3 => render_rice(app, f, root[2], body_block, pal, accent),
        4 => render_system(app, f, root[2], body_block),
        _ => render_review(app, f, root[2], body_block, accent),
    }

    let footer = Paragraph::new(format!(
        "  {}  |  [Tab/←/→] Step  [t] Theme  [p] Profile  [q] Quit",
        app.status_msg
    ))
    .style(Style::default().bg(surface).fg(fg))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border)),
    );
    f.render_widget(footer, root[3]);
}

fn render_mode(
    app: &InstallerApp,
    f: &mut Frame,
    area: ratatui::layout::Rect,
    block: Block<'_>,
    fg: Color,
    accent: Color,
) {
    let modes = [
        InstallMode::ArchOverlay,
        InstallMode::FreshDiskPacstrap,
        InstallMode::AlongsideDualBoot,
    ];
    let items: Vec<ListItem> = modes
        .iter()
        .map(|m| {
            let selected = *m == app.cfg.mode;
            let mark = if selected { "●" } else { "○" };
            let style = if selected {
                Style::default().fg(accent).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg)
            };
            ListItem::new(format!(
                "  {mark}  {}  [confirm: {}]",
                m.title(),
                m.confirmation_word()
            ))
            .style(style)
        })
        .collect();
    f.render_widget(List::new(items).block(block), area);
}

fn render_preflight(
    app: &InstallerApp,
    f: &mut Frame,
    area: ratatui::layout::Rect,
    block: Block<'_>,
) {
    let d = &app.dossier;
    let mut lines = vec![
        Line::from(format!(
            "  Host: {}  ·  Kernel: {}  ·  RAM: {} MiB",
            d.hostname, d.kernel, d.total_mem_mib
        )),
        Line::from(format!("  GPUs: {}", d.gpu_vendors.join(", "))),
        Line::from(format!("  Disks: {}", app.disks.join(" | "))),
        Line::from(""),
    ];
    for c in &app.doctor_checks {
        let badge = if c.ok { "[OK]" } else { "[WARN]" };
        lines.push(Line::from(format!(
            "  {badge:6} {:24} {}",
            c.name, c.detail
        )));
    }
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_blocks(
    app: &InstallerApp,
    f: &mut Frame,
    area: ratatui::layout::Rect,
    block: Block<'_>,
    accent: Color,
) {
    let mut items = vec![ListItem::new(format!(
        "  Active Profile (press 'p' to cycle): {}  ({} Arch packages selected)",
        app.cfg.profile.slug().to_uppercase(),
        app.cfg.selected_packages().len()
    ))
    .style(Style::default().fg(accent).add_modifier(Modifier::BOLD))];
    for b in BUILDING_BLOCKS {
        let req = if b.required { "required" } else { "optional" };
        items.push(ListItem::new(format!(
            "  [{}] {} ({} pkgs, {}) — {}",
            b.id,
            b.title,
            b.packages.len(),
            req,
            b.description
        )));
    }
    f.render_widget(List::new(items).block(block), area);
}

fn render_rice(
    app: &InstallerApp,
    f: &mut Frame,
    area: ratatui::layout::Rect,
    block: Block<'_>,
    pal: &vapour_core::theme::ThemePalette,
    accent: Color,
) {
    let lines = vec![
        Line::from(format!(
            "  VapourOS Rice Theme (press 't' to cycle — live preview!): {}",
            pal.title
        ))
        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
        Line::from(format!(
            "    bg={}  surface={}  fg={}  accent={}",
            pal.bg, pal.surface, pal.fg, pal.accent
        )),
        Line::from(""),
        Line::from(format!(
            "  Primary Compositor (press 'c' to cycle): {}",
            app.cfg.compositor
        )),
        Line::from(format!(
            "  Noctalia Shell Standard (press 'n' to toggle): {}",
            if app.cfg.include_noctalia {
                "ENABLED (bar, dock, launcher, OSD, lock, CC)"
            } else {
                "disabled"
            }
        )),
        Line::from("  Synced Targets: vapourwc, vapour-desk, Noctalia, foot, GTK3/4, Qt/kdeglobals, fuzzel, mako, starship, Hyprland/Niri"),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_system(app: &InstallerApp, f: &mut Frame, area: ratatui::layout::Rect, block: Block<'_>) {
    let lines = vec![
        Line::from(format!("  Target Disk:  {}", app.cfg.target_disk)),
        Line::from(format!(
            "  Hostname:     {}   ·   User: {}",
            app.cfg.hostname, app.cfg.username
        )),
        Line::from(format!(
            "  Locale:       {}   ·   Keymap: {}   ·   TZ: {}",
            app.cfg.locale, app.cfg.keymap, app.cfg.timezone
        )),
        Line::from(format!(
            "  LUKS2 Encrypt (press 'e' to toggle): {}",
            if app.cfg.luks_encrypt {
                "ENABLED (Argon2id)"
            } else {
                "disabled"
            }
        )),
        Line::from(format!(
            "  Bootloader (press 'b' to toggle):    {}",
            app.cfg.bootloader.name()
        )),
        Line::from(format!(
            "  Dry-Run Mode (press 'd' to toggle):  {}",
            if app.cfg.dry_run {
                "ON (safe preview)"
            } else {
                "OFF (will execute)"
            }
        )),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_review(
    app: &InstallerApp,
    f: &mut Frame,
    area: ratatui::layout::Rect,
    block: Block<'_>,
    accent: Color,
) {
    let mut lines: Vec<Line> = app
        .cfg
        .build_steps()
        .into_iter()
        .enumerate()
        .map(|(i, s)| Line::from(format!("  {}. {s}", i + 1)))
        .collect();
    lines.push(Line::from(""));
    lines.push(
        Line::from(format!(
            "  Type `{}` and press Enter to run (or press 'r' to apply VapourOS rice now): {}_",
            app.cfg.mode.confirmation_word(),
            app.confirm_buf
        ))
        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
    );
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: false }),
        area,
    );
}
