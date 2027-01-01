use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Tabs, Wrap};
use ratatui::{Frame, Terminal};
use std::io::{self, stdout};
use std::time::Duration;
use vapour_core::arch::{list_block_disks, probe_machine, run_doctor, BUILDING_BLOCKS};
use vapour_core::install_plan::{BootloaderKind, InstallConfig, InstallMode, InstallProfile};
use vapour_core::noctalia::NoctaliaConfig;
use vapour_core::theme::{
    apply_theme_to_config_dir, hex_to_rgb, theme_or_default, user_config_dir, THEMES,
};

#[derive(Parser, Debug)]
#[command(
    name = "vapour-installer",
    version,
    about = "VapourOS Independent Installer (Omarchy / Ryoku 2 interface + VapourOS rice)"
)]
struct Args {
    /// Installation mode: overlay | disk | alongside
    #[arg(long, default_value = "overlay")]
    mode: String,
    /// Arch building-block profile: minimal | full | gaming
    #[arg(long, default_value = "full")]
    profile: String,
    /// VapourOS rice theme slug
    #[arg(long, default_value = "stardust")]
    theme: String,
    /// Primary Wayland compositor: vapourwc | hyprland | niri
    #[arg(long, default_value = "vapourwc")]
    compositor: String,
    /// Preview actions without modifying disks or packages
    #[arg(long)]
    dry_run: bool,
    /// Print the resolved installation plan to stdout and exit
    #[arg(long)]
    plan: bool,
    /// Apply VapourOS rice + Noctalia config to user config dir and exit
    #[arg(long)]
    apply_rice: bool,
}

const STEPS: &[&str] = &[
    "1. Mode",
    "2. Preflight",
    "3. Building Blocks",
    "4. Rice & Shell",
    "5. System & Boot",
    "6. Review & Confirm",
];

struct InstallerApp {
    step: usize,
    cfg: InstallConfig,
    disks: Vec<String>,
    confirm_buf: String,
    status_msg: String,
    theme_idx: usize,
    compositor_idx: usize,
}

const COMPOSITORS: &[&str] = &["vapourwc", "hyprland", "niri"];

impl InstallerApp {
    fn from_args(args: &Args) -> Self {
        let mode = match args.mode.as_str() {
            "disk" | "whole" => InstallMode::FreshDiskPacstrap,
            "alongside" | "dualboot" => InstallMode::AlongsideDualBoot,
            _ => InstallMode::ArchOverlay,
        };
        let theme_idx = THEMES
            .iter()
            .position(|t| t.slug.eq_ignore_ascii_case(&args.theme))
            .unwrap_or(0);
        let compositor_idx = COMPOSITORS
            .iter()
            .position(|c| c.eq_ignore_ascii_case(&args.compositor))
            .unwrap_or(0);
        let disks = list_block_disks();
        let target_disk = disks
            .first()
            .and_then(|d| d.split_whitespace().next())
            .unwrap_or("/dev/nvme0n1")
            .to_string();
        let cfg = InstallConfig {
            mode,
            profile: InstallProfile::from_slug(&args.profile),
            theme: THEMES[theme_idx].slug.into(),
            compositor: COMPOSITORS[compositor_idx].into(),
            target_disk,
            dry_run: args.dry_run,
            ..InstallConfig::default()
        };
        Self {
            step: 0,
            cfg,
            disks,
            confirm_buf: String::new(),
            status_msg: "Independent Arch installer — no live-to-disk rsync. Press Tab/Enter to navigate, q to quit.".into(),
            theme_idx,
            compositor_idx,
        }
    }

    fn rgb(&self, hex: &str) -> Color {
        let (r, g, b) = hex_to_rgb(hex);
        Color::Rgb(r, g, b)
    }

