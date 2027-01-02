use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;
use vapour_core::arch::{BuildingBlockKind, BUILDING_BLOCKS};
use vapour_core::install_plan::{InstallMode, InstallProfile};
use vapour_core::theme::{hex_to_rgb, theme_or_default, ThemePalette, THEMES};

use crate::{InstallerApp, STEPS};

const SHIP_HEX: &str = "#58a6ff";
const RUST_HEX: &str = "#dea584";
const BLOOD_HEX: &str = "#cf1020";
const OK_HEX: &str = "#56d364";

const FAST_PATH_PILL: &str = " Fast Install · zstd -T0 · 16x DL ";

#[derive(Clone, Copy)]
struct UiPalette {
    bg: Color,
    surface: Color,
    elevated: Color,
    fg: Color,
    muted: Color,
    accent: Color,
    accent_fg: Color,
    border: Color,
    ship: Color,
    rust: Color,
    blood: Color,
    ok: Color,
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
            accent_fg: rgb(pal.accent_fg),
            border: rgb(pal.border_unfocused),
            ship: rgb(SHIP_HEX),
            rust: rgb(RUST_HEX),
            blood: rgb(BLOOD_HEX),
            ok: rgb(OK_HEX),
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

/// Smooth tri-color gradient: Ship #58a6ff -> Rust #dea584 -> Blood #cf1020.
fn brand_gradient_color(t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let ship = hex_to_rgb(SHIP_HEX);
    let rust = hex_to_rgb(RUST_HEX);
    let blood = hex_to_rgb(BLOOD_HEX);
    if t < 0.5 {
        mix_color(ship, rust, t * 2.0)
    } else {
        mix_color(rust, blood, (t - 0.5) * 2.0)
    }
}

pub fn render(app: &InstallerApp, f: &mut Frame) {
    let pal = theme_or_default(&app.cfg.theme);
    let p = UiPalette::from_theme(pal);
    let area = f.area();

    // Fill background cleanly to prevent stale terminal cells.
    f.render_widget(Block::default().style(Style::default().bg(p.bg)), area);

    if area.width < 42 || area.height < 10 {
        render_too_small(f, area, &p);
        return;
    }

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Min(6),
            Constraint::Length(2),
        ])
        .split(area);

    render_accent_bar(f, root[0]);
    render_header(app, f, root[1], pal, &p);

    if area.width >= 66 {
        let rail_width = if area.width >= 90 { 24 } else { 20 };
        let body = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(rail_width), Constraint::Min(30)])
            .split(root[2]);
        render_step_rail(app, f, body[0], pal, &p);
        render_content_pane(app, f, body[1], pal, &p);
    } else {
        render_content_pane(app, f, root[2], pal, &p);
    }

    render_footer(app, f, root[3], &p);
}

fn render_too_small(f: &mut Frame, area: Rect, p: &UiPalette) {
    if area.height == 0 || area.width == 0 {
        return;
    }
    let y = area.y + area.height.saturating_sub(1) / 2;
    let line_area = Rect::new(area.x, y, area.width, 1);
    let msg = Paragraph::new(Line::from(vec![Span::styled(
        "Resize terminal to at least 42×10",
        Style::default().fg(p.muted),
    )]))
    .alignment(Alignment::Center);
    f.render_widget(msg, line_area);
}

