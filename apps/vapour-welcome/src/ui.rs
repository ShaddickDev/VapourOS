use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Padding, Paragraph, Wrap};
use ratatui::Frame;
use vapour_core::ai::AiMode;
use vapour_core::theme::{hex_to_rgb, ThemePalette};

use crate::{Step, WelcomeApp};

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
            muted: blend(fg, bg, 0.44),
            accent: rgb(pal.accent),
            accent_fg: rgb(pal.accent_fg),
            border: rgb(pal.border_unfocused),
        }
    }
}

fn centered_frame(area: Rect, max_w: u16, max_h: u16) -> Rect {
    let w = area.width.min(max_w);
    let h = area.height.min(max_h);
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(h) / 2;
    Rect::new(x, y, w, h)
}

fn hairline(width: u16, c: UiColors) -> Line<'static> {
    let len = (width as usize).clamp(8, 64);
    Line::from(Span::styled("─".repeat(len), Style::default().fg(c.border)))
}

fn step_dots(step: Step, c: UiColors) -> Line<'static> {
    let idx = step.index();
    let mut spans = Vec::with_capacity(Step::TOTAL * 2);
    for i in 0..Step::TOTAL {
        if i > 0 {
            spans.push(Span::raw(" "));
        }
        if i == idx {
            spans.push(Span::styled("●", Style::default().fg(c.accent)));
        } else {
            spans.push(Span::styled("○", Style::default().fg(c.border)));
        }
    }
    Line::from(spans)
}

fn key_pill(key: &'static str, c: UiColors) -> Span<'static> {
    Span::styled(
        format!(" {key} "),
        Style::default()
            .bg(c.surface)
            .fg(c.accent)
            .add_modifier(Modifier::BOLD),
    )
}

fn accent_pill(key: &'static str, c: UiColors) -> Span<'static> {
    Span::styled(
        format!(" {key} "),
        Style::default()
            .bg(c.accent)
            .fg(c.accent_fg)
            .add_modifier(Modifier::BOLD),
    )
}

fn on_off(v: bool) -> &'static str {
    if v {
        "On"
    } else {
        "Off"
    }
}

pub fn render(f: &mut Frame, app: &WelcomeApp) {
    let c = UiColors::from_theme(&app.theme);
    let root = f.area();

    // Calm flat backdrop derived from the active theme.
    f.render_widget(Block::default().style(Style::default().bg(c.bg)), root);

    let frame_area = centered_frame(root, 70, 24);
    let inner_w = frame_area.width.saturating_sub(4);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // top header / dots
            Constraint::Min(8),    // body
            Constraint::Length(2), // quiet footer
        ])
        .split(frame_area);

    render_header(f, chunks[0], app, c);
    match app.step {
        Step::Welcome => render_welcome(f, chunks[1], inner_w, app, c),
        Step::Permissions => render_permissions(f, chunks[1], inner_w, c),
        Step::AiSetup => render_ai_setup(f, chunks[1], inner_w, app, c),
        Step::Ready => render_ready(f, chunks[1], inner_w, c),
    }
    render_footer(f, chunks[2], app, c);
}

fn render_header(f: &mut Frame, area: Rect, app: &WelcomeApp, c: UiColors) {
    let line = if app.step == Step::Welcome {
        Line::from(vec![
            Span::styled(
                "VapourOS",
                Style::default().fg(c.muted).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  ·  {}", app.theme.title),
                Style::default().fg(c.muted),
            ),
        ])
    } else {
        let mut dots = step_dots(app.step, c);
        dots.spans.push(Span::styled(
            format!("   {}/{}", app.step.index() + 1, Step::TOTAL),
            Style::default().fg(c.muted),
        ));
        dots
    };

    let p = Paragraph::new(line)
        .block(Block::default().padding(Padding::horizontal(2)))
        .style(Style::default().bg(c.bg));
    f.render_widget(p, area);
}

fn render_welcome(f: &mut Frame, area: Rect, w: u16, app: &WelcomeApp, c: UiColors) {
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Welcome to VapourOS",
            Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Your desktop is ready. Take a one-minute look around, or head straight in.",
            Style::default().fg(c.muted),
        )),
        Line::from(""),
        hairline(w, c),
        Line::from(""),
        Line::from(vec![
            Span::styled("Theme       ", Style::default().fg(c.muted)),
            Span::styled(app.theme.title, Style::default().fg(c.fg)),
        ]),
        Line::from(""),
        Line::from(vec![
            accent_pill("Enter", c),
            Span::styled(
                "  Start quick tour",
                Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            key_pill("Esc", c),
            Span::styled("  Skip to desktop", Style::default().fg(c.muted)),
        ]),
    ];

    let p = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(Block::default().padding(Padding::horizontal(2)))
        .style(Style::default().bg(c.bg));
    f.render_widget(p, area);
}

