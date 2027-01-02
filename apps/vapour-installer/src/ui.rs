use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};
use ratatui::Frame;
use vapour_core::install_plan::{BootloaderKind, InstallMode, InstallProfile};
use vapour_core::theme::{hex_to_rgb, theme_or_default, ThemePalette, THEMES};

use crate::{InstallerApp, STEPS};

const OK_HEX: &str = "#56d364";
const WARN_HEX: &str = "#e3b341";

#[derive(Clone, Copy)]
struct UiPalette {
    bg: Color,
    surface: Color,
    elevated: Color,
    fg: Color,
    muted: Color,
    accent: Color,
    border: Color,
    ok: Color,
    warn: Color,
}

impl UiPalette {
    fn from_theme(pal: &ThemePalette) -> Self {
        let bg_rgb = hex_to_rgb(pal.bg);
        let surface_rgb = hex_to_rgb(pal.surface);
        let fg_rgb = hex_to_rgb(pal.fg);
        Self {
            bg: Color::Rgb(bg_rgb.0, bg_rgb.1, bg_rgb.2),
            surface: Color::Rgb(surface_rgb.0, surface_rgb.1, surface_rgb.2),
            elevated: mix_color(surface_rgb, fg_rgb, 0.08),
            fg: Color::Rgb(fg_rgb.0, fg_rgb.1, fg_rgb.2),
            muted: mix_color(fg_rgb, bg_rgb, 0.45),
            accent: rgb(pal.accent),
            border: rgb(pal.border_unfocused),
            ok: rgb(OK_HEX),
            warn: rgb(WARN_HEX),
        }
    }
}

fn rgb(hex: &str) -> Color {
    let (r, g, b) = hex_to_rgb(hex);
    Color::Rgb(r, g, b)
}

fn mix_color(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color::Rgb(lerp(a.0, b.0), lerp(a.1, b.1), lerp(a.2, b.2))
}

pub fn render(app: &InstallerApp, f: &mut Frame) {
    let pal = theme_or_default(&app.cfg.theme);
    let p = UiPalette::from_theme(pal);
    let area = f.area();

    f.render_widget(Block::default().style(Style::default().bg(p.bg)), area);

    if area.width < 42 || area.height < 10 {
        render_too_small(f, area, &p);
        return;
    }

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(6),
            Constraint::Length(2),
        ])
        .split(area);

    render_header(app, f, root[0], &p);

    if area.width >= 66 {
        let rail_width = if area.width >= 92 { 23 } else { 19 };
        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(rail_width), Constraint::Min(30)])
            .split(root[1]);
        render_step_rail(app, f, body[0], pal, &p);
        render_hero_pane(app, f, body[1], pal, &p);
    } else {
        render_hero_pane(app, f, root[1], pal, &p);
    }

    render_footer(app, f, root[2], &p);
}

fn render_too_small(f: &mut Frame, area: Rect, p: &UiPalette) {
    if area.height == 0 || area.width == 0 {
        return;
    }
    let y = area.y + area.height.saturating_sub(1) / 2;
    let line_area = Rect::new(area.x, y, area.width, 1);
    let msg = Paragraph::new(Line::from(Span::styled(
        "Resize window to at least 42×10",
        Style::default().fg(p.muted),
    )))
    .alignment(Alignment::Center);
    f.render_widget(msg, line_area);
}