    fn render(&self, f: &mut Frame) {
        let pal = theme_or_default(&self.cfg.theme);
        let bg = self.rgb(pal.bg);
        let surface = self.rgb(pal.surface);
        let fg = self.rgb(pal.fg);
        let accent = self.rgb(pal.accent);
        let accent_fg = self.rgb(pal.accent_fg);
        let border = self.rgb(pal.border_unfocused);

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
                Style::default().bg(accent).fg(accent_fg).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "  Independent Omarchy/Ryoku2 Installer  ·  Theme: {}  ·  {} pkgs",
                    pal.title,
                    self.cfg.selected_packages().len()
                ),
                Style::default().fg(fg),
            ),
        ]))
        .style(Style::default().bg(bg))
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(accent)));
        f.render_widget(header, root[0]);

        let tabs = Tabs::new(STEPS.iter().copied())
            .select(self.step)
            .style(Style::default().bg(surface).fg(fg))
            .highlight_style(Style::default().fg(accent).add_modifier(Modifier::BOLD))
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(border)));
        f.render_widget(tabs, root[1]);

        let body_block = Block::default()
            .title(format!(" {} ", STEPS[self.step]))
            .borders(Borders::ALL)
            .style(Style::default().bg(bg).fg(fg))
            .border_style(Style::default().fg(accent));

        match self.step {
            0 => {
                let modes = [
                    InstallMode::ArchOverlay,
                    InstallMode::FreshDiskPacstrap,
                    InstallMode::AlongsideDualBoot,
                ];
                let items: Vec<ListItem> = modes
                    .iter()
                    .map(|m| {
                        let mark = if *m == self.cfg.mode { "●" } else { "○" };
                        let style = if *m == self.cfg.mode {
                            Style::default().fg(accent).add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(fg)
                        };
                        ListItem::new(format!("  {mark}  {}  [confirm: {}]", m.title(), m.confirmation_word())).style(style)
                    })
                    .collect();
                f.render_widget(List::new(items).block(body_block), root[2]);
            }
            1 => {
                let d = probe_machine();
                let checks = run_doctor(&d);
                let mut lines = vec![
                    Line::from(format!("  Host: {}  ·  Kernel: {}  ·  RAM: {} MiB", d.hostname, d.kernel, d.total_mem_mib)),
                    Line::from(format!("  GPUs: {}", d.gpu_vendors.join(", "))),
                    Line::from(format!("  Disks: {}", self.disks.join(" | "))),
                    Line::from(""),
                ];
                for c in checks {
                    let badge = if c.ok { "[OK]" } else { "[WARN]" };
                    lines.push(Line::from(format!("  {badge:6} {:24} {}", c.name, c.detail)));
                }
                f.render_widget(Paragraph::new(lines).block(body_block).wrap(Wrap { trim: false }), root[2]);
            }
            2 => {
                let mut items = vec![ListItem::new(format!(
                    "  Active Profile (press 'p' to cycle): {}  ({} Arch packages selected)",
                    self.cfg.profile.slug().to_uppercase(),
                    self.cfg.selected_packages().len()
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
                f.render_widget(List::new(items).block(body_block), root[2]);
            }
            3 => {
                let lines = vec![
                    Line::from(format!("  VapourOS Rice Theme (press 't' to cycle — live preview!): {}", pal.title))
                        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                    Line::from(format!("    bg={}  surface={}  fg={}  accent={}", pal.bg, pal.surface, pal.fg, pal.accent)),
                    Line::from(""),
                    Line::from(format!("  Primary Compositor (press 'c' to cycle): {}", self.cfg.compositor)),
                    Line::from(format!(
                        "  Noctalia Shell Standard (press 'n' to toggle): {}",
                        if self.cfg.include_noctalia { "ENABLED (bar, dock, launcher, OSD, lock, CC)" } else { "disabled" }
                    )),
                    Line::from("  Synced Targets: vapourwc, vapour-desk, Noctalia, foot, GTK3/4, Qt/kdeglobals, fuzzel, mako, starship, Hyprland/Niri"),
                ];
                f.render_widget(Paragraph::new(lines).block(body_block).wrap(Wrap { trim: false }), root[2]);
            }
            4 => {
                let lines = vec![
                    Line::from(format!("  Target Disk:  {}", self.cfg.target_disk)),
                    Line::from(format!("  Hostname:     {}   ·   User: {}", self.cfg.hostname, self.cfg.username)),
                    Line::from(format!("  Locale:       {}   ·   Keymap: {}   ·   TZ: {}", self.cfg.locale, self.cfg.keymap, self.cfg.timezone)),
                    Line::from(format!(
                        "  LUKS2 Encrypt (press 'e' to toggle): {}",
                        if self.cfg.luks_encrypt { "ENABLED (Argon2id)" } else { "disabled" }
                    )),
                    Line::from(format!(
                        "  Bootloader (press 'b' to toggle):    {}",
                        self.cfg.bootloader.name()
                    )),
                    Line::from(format!(
                        "  Dry-Run Mode (press 'd' to toggle):  {}",
                        if self.cfg.dry_run { "ON (safe preview)" } else { "OFF (will execute)" }
                    )),
                ];
                f.render_widget(Paragraph::new(lines).block(body_block).wrap(Wrap { trim: false }), root[2]);
            }
            _ => {
                let mut lines: Vec<Line> = self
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
                        self.cfg.mode.confirmation_word(),
                        self.confirm_buf
                    ))
                    .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                );
                f.render_widget(Paragraph::new(lines).block(body_block).wrap(Wrap { trim: false }), root[2]);
            }
        }

        let footer = Paragraph::new(format!(
            "  {}  |  [Tab/←/→] Step  [t] Theme  [p] Profile  [q] Quit",
            self.status_msg
        ))
        .style(Style::default().bg(surface).fg(fg))
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(border)));
        f.render_widget(footer, root[3]);
    }
}