fn render_accent_bar(f: &mut Frame, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let w = area.width as usize;
    let denom = w.saturating_sub(1).max(1) as f32;
    let spans: Vec<Span> = (0..w)
        .map(|i| {
            let color = brand_gradient_color(i as f32 / denom);
            Span::styled("▀", Style::default().fg(color))
        })
        .collect();
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn render_header(app: &InstallerApp, f: &mut Frame, area: Rect, pal: &ThemePalette, p: &UiPalette) {
    let header_bg = Block::default()
        .style(Style::default().bg(p.surface))
        .borders(Borders::BOTTOM)
        .border_style(Style::default().fg(p.border));
    let inner = header_bg.inner(area);
    f.render_widget(header_bg, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let step_label = format!("  {} / {}  {}", app.step + 1, STEPS.len(), STEPS[app.step]);
    let left_spans = vec![
        Span::styled(
            "  VapourOS",
            Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled("  Installer", Style::default().fg(p.muted)),
        Span::styled("   ·", Style::default().fg(p.border)),
        Span::styled(step_label, Style::default().fg(p.accent)),
    ];

    let pill_width = FAST_PATH_PILL.chars().count() as u16 + 2;
    if inner.width >= pill_width + 38 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(24), Constraint::Length(pill_width)])
            .split(inner);

        f.render_widget(Paragraph::new(Line::from(left_spans)), cols[0]);

        let pill = Paragraph::new(Line::from(vec![
            Span::styled(
                FAST_PATH_PILL,
                Style::default()
                    .bg(p.elevated)
                    .fg(p.ship)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("  ", Style::default().bg(p.surface)),
        ]))
        .alignment(Alignment::Right);
        f.render_widget(pill, cols[1]);
    } else {
        let mut compact = left_spans;
        compact.push(Span::styled(
            format!("  ·  {}", pal.title),
            Style::default().fg(p.muted),
        ));
        f.render_widget(Paragraph::new(Line::from(compact)), inner);
    }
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

        let num = format!(" {} ", i + 1);
        let label = format!(" {title}");
        let pad_len = (inner.width as usize).saturating_sub(num.len() + 2 + label.len());
        let padding = " ".repeat(pad_len);

        lines.push(Line::from(vec![
            Span::styled(num, Style::default().bg(row_bg).fg(p.muted)),
            Span::styled(
                dot,
                Style::default()
                    .bg(row_bg)
                    .fg(dot_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(label, text_style.bg(row_bg)),
            Span::styled(padding, Style::default().bg(row_bg)),
        ]));
    }
    f.render_widget(Paragraph::new(lines), chunks[0]);

    if chunks[1].height >= 3 {
        let mode_short = short_mode_label(app.cfg.mode);
        let run_badge = if app.cfg.dry_run {
            Span::styled("DRY-RUN · Safe", Style::default().fg(p.rust))
        } else {
            Span::styled(
                "LIVE · Writes disk",
                Style::default().fg(p.blood).add_modifier(Modifier::BOLD),
            )
        };
        let summary = vec![
            Line::from(vec![
                Span::styled("  ", Style::default()),
                Span::styled("● ", Style::default().fg(p.accent)),
                Span::styled(pal.title, Style::default().fg(p.fg)),
            ]),
            Line::from(vec![
                Span::styled("  ", Style::default()),
                Span::styled(mode_short, Style::default().fg(p.muted)),
            ]),
            Line::from(vec![Span::styled("  ", Style::default()), run_badge]),
        ];
        f.render_widget(Paragraph::new(summary), chunks[1]);
    }
}

fn render_content_pane(
    app: &InstallerApp,
    f: &mut Frame,
    area: Rect,
    pal: &ThemePalette,
    p: &UiPalette,
) {
    let pad_x = if area.width >= 60 { 3 } else { 2 };
    let content = Rect {
        x: area.x.saturating_add(pad_x),
        y: area.y.saturating_add(1),
        width: area.width.saturating_sub(pad_x * 2),
        height: area.height.saturating_sub(1),
    };
    if content.width < 12 || content.height < 4 {
        return;
    }

    match app.step {
        0 => render_mode(app, f, content, p),
        1 => render_preflight(app, f, content, p),
        2 => render_blocks(app, f, content, p),
        3 => render_rice(app, f, content, pal, p),
        4 => render_system(app, f, content, p),
        _ => render_review(app, f, content, pal, p),
    }
}

fn render_section_header(
    f: &mut Frame,
    area: Rect,
    title: &str,
    subtitle: &str,
    p: &UiPalette,
) -> Rect {
    let header_h = if area.height >= 6 { 3 } else { 2 };
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(header_h), Constraint::Min(1)])
        .split(area);

    let mut lines = vec![Line::from(Span::styled(
        title,
        Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
    ))];
    if header_h >= 3 {
        lines.push(Line::from(Span::styled(
            subtitle,
            Style::default().fg(p.muted),
        )));
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), parts[0]);
    parts[1]
}