fn render_header(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let header_block = Block::default()
        .style(Style::default().bg(p.surface))
        .borders(Borders::BOTTOM)
        .border_style(Style::default().fg(p.border));
    let inner = header_block.inner(area);
    f.render_widget(header_block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let step_text = format!(
        "Step {} of {} — {}",
        app.step + 1,
        STEPS.len(),
        STEPS[app.step]
    );
    let line = Line::from(vec![
        Span::styled(
            "  VapourOS",
            Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled("   ·   ", Style::default().fg(p.muted)),
        Span::styled(step_text, Style::default().fg(p.muted)),
    ]);
    f.render_widget(Paragraph::new(line), inner);
}

fn render_step_rail(
    app: &InstallerApp,
    f: &mut Frame,
    area: Rect,
    pal: &ThemePalette,
    p: &UiPalette,
) {
    let rail_block = Block::default()
        .borders(Borders::RIGHT)
        .border_style(Style::default().fg(p.border))
        .style(Style::default().bg(p.surface));
    let inner = rail_block.inner(area);
    f.render_widget(rail_block, area);

    if inner.width < 6 || inner.height < 4 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(STEPS.len() as u16 + 2),
            Constraint::Length(4),
        ])
        .split(inner);

    let mut lines: Vec<Line> = vec![Line::from("")];
    for (i, title) in STEPS.iter().enumerate() {
        let (dot, dot_color, text_style, row_bg) = if i < app.step {
            ("✓", p.ok, Style::default().fg(p.muted), p.surface)
        } else if i == app.step {
            (
                "●",
                p.accent,
                Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
                p.elevated,
            )
        } else {
            ("○", p.muted, Style::default().fg(p.muted), p.surface)
        };

        let prefix = format!("  {dot}  ");
        let used = prefix.chars().count() + title.chars().count();
        let pad_len = (inner.width as usize).saturating_sub(used);

        lines.push(Line::from(vec![
            Span::styled("  ", Style::default().bg(row_bg)),
            Span::styled(
                dot,
                Style::default()
                    .bg(row_bg)
                    .fg(dot_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("  {title}"), text_style.bg(row_bg)),
            Span::styled(" ".repeat(pad_len), Style::default().bg(row_bg)),
        ]));
    }
    f.render_widget(Paragraph::new(lines), chunks[0]);

    if chunks[1].height >= 3 {
        let summary = vec![
            Line::from(vec![
                Span::styled("  Theme    ", Style::default().fg(p.muted)),
                Span::styled(pal.title, Style::default().fg(p.fg)),
            ]),
            Line::from(vec![
                Span::styled("  Profile  ", Style::default().fg(p.muted)),
                Span::styled(profile_label(app.cfg.profile), Style::default().fg(p.fg)),
            ]),
            Line::from(vec![
                Span::styled("  Mode     ", Style::default().fg(p.muted)),
                Span::styled(short_mode_label(app.cfg.mode), Style::default().fg(p.fg)),
            ]),
        ];
        f.render_widget(Paragraph::new(summary), chunks[1]);
    }
}

fn render_hero_pane(
    app: &InstallerApp,
    f: &mut Frame,
    area: Rect,
    pal: &ThemePalette,
    p: &UiPalette,
) {
    let pad_x = if area.width >= 68 { 5 } else { 2 };
    let pad_y = if area.height >= 18 { 2 } else { 1 };
    let content = Rect {
        x: area.x.saturating_add(pad_x),
        y: area.y.saturating_add(pad_y),
        width: area.width.saturating_sub(pad_x * 2),
        height: area.height.saturating_sub(pad_y),
    };
    if content.width < 12 || content.height < 4 {
        return;
    }

    match app.step {
        0 => render_start(app, f, content, p),
        1 => render_ready(app, f, content, p),
        2 => render_apps(app, f, content, p),
        3 => render_look(app, f, content, pal, p),
        4 => render_account(app, f, content, p),
        _ => render_review(app, f, content, pal, p),
    }
}

fn render_hero_header(
    f: &mut Frame,
    area: Rect,
    heading: &str,
    subtitle: &str,
    p: &UiPalette,
) -> Rect {
    let header_h = if area.height >= 8 { 4 } else { 3 };
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(header_h), Constraint::Min(1)])
        .split(area);

    let lines = vec![
        Line::from(Span::styled(
            heading,
            Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(subtitle, Style::default().fg(p.muted))),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), parts[0]);
    parts[1]
}

fn kv_row<'a>(label: &'a str, value: String, key_hint: Option<&'a str>, p: &UiPalette) -> Line<'a> {
    let mut spans = vec![
        Span::styled(format!("{label:<14}"), Style::default().fg(p.muted)),
        Span::styled(value, Style::default().fg(p.fg)),
    ];
    if let Some(hint) = key_hint {
        spans.push(Span::styled(
            format!("   [{hint}]"),
            Style::default().fg(p.muted),
        ));
    }
    Line::from(spans)
}