fn run_tui(app: &mut InstallerApp) -> io::Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let backend = ratatui::backend::CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;

    let res = (|| -> io::Result<()> {
        loop {
            terminal.draw(|f| app.render(f))?;
            if event::poll(Duration::from_millis(120))? {
                if let Event::Key(k) = event::read()? {
                    if k.kind != KeyEventKind::Press {
                        continue;
                    }
                    if app.step == STEPS.len() - 1 {
                        match k.code {
                            KeyCode::Char(c) if c.is_ascii_uppercase() => {
                                app.confirm_buf.push(c);
                                continue;
                            }
                            KeyCode::Backspace => {
                                app.confirm_buf.pop();
                                continue;
                            }
                            KeyCode::Enter => {
                                if app.cfg.verify_confirmation(&app.confirm_buf) {
                                    let cfg_dir = user_config_dir();
                                    let pal = theme_or_default(&app.cfg.theme);
                                    if app.cfg.dry_run {
                                        app.status_msg = format!(
                                            "DRY-RUN verified ({} steps, {} pkgs). Pass --no-dry-run or run install.sh on Arch.",
                                            app.cfg.build_steps().len(),
                                            app.cfg.selected_packages().len()
                                        );
                                    } else {
                                        match apply_theme_to_config_dir(&cfg_dir, pal) {
                                            Ok(files) => {
                                                let _ = NoctaliaConfig::for_theme(pal).save(&cfg_dir);
                                                app.status_msg = format!(
                                                    "Applied VapourOS `{}` rice ({} files + Noctalia config) to {}",
                                                    pal.title,
                                                    files.len(),
                                                    cfg_dir.display()
                                                );
                                            }
                                            Err(e) => app.status_msg = format!("Error: {e}"),
                                        }
                                    }
                                    app.confirm_buf.clear();
                                } else {
                                    app.status_msg = format!(
                                        "Confirmation mismatch — type `{}` exactly.",
                                        app.cfg.mode.confirmation_word()
                                    );
                                }
                                continue;
                            }
                            _ => {}
                        }
                    }
                    match k.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        KeyCode::Tab | KeyCode::Right => app.step = (app.step + 1) % STEPS.len(),
                        KeyCode::BackTab | KeyCode::Left => {
                            app.step = (app.step + STEPS.len() - 1) % STEPS.len()
                        }
                        KeyCode::Up | KeyCode::Char('k') if app.step == 0 => {
                            app.cfg.mode = match app.cfg.mode {
                                InstallMode::ArchOverlay => InstallMode::AlongsideDualBoot,
                                InstallMode::FreshDiskPacstrap => InstallMode::ArchOverlay,
                                InstallMode::AlongsideDualBoot => InstallMode::FreshDiskPacstrap,
                            };
                        }
                        KeyCode::Down | KeyCode::Char('j') if app.step == 0 => {
                            app.cfg.mode = match app.cfg.mode {
                                InstallMode::ArchOverlay => InstallMode::FreshDiskPacstrap,
                                InstallMode::FreshDiskPacstrap => InstallMode::AlongsideDualBoot,
                                InstallMode::AlongsideDualBoot => InstallMode::ArchOverlay,
                            };
                        }
                        KeyCode::Char('p') => {
                            app.cfg.profile = match app.cfg.profile {
                                InstallProfile::Minimal => InstallProfile::Full,
                                InstallProfile::Full => InstallProfile::Gaming,
                                InstallProfile::Gaming => InstallProfile::Minimal,
                            };
                        }
                        KeyCode::Char('t') => {
                            app.theme_idx = (app.theme_idx + 1) % THEMES.len();
                            app.cfg.theme = THEMES[app.theme_idx].slug.into();
                        }
                        KeyCode::Char('c') => {
                            app.compositor_idx = (app.compositor_idx + 1) % COMPOSITORS.len();
                            app.cfg.compositor = COMPOSITORS[app.compositor_idx].into();
                        }
                        KeyCode::Char('n') => app.cfg.include_noctalia = !app.cfg.include_noctalia,
                        KeyCode::Char('e') => app.cfg.luks_encrypt = !app.cfg.luks_encrypt,
                        KeyCode::Char('b') => {
                            app.cfg.bootloader = match app.cfg.bootloader {
                                BootloaderKind::SystemdBoot => BootloaderKind::Limine,
                                BootloaderKind::Limine => BootloaderKind::SystemdBoot,
                            };
                        }
                        KeyCode::Char('d') => app.cfg.dry_run = !app.cfg.dry_run,
                        KeyCode::Char('r') => {
                            let cfg_dir = user_config_dir();
                            let pal = theme_or_default(&app.cfg.theme);
                            match apply_theme_to_config_dir(&cfg_dir, pal) {
                                Ok(files) => {
                                    let _ = NoctaliaConfig::for_theme(pal).save(&cfg_dir);
                                    app.status_msg = format!(
                                        "Synced VapourOS `{}` rice ({} files) to {}",
                                        pal.title,
                                        files.len(),
                                        cfg_dir.display()
                                    );
                                }
                                Err(e) => app.status_msg = format!("Rice error: {e}"),
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    })();

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    res
}

fn main() {
    let args = Args::parse();
    let mut app = InstallerApp::from_args(&args);

    if args.apply_rice {
        let dir = user_config_dir();
        let pal = theme_or_default(&app.cfg.theme);
        match apply_theme_to_config_dir(&dir, pal) {
            Ok(files) => {
                let _ = NoctaliaConfig::for_theme(pal).save(&dir);
                println!("VapourOS rice `{}` applied ({} files + Noctalia) in {}", pal.title, files.len(), dir.display());
            }
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    if args.plan {
        println!("VapourOS Independent Installer Plan");
        println!("  Mode:       {}", app.cfg.mode.title());
        println!("  Profile:    {} ({} Arch building-block packages)", app.cfg.profile.slug(), app.cfg.selected_packages().len());
        println!("  Rice Theme: {}", app.cfg.theme);
        println!("  Compositor: {} (Noctalia Shell: {})", app.cfg.compositor, app.cfg.include_noctalia);
        println!("  Bootloader: {} (LUKS2: {})", app.cfg.bootloader.name(), app.cfg.luks_encrypt);
        println!("Steps:");
        for (i, step) in app.cfg.build_steps().iter().enumerate() {
            println!("  {}. {step}", i + 1);
        }
        return;
    }

    if let Err(e) = run_tui(&mut app) {
        eprintln!("vapour-installer error: {e}");
        std::process::exit(1);
    }
}