fn kv_line<'a>(label: &'a str, value: String, hint: Option<&'a str>, p: &UiPalette) -> Line<'a> {
    let mut spans = vec![
        Span::styled(format!("  {label:<16}"), Style::default().fg(p.muted)),
        Span::styled(value, Style::default().fg(p.fg)),
    ];
    if let Some(h) = hint {
        spans.push(Span::styled(
            format!("   ({h})"),
            Style::default().fg(p.muted),
        ));
    }
    Line::from(spans)
}

fn render_mode(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let body = render_section_header(
        f,
        area,
        "Choose how to install",
        "Layer onto Arch, install fresh on a drive, or dual-boot alongside another OS.",
        p,
    );

    let modes = [
        (
            InstallMode::ArchOverlay,
            "Layer VapourOS rice, shell & packages on an existing Arch/CachyOS install.",
        ),
        (
            InstallMode::FreshDiskPacstrap,
            "Clean pacstrap onto Btrfs subvolumes with optional LUKS2 encryption.",
        ),
        (
            InstallMode::AlongsideDualBoot,
            "Install into free disk space using XBOOTLDR or a dedicated ESP.",
        ),
    ];

    let mut lines = Vec::new();
    for (mode, desc) in modes {
        let selected = mode == app.cfg.mode;
        let mark = if selected { "●" } else { "○" };
        let bg = if selected { p.elevated } else { p.bg };
        let title_color = if selected { p.accent } else { p.fg };
        let confirm_tag = format!("confirm: {}", mode.confirmation_word());

        let header_line = Line::from(vec![
            Span::styled(
                format!(" {mark}  "),
                Style::default()
                    .bg(bg)
                    .fg(if selected { p.accent } else { p.muted })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                mode.title(),
                Style::default()
                    .bg(bg)
                    .fg(title_color)
                    .add_modifier(if selected {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            ),
            Span::styled(
                format!("   [{confirm_tag}] "),
                Style::default().bg(bg).fg(p.muted),
            ),
        ]);
        lines.push(header_line);
        lines.push(Line::from(vec![Span::styled(
            format!("     {desc}"),
            Style::default().bg(bg).fg(p.muted),
        )]));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(vec![
        Span::styled(
            "  Fast-Path: ",
            Style::default().fg(p.ship).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "Direct Arch pacstrap — zero live-to-disk squashfs rsync.",
            Style::default().fg(p.muted),
        ),
    ]));

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn render_preflight(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let body = render_section_header(
        f,
        area,
        "Hardware & readiness check",
        "Detected machine profile and pre-install health checks.",
        p,
    );

    let d = &app.dossier;
    let boot_mode = if d.uefi { "UEFI" } else { "Legacy BIOS" };
    let gpus = if d.gpu_vendors.is_empty() {
        "Unknown".into()
    } else {
        d.gpu_vendors.join(", ")
    };
    let disks = if app.disks.is_empty() {
        "None detected".into()
    } else {
        app.disks.join("  ·  ")
    };

    let mut lines = vec![
        kv_line("Host", format!("{}  ·  {}", d.hostname, d.kernel), None, p),
        kv_line(
            "Memory",
            format!("{} MiB  ·  {boot_mode}", d.total_mem_mib),
            None,
            p,
        ),
        kv_line("Graphics", gpus, None, p),
        kv_line("Disks", disks, None, p),
        Line::from(""),
        Line::from(Span::styled(
            "  Checks",
            Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
        )),
    ];

    for c in &app.doctor_checks {
        let (badge, color) = if c.ok {
            (" OK ", p.ok)
        } else {
            ("WARN", p.rust)
        };
        lines.push(Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled(
                badge,
                Style::default()
                    .bg(p.surface)
                    .fg(color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("  {:<22}", c.name), Style::default().fg(p.fg)),
            Span::styled(c.detail.as_str(), Style::default().fg(p.muted)),
        ]));
    }

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn is_block_included(app: &InstallerApp, kind: BuildingBlockKind) -> bool {
    match kind {
        BuildingBlockKind::BaseKernel
        | BuildingBlockKind::GraphicsWayland
        | BuildingBlockKind::PortalsSecurity
        | BuildingBlockKind::AudioNetBt
        | BuildingBlockKind::DesktopRice => true,
        BuildingBlockKind::DevCli => {
            matches!(
                app.cfg.profile,
                InstallProfile::Full | InstallProfile::Gaming
            )
        }
        BuildingBlockKind::GamingOptional => app.cfg.profile == InstallProfile::Gaming,
        BuildingBlockKind::CompositorsShellOptional => {
            app.cfg.include_noctalia || app.cfg.compositor != "vapourwc"
        }
    }
}

fn render_blocks(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let body = render_section_header(
        f,
        area,
        "Packages & building blocks",
        "Choose a curated profile. VapourOS installs clean Arch packages directly.",
        p,
    );

    let profiles = [
        (InstallProfile::Minimal, "Minimal"),
        (InstallProfile::Full, "Full"),
        (InstallProfile::Gaming, "Gaming"),
    ];

    let mut pill_spans = vec![Span::styled("  Profile  ", Style::default().fg(p.muted))];
    for (prof, label) in profiles {
        let active = prof == app.cfg.profile;
        let style = if active {
            Style::default()
                .bg(p.accent)
                .fg(p.accent_fg)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().bg(p.surface).fg(p.muted)
        };
        pill_spans.push(Span::styled(format!(" {label} "), style));
        pill_spans.push(Span::styled("  ", Style::default()));
    }
    pill_spans.push(Span::styled(
        format!("{} pkgs selected   (p)", app.cfg.selected_packages().len()),
        Style::default().fg(p.muted),
    ));

    let mut lines = vec![Line::from(pill_spans), Line::from("")];

    for b in BUILDING_BLOCKS {
        let included = is_block_included(app, b.kind);
        let mark = if included { "✓" } else { "○" };
        let mark_color = if included { p.ok } else { p.muted };
        let title_color = if included { p.fg } else { p.muted };
        let count = format!("{} pkgs", b.packages.len());
        let tag = if b.required { "core" } else { "optional" };

        lines.push(Line::from(vec![
            Span::styled(format!("  {mark}  "), Style::default().fg(mark_color)),
            Span::styled(format!("{:<24}", b.title), Style::default().fg(title_color)),
            Span::styled(
                format!("{count:<9} {tag:<10}"),
                Style::default().fg(p.muted),
            ),
            Span::styled(b.description, Style::default().fg(p.muted)),
        ]));
    }

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn render_rice(app: &InstallerApp, f: &mut Frame, area: Rect, pal: &ThemePalette, p: &UiPalette) {
    let body = render_section_header(
        f,
        area,
        "Look & desktop shell",
        "Cycle themes to preview colors live across this installer.",
        p,
    );

    let swatch_line = Line::from(vec![
        Span::styled("  Palette         ", Style::default().fg(p.muted)),
        Span::styled("██", Style::default().fg(rgb(pal.bg))),
        Span::styled(" ", Style::default()),
        Span::styled("██", Style::default().fg(rgb(pal.surface))),
        Span::styled(" ", Style::default()),
        Span::styled("██", Style::default().fg(rgb(pal.fg))),
        Span::styled(" ", Style::default()),
        Span::styled("██", Style::default().fg(rgb(pal.accent))),
        Span::styled(
            format!("   {}  ({}, {})", pal.title, pal.bg, pal.accent),
            Style::default().fg(p.muted),
        ),
    ]);

    let mut theme_chips = vec![Span::styled(
        "  Available       ",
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

    let noctalia = if app.cfg.include_noctalia {
        "On  (bar, dock, launcher, OSD, lock, control center)".into()
    } else {
        "Off".into()
    };

    let lines = vec![
        swatch_line,
        Line::from(theme_chips),
        Line::from(""),
        kv_line("Theme", pal.title.to_string(), Some("t"), p),
        kv_line("Compositor", app.cfg.compositor.clone(), Some("c"), p),
        kv_line("Noctalia Shell", noctalia, Some("n"), p),
        Line::from(""),
        kv_line(
            "Synced targets",
            "vapourwc, vapour-desk, Noctalia, foot, GTK3/4, Qt, fuzzel, mako, starship, Hyprland/Niri".into(),
            None,
            p,
        ),
    ];

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn render_system(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let body = render_section_header(
        f,
        area,
        "System, disk & boot",
        "Verify target storage, encryption, bootloader, and regional settings.",
        p,
    );

    let luks = if app.cfg.luks_encrypt {
        "On  (LUKS2 · Argon2id)".into()
    } else {
        "Off".into()
    };
    let dry_run = if app.cfg.dry_run {
        "On  (safe preview — no changes written)".into()
    } else {
        "Off (live execution enabled)".into()
    };

    let mut lines = vec![
        kv_line("Target disk", app.cfg.target_disk.clone(), None, p),
        kv_line(
            "Identity",
            format!("{}  ·  user: {}", app.cfg.hostname, app.cfg.username),
            None,
            p,
        ),
        kv_line(
            "Region",
            format!(
                "{}  ·  keymap: {}  ·  {}",
                app.cfg.locale, app.cfg.keymap, app.cfg.timezone
            ),
            None,
            p,
        ),
        Line::from(""),
        kv_line("Encryption", luks, Some("e"), p),
        kv_line("Bootloader", app.cfg.bootloader.name().into(), Some("b"), p),
        kv_line("Dry-run mode", dry_run, Some("d"), p),
    ];

    if app.cfg.mode == InstallMode::FreshDiskPacstrap {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled(
                "  Note  ",
                Style::default().fg(p.rust).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "Fresh Disk mode will partition {} after final confirmation.",
                    app.cfg.target_disk
                ),
                Style::default().fg(p.muted),
            ),
        ]));
    }

    if app.disks.len() > 1 {
        lines.push(Line::from(""));
        lines.push(kv_line("Detected", app.disks.join("  ·  "), None, p));
    }

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body);
}

fn estimate_minutes(mode: InstallMode, profile: InstallProfile) -> (f32, f32, f32) {
    let base_vapour = match mode {
        InstallMode::ArchOverlay => 1.5,
        InstallMode::AlongsideDualBoot => 2.5,
        InstallMode::FreshDiskPacstrap => 3.0,
    };
    let prof_add = match profile {
        InstallProfile::Minimal => 0.0,
        InstallProfile::Full => 0.8,
        InstallProfile::Gaming => 1.8,
    };
    let vapour = base_vapour + prof_add;
    let omarchy = vapour * 2.8 + 1.5;
    let arch_manual = vapour * 4.5 + 6.0;
    (vapour, omarchy, arch_manual)
}

fn progress_bar<'a>(ratio: f32, width: usize, fill: Color, track: Color) -> Vec<Span<'a>> {
    let filled = ((ratio.clamp(0.0, 1.0)) * width as f32).round() as usize;
    let filled = filled.min(width);
    let empty = width.saturating_sub(filled);
    vec![
        Span::styled("█".repeat(filled), Style::default().fg(fill)),
        Span::styled("░".repeat(empty), Style::default().fg(track)),
    ]
}

fn render_review(app: &InstallerApp, f: &mut Frame, area: Rect, pal: &ThemePalette, p: &UiPalette) {
    let body = render_section_header(
        f,
        area,
        "Review & install",
        "Check your summary and fast-path speed gains before confirming.",
        p,
    );

    let confirm_h = 3;
    let main_parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(8), Constraint::Length(confirm_h)])
        .split(body);

    let top_h = if main_parts[0].width >= 76 { 10 } else { 14 };
    let has_plan_space = main_parts[0].height >= top_h + 4;

    if main_parts[0].width >= 76 {
        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints(if has_plan_space {
                vec![Constraint::Length(top_h), Constraint::Min(3)]
            } else {
                vec![Constraint::Min(top_h)]
            })
            .split(main_parts[0]);

        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(52), Constraint::Percentage(48)])
            .split(sections[0]);

        render_review_summary(app, f, cols[0], pal, p);
        render_fast_path_telemetry(app, f, cols[1], p);

        if has_plan_space && sections.len() > 1 {
            render_plan_preview(app, f, sections[1], p);
        }
    } else {
        let mut lines = build_summary_lines(app, pal, p);
        lines.push(Line::from(""));
        lines.extend(build_telemetry_lines(app, p, 14));
        f.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }),
            main_parts[0],
        );
    }

    render_confirm_bar(app, f, main_parts[1], p);
}