fn render_permissions(f: &mut Frame, area: Rect, w: u16, c: UiColors) {
    let lines = vec![
        Line::from(Span::styled(
            "Admin commands: run0 & sudo",
            Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        hairline(w, c),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "run0",
                Style::default().fg(c.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  (recommended)", Style::default().fg(c.muted)),
        ]),
        Line::from(Span::styled(
            "Modern admin command backed by Polkit and isolated systemd sessions. No setuid binary, and a tinted prompt so you always know when you are running as root.",
            Style::default().fg(c.fg),
        )),
        Line::from(vec![
            Span::styled("Example  ", Style::default().fg(c.muted)),
            Span::styled("run0 pacman -Syu", Style::default().fg(c.accent)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "sudo",
                Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  (classic)", Style::default().fg(c.muted)),
        ]),
        Line::from(Span::styled(
            "Still installed and ready whenever a guide or script expects sudo.",
            Style::default().fg(c.fg),
        )),
        Line::from(vec![
            Span::styled("Example  ", Style::default().fg(c.muted)),
            Span::styled("sudo pacman -Syu", Style::default().fg(c.muted)),
        ]),
    ];

    let p = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(Block::default().padding(Padding::horizontal(2)))
        .style(Style::default().bg(c.bg));
    f.render_widget(p, area);
}

fn render_ai_setup(f: &mut Frame, area: Rect, w: u16, app: &WelcomeApp, c: UiColors) {
    let mode_desc = match app.ai.mode {
        AiMode::Off => "Off — nothing runs until you turn it on",
        AiMode::Local => "Local — private, runs on your machine",
        AiMode::Subscription => "Cloud — uses your own API key",
        AiMode::Hybrid => "Hybrid — local models plus cloud fallback",
    };

    let mut lines = vec![
        Line::from(Span::styled(
            "AI setup (optional)",
            Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "Completely optional. Change anything here now or anytime later in Settings.",
            Style::default().fg(c.muted),
        )),
        Line::from(""),
        hairline(w, c),
        Line::from(""),
        Line::from(vec![
            key_pill("m", c),
            Span::styled("  Mode       ", Style::default().fg(c.muted)),
            Span::styled(
                WelcomeApp::ai_mode_short(app.ai.mode),
                Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(Span::styled(
            format!("      {mode_desc}"),
            Style::default().fg(c.muted),
        )),
        Line::from(""),
        Line::from(vec![
            key_pill("o", c),
            Span::styled("  Odysseus   ", Style::default().fg(c.muted)),
            Span::styled(on_off(app.ai.odysseus_enabled), Style::default().fg(c.fg)),
            Span::styled("   local workspace", Style::default().fg(c.muted)),
        ]),
        Line::from(vec![
            key_pill("j", c),
            Span::styled("  Ajax       ", Style::default().fg(c.muted)),
            Span::styled(on_off(app.ai.ajax_enabled), Style::default().fg(c.fg)),
            Span::styled(
                "   local model · unlocks Dionysus theme",
                Style::default().fg(c.muted),
            ),
        ]),
        Line::from(vec![
            key_pill("a", c),
            Span::styled("  Auto       ", Style::default().fg(c.muted)),
            Span::styled(
                format!("Pick defaults for this machine ({})", app.ai.local_model),
                Style::default().fg(c.fg),
            ),
        ]),
    ];

    if let Some(status) = &app.status {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            status.clone(),
            Style::default().fg(c.accent),
        )));
    }

    let p = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(Block::default().padding(Padding::horizontal(2)))
        .style(Style::default().bg(c.bg));
    f.render_widget(p, area);
}

fn render_ready(f: &mut Frame, area: Rect, w: u16, c: UiColors) {
    let shortcuts: &[(&str, &str)] = &[
        ("App launcher", "Super + Space"),
        ("Settings", "Ctrl + Space  (vapour-cc)"),
        ("Terminal", "Super + Enter"),
        ("Wallpaper", "vapour-cc wallpaper toggle"),
    ];

    let mut lines = vec![
        Line::from(Span::styled(
            "You are all set",
            Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "Four shortcuts to keep handy.",
            Style::default().fg(c.muted),
        )),
        Line::from(""),
        hairline(w, c),
        Line::from(""),
    ];

    for (label, keys) in shortcuts {
        lines.push(Line::from(vec![
            Span::styled(format!("{label:<14}"), Style::default().fg(c.muted)),
            Span::styled(*keys, Style::default().fg(c.fg)),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        accent_pill("Enter", c),
        Span::styled(
            "  Start using VapourOS",
            Style::default().fg(c.fg).add_modifier(Modifier::BOLD),
        ),
    ]));

    let p = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(Block::default().padding(Padding::horizontal(2)))
        .style(Style::default().bg(c.bg));
    f.render_widget(p, area);
}

fn render_footer(f: &mut Frame, area: Rect, app: &WelcomeApp, c: UiColors) {
    let hint = match app.step {
        Step::Welcome => "Enter Start tour · Esc Skip",
        Step::Permissions | Step::AiSetup => "Enter Next · ← Back · Esc Skip",
        Step::Ready => "Enter Finish · ← Back · Esc Skip",
    };

    let p = Paragraph::new(Line::from(Span::styled(hint, Style::default().fg(c.muted))))
        .alignment(Alignment::Left)
        .block(Block::default().padding(Padding::horizontal(2)))
        .style(Style::default().bg(c.bg));
    f.render_widget(p, area);
}