fn render_start(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let body = render_hero_header(
        f,
        area,
        "Welcome to VapourOS",
        "Choose how you want to install VapourOS on this computer.",
        p,
    );

    let options = [
        (
            InstallMode::ArchOverlay,
            "Add to existing Linux",
            "Keep your files and add the VapourOS desktop to your current setup.",
        ),
        (
            InstallMode::FreshDiskPacstrap,
            "Fresh install on a drive",
            "Erase the chosen drive and start clean with VapourOS.",
        ),
        (
            InstallMode::AlongsideDualBoot,
            "Install alongside another OS",
            "Use free space on your drive so you can choose which system to start.",
        ),
    ];

    let mut lines = Vec::new();
    for (mode, title, desc) in options {
        let selected = mode == app.cfg.mode;
        let mark = if selected { "●" } else { "○" };
        let bg = if selected { p.elevated } else { p.bg };
        let title_style = if selected {
            Style::default()
                .bg(bg)
                .fg(p.fg)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().bg(bg).fg(p.fg)
        };

        lines.push(Line::from(vec![
            Span::styled(
                format!(" {mark}  "),
                Style::default()
                    .bg(bg)
                    .fg(if selected { p.accent } else { p.muted })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("{title} "), title_style),
        ]));
        lines.push(Line::from(Span::styled(
            format!("    {desc}"),
            Style::default().bg(bg).fg(p.muted),
        )));
        lines.push(Line::from(""));
    }

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn render_ready(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let has_drive = !app.disks.is_empty();
    let heading = if has_drive {
        "Your computer is ready"
    } else {
        "Checking your computer"
    };
    let body = render_hero_header(
        f,
        area,
        heading,
        "Here is a quick look at your hardware before we begin.",
        p,
    );

    let d = &app.dossier;
    let mem_text = if d.total_mem_mib >= 1024 {
        format!("{:.0} GB", d.total_mem_mib as f64 / 1024.0)
    } else {
        format!("{} MB", d.total_mem_mib)
    };
    let gpu_text = if d.gpu_vendors.is_empty() {
        "Standard".to_string()
    } else {
        d.gpu_vendors.join(", ")
    };
    let drive_text = if app.disks.is_empty() {
        "No drive detected".to_string()
    } else {
        app.cfg.target_disk.clone()
    };

    let mem_ok = d.total_mem_mib >= 2048;
    let gpu_ok = !d.gpu_vendors.is_empty();
    let checks_passed = app.doctor_checks.iter().filter(|c| c.ok).count();
    let checks_total = app.doctor_checks.len();

    let status_line = |ok: bool, text: String| -> Line<'static> {
        let (mark, color) = if ok { ("✓", p.ok) } else { ("!", p.warn) };
        Line::from(vec![
            Span::styled(
                format!("{mark}  "),
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            ),
            Span::styled(text, Style::default().fg(p.fg)),
        ])
    };

    let lines = vec![
        kv_row("Computer", d.hostname.clone(), None, p),
        kv_row("Memory", mem_text, None, p),
        kv_row("Graphics", gpu_text, None, p),
        kv_row("Drive", drive_text, None, p),
        Line::from(""),
        status_line(
            mem_ok,
            if mem_ok {
                "Enough memory for a smooth desktop".into()
            } else {
                "Low memory detected — Minimal apps recommended".into()
            },
        ),
        status_line(
            gpu_ok,
            if gpu_ok {
                "Graphics hardware detected".into()
            } else {
                "Using standard graphics support".into()
            },
        ),
        status_line(
            has_drive,
            if has_drive {
                format!("Install drive ready ({})", app.cfg.target_disk)
            } else {
                "No target drive found yet".into()
            },
        ),
        status_line(
            checks_passed > 0,
            format!("{checks_passed} of {checks_total} system checks passed"),
        ),
    ];

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn render_apps(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let body = render_hero_header(
        f,
        area,
        "Choose your apps",
        "Pick a starting set of apps. You can always add or remove apps later.",
        p,
    );

    let options = [
        (
            InstallProfile::Minimal,
            "Minimal",
            "Clean desktop with the essentials: audio, Wi-Fi, Bluetooth, and security.",
        ),
        (
            InstallProfile::Full,
            "Full",
            "Everything in Minimal, plus everyday apps and developer tools.",
        ),
        (
            InstallProfile::Gaming,
            "Gaming",
            "Everything in Full, plus Steam, game launchers, and controller support.",
        ),
    ];

    let mut lines = Vec::new();
    for (profile, title, desc) in options {
        let selected = profile == app.cfg.profile;
        let mark = if selected { "●" } else { "○" };
        let bg = if selected { p.elevated } else { p.bg };
        let title_style = if selected {
            Style::default()
                .bg(bg)
                .fg(p.fg)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().bg(bg).fg(p.fg)
        };

        lines.push(Line::from(vec![
            Span::styled(
                format!(" {mark}  "),
                Style::default()
                    .bg(bg)
                    .fg(if selected { p.accent } else { p.muted })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("{title} "), title_style),
        ]));
        lines.push(Line::from(Span::styled(
            format!("    {desc}"),
            Style::default().bg(bg).fg(p.muted),
        )));
        lines.push(Line::from(""));
    }

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn render_look(app: &InstallerApp, f: &mut Frame, area: Rect, pal: &ThemePalette, p: &UiPalette) {
    let body = render_hero_header(
        f,
        area,
        "Make it yours",
        "Pick a color theme and desktop style. Changes preview live right here.",
        p,
    );

    let swatch_line = Line::from(vec![
        Span::styled(format!("{:<14}", "Colors"), Style::default().fg(p.muted)),
        Span::styled("██", Style::default().fg(rgb(pal.bg))),
        Span::styled(" ", Style::default()),
        Span::styled("██", Style::default().fg(rgb(pal.surface))),
        Span::styled(" ", Style::default()),
        Span::styled("██", Style::default().fg(rgb(pal.fg))),
        Span::styled(" ", Style::default()),
        Span::styled("██", Style::default().fg(rgb(pal.accent))),
        Span::styled(format!("   {}", pal.title), Style::default().fg(p.fg)),
    ]);

    let mut theme_chips = vec![Span::styled(
        format!("{:<14}", "Themes"),
        Style::default().fg(p.muted),
    )];
    for t in THEMES {
        let active = t.slug.eq_ignore_ascii_case(&app.cfg.theme);
        let style = if active {
            Style::default().fg(p.accent).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(p.muted)
        };
        let dot = if active { "● " } else { "○ " };
        theme_chips.push(Span::styled(format!("{dot}{}  ", t.title), style));
    }

    let dock_text = if app.cfg.include_noctalia {
        "On".to_string()
    } else {
        "Off".to_string()
    };

    let lines = vec![
        swatch_line,
        Line::from(theme_chips),
        Line::from(""),
        kv_row("Theme", pal.title.to_string(), Some("t"), p),
        kv_row(
            "Window style",
            friendly_window_style(&app.cfg.compositor).to_string(),
            Some("c"),
            p,
        ),
        kv_row("Dock & bar", dock_text, Some("n"), p),
    ];

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn render_account(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let body = render_hero_header(
        f,
        area,
        "Your account & drive",
        "Check your user name, region, and drive settings before installing.",
        p,
    );

    let enc_text = if app.cfg.luks_encrypt {
        "On — protects your files with a password".to_string()
    } else {
        "Off".to_string()
    };
    let boot_text = match app.cfg.bootloader {
        BootloaderKind::VprBoot => "Vapour Boot",
        BootloaderKind::SystemdBoot => "Standard",
    };
    let preview_text = if app.cfg.dry_run {
        "Preview only (no changes will be made)".to_string()
    } else {
        "Live install".to_string()
    };

    let lines = vec![
        kv_row(
            "User",
            format!("{} on {}", app.cfg.username, app.cfg.hostname),
            None,
            p,
        ),
        kv_row(
            "Region",
            format!(
                "{} · {} · {}",
                app.cfg.timezone, app.cfg.locale, app.cfg.keymap
            ),
            None,
            p,
        ),
        kv_row("Drive", app.cfg.target_disk.clone(), None, p),
        Line::from(""),
        kv_row("Encryption", enc_text, Some("e"), p),
        kv_row("Boot menu", boot_text.to_string(), Some("b"), p),
        kv_row("Install mode", preview_text, Some("d"), p),
    ];

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn render_review(app: &InstallerApp, f: &mut Frame, area: Rect, pal: &ThemePalette, p: &UiPalette) {
    let body = render_hero_header(
        f,
        area,
        "Ready to install VapourOS",
        "Check your choices below, then confirm to begin.",
        p,
    );

    let confirm_h = 5;
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(6), Constraint::Length(confirm_h)])
        .split(body);

    let where_text = match app.cfg.mode {
        InstallMode::ArchOverlay => "Add to existing Linux".to_string(),
        InstallMode::FreshDiskPacstrap => format!("Fresh install on {}", app.cfg.target_disk),
        InstallMode::AlongsideDualBoot => format!("Alongside other OS on {}", app.cfg.target_disk),
    };
    let look_text = if app.cfg.include_noctalia {
        format!("{} · Dock & bar on", pal.title)
    } else {
        pal.title.to_string()
    };

    let summary_lines = vec![
        kv_row("Where", where_text, None, p),
        kv_row("Apps", profile_label(app.cfg.profile).to_string(), None, p),
        kv_row("Look", look_text, None, p),
        kv_row(
            "Region",
            format!("{} · {}", app.cfg.timezone, app.cfg.locale),
            None,
            p,
        ),
        kv_row(
            "User",
            format!("{} on {}", app.cfg.username, app.cfg.hostname),
            None,
            p,
        ),
    ];
    f.render_widget(
        Paragraph::new(summary_lines).wrap(Wrap { trim: false }),
        parts[0],
    );

    render_confirm_box(app, f, parts[1], p);
}

fn render_confirm_box(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let word = app.cfg.mode.confirmation_word();
    let border_color = if app.cfg.dry_run {
        p.border
    } else if app.cfg.mode == InstallMode::FreshDiskPacstrap {
        p.warn
    } else {
        p.accent
    };

    let block = Block::default()
        .title(Span::styled(
            " Confirm ",
            Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(p.surface));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width < 8 || inner.height == 0 {
        return;
    }

    let prompt_line = if app.cfg.dry_run {
        Line::from(vec![
            Span::styled("  Preview mode — press ", Style::default().fg(p.muted)),
            Span::styled(
                "Enter",
                Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" (or type ", Style::default().fg(p.muted)),
            Span::styled(
                word,
                Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(") to test.", Style::default().fg(p.muted)),
        ])
    } else if app.cfg.mode == InstallMode::FreshDiskPacstrap {
        Line::from(vec![
            Span::styled("  This will erase ", Style::default().fg(p.warn)),
            Span::styled(
                app.cfg.target_disk.as_str(),
                Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
            ),
            Span::styled(". Type ", Style::default().fg(p.muted)),
            Span::styled(
                word,
                Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" and press Enter.", Style::default().fg(p.muted)),
        ])
    } else {
        Line::from(vec![
            Span::styled("  Type ", Style::default().fg(p.muted)),
            Span::styled(
                word,
                Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" and press Enter to begin.", Style::default().fg(p.muted)),
        ])
    };

    let input_line = Line::from(vec![
        Span::styled("  > ", Style::default().fg(p.accent)),
        Span::styled(
            format!(" {}_ ", app.confirm_buf),
            Style::default()
                .bg(p.bg)
                .fg(p.fg)
                .add_modifier(Modifier::BOLD),
        ),
    ]);

    let lines = if inner.height >= 2 {
        vec![prompt_line, input_line]
    } else {
        vec![input_line]
    };
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn render_footer(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(p.border))
        .style(Style::default().bg(p.surface));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let step_keys = match app.step {
        0 => "↑/↓ Choose · Tab Next · q Quit",
        1 => "←/→ Step · Tab Next · q Quit",
        2 => "↑/↓ or p Choose · Tab Next · q Quit",
        3 => "t Theme · c Style · n Dock · Tab Next · q Quit",
        4 => "e Encryption · b Boot · d Preview · Tab Next · q Quit",
        _ => "← Back · Enter Confirm · q Quit",
    };

    let keys_text = format!("{step_keys}  ");
    let min_keys_w = keys_text.chars().count() as u16;

    if !app.status_msg.is_empty() && inner.width > min_keys_w + 18 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(14), Constraint::Length(min_keys_w)])
            .split(inner);
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                format!("  {}", app.status_msg),
                Style::default().fg(p.muted),
            ))),
            cols[0],
        );
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                keys_text,
                Style::default().fg(p.muted),
            )))
            .alignment(Alignment::Right),
            cols[1],
        );
    } else {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                keys_text,
                Style::default().fg(p.muted),
            )))
            .alignment(Alignment::Right),
            inner,
        );
    }
}

fn short_mode_label(mode: InstallMode) -> &'static str {
    match mode {
        InstallMode::ArchOverlay => "Existing",
        InstallMode::FreshDiskPacstrap => "Fresh Disk",
        InstallMode::AlongsideDualBoot => "Dual-Boot",
    }
}

fn profile_label(profile: InstallProfile) -> &'static str {
    match profile {
        InstallProfile::Minimal => "Minimal",
        InstallProfile::Full => "Full",
        InstallProfile::Gaming => "Gaming",
    }
}

fn friendly_window_style(compositor: &str) -> &str {
    match compositor {
        "vapourwc" => "Vapour (Default)",
        "hyprland" => "Hyprland",
        "niri" => "Niri",
        other => other,
    }
}