fn build_summary_lines<'a>(app: &InstallerApp, pal: &ThemePalette, p: &UiPalette) -> Vec<Line<'a>> {
    let pkg_count = app.cfg.selected_packages().len();
    let enc = if app.cfg.luks_encrypt {
        "LUKS2 (Argon2id)"
    } else {
        "Off"
    };
    let exec = if app.cfg.dry_run {
        "Dry-run (safe preview)"
    } else {
        "Live (applies changes)"
    };
    let noctalia = if app.cfg.include_noctalia {
        " + Noctalia"
    } else {
        ""
    };
    vec![
        Line::from(Span::styled(
            "  Summary",
            Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
        )),
        kv_line("Mode", short_mode_label(app.cfg.mode).into(), None, p),
        kv_line("Target disk", app.cfg.target_disk.clone(), None, p),
        kv_line(
            "Profile",
            format!("{}  ({pkg_count} pkgs)", app.cfg.profile.slug()),
            None,
            p,
        ),
        kv_line("Encryption", enc.into(), None, p),
        kv_line("Bootloader", app.cfg.bootloader.name().into(), None, p),
        kv_line("Theme", pal.title.into(), None, p),
        kv_line(
            "Desktop",
            format!("{}{noctalia}", app.cfg.compositor),
            None,
            p,
        ),
        kv_line(
            "Region",
            format!("{} · {}", app.cfg.locale, app.cfg.timezone),
            None,
            p,
        ),
        kv_line("Execution", exec.into(), None, p),
    ]
}

fn render_review_summary(
    app: &InstallerApp,
    f: &mut Frame,
    area: Rect,
    pal: &ThemePalette,
    p: &UiPalette,
) {
    let lines = build_summary_lines(app, pal, p);
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn build_telemetry_lines<'a>(app: &InstallerApp, p: &UiPalette, bar_w: usize) -> Vec<Line<'a>> {
    let (vapour, omarchy, arch_manual) = estimate_minutes(app.cfg.mode, app.cfg.profile);
    let max_t = arch_manual.max(1.0);

    let bar_row = |label: &'a str, mins: f32, color: Color| -> Line<'a> {
        let mut spans = vec![Span::styled(
            format!("  {label:<12}"),
            Style::default().fg(if color == p.ship { p.fg } else { p.muted }),
        )];
        spans.extend(progress_bar(mins / max_t, bar_w, color, p.surface));
        spans.push(Span::styled(
            format!("  ~{mins:.1}m"),
            Style::default().fg(color),
        ));
        Line::from(spans)
    };

    vec![
        Line::from(Span::styled(
            "  Estimated Install Time",
            Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
        )),
        bar_row("VapourOS", vapour, p.ship),
        bar_row("Omarchy", omarchy, p.rust),
        bar_row("Arch manual", arch_manual, p.blood),
        Line::from(""),
        Line::from(Span::styled(
            "  Fast-Path Optimizations",
            Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled("  ● ", Style::default().fg(p.ship)),
            Span::styled(
                "16x parallel downloads (pacman)",
                Style::default().fg(p.muted),
            ),
        ]),
        Line::from(vec![
            Span::styled("  ● ", Style::default().fg(p.rust)),
            Span::styled(
                "zstd -T0 initramfs & pkg compression",
                Style::default().fg(p.muted),
            ),
        ]),
        Line::from(vec![
            Span::styled("  ● ", Style::default().fg(p.blood)),
            Span::styled(
                "Single-pass chroot · async Btrfs (zstd:1)",
                Style::default().fg(p.muted),
            ),
        ]),
    ]
}

fn render_fast_path_telemetry(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let block = Block::default()
        .borders(Borders::LEFT)
        .border_style(Style::default().fg(p.border));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let bar_w = (inner.width as usize).saturating_sub(24).clamp(6, 16);
    let lines = build_telemetry_lines(app, p, bar_w);
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn render_plan_preview(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let steps = app.cfg.build_steps();
    let max_lines = area.height.saturating_sub(1) as usize;
    let mut lines = vec![Line::from(Span::styled(
        format!("  Execution Plan ({} steps)", steps.len()),
        Style::default().fg(p.fg).add_modifier(Modifier::BOLD),
    ))];
    for (i, step) in steps.iter().enumerate().take(max_lines) {
        lines.push(Line::from(vec![
            Span::styled(format!("  {}. ", i + 1), Style::default().fg(p.accent)),
            Span::styled(step.as_str(), Style::default().fg(p.muted)),
        ]));
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

fn render_confirm_bar(app: &InstallerApp, f: &mut Frame, area: Rect, p: &UiPalette) {
    let word = app.cfg.mode.confirmation_word();
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(p.border))
        .style(Style::default().bg(p.surface));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let guard_hint = if app.cfg.mode == InstallMode::FreshDiskPacstrap {
        format!("Confirm target disk {} — type ", app.cfg.target_disk)
    } else {
        "Type ".to_string()
    };

    let line = Line::from(vec![
        Span::styled(format!("  {guard_hint}"), Style::default().fg(p.fg)),
        Span::styled(
            word,
            Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" + Enter: ", Style::default().fg(p.fg)),
        Span::styled(
            format!(" {}_ ", app.confirm_buf),
            Style::default()
                .bg(p.bg)
                .fg(p.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("   (or r to apply rice now)", Style::default().fg(p.muted)),
    ]);
    let pad_y = inner.height.saturating_sub(1) / 2;
    let text_area = Rect::new(inner.x, inner.y.saturating_add(pad_y), inner.width, 1);
    f.render_widget(Paragraph::new(line), text_area);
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
        0 => "Tab/←/→ Step · j/k Mode · q Quit",
        2 => "Tab/←/→ Step · p Profile · q Quit",
        3 => "Tab/←/→ Step · t Theme · c Compositor · n Noctalia · q Quit",
        4 => "Tab/←/→ Step · e LUKS2 · b Bootloader · d Dry-run · q Quit",
        5 => "Tab/←/→ Step · Type word + Enter · r Apply rice · q Quit",
        _ => "Tab/←/→ Step · p Profile · t Theme · q Quit",
    };

    let status_text = format!("  {}", app.status_msg);
    let keys_text = format!("{step_keys}  ");
    let min_keys_w = keys_text.chars().count() as u16;

    if inner.width > min_keys_w + 22 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(16), Constraint::Length(min_keys_w)])
            .split(inner);
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                status_text,
                Style::default().fg(p.muted),
            ))),
            cols[0],
        );
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                keys_text,
                Style::default().fg(p.fg),
            )))
            .alignment(Alignment::Right),
            cols[1],
        );
    } else {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                format!("  {step_keys}"),
                Style::default().fg(p.muted),
            ))),
            inner,
        );
    }
}

fn short_mode_label(mode: InstallMode) -> &'static str {
    match mode {
        InstallMode::ArchOverlay => "Arch Overlay",
        InstallMode::FreshDiskPacstrap => "Fresh Disk",
        InstallMode::AlongsideDualBoot => "Dual-Boot",
    }
}
