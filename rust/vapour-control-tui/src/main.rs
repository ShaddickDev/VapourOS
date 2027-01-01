use clap::{Parser, Subcommand};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::{Frame, Terminal};
use std::io::{self, stdout};
use std::time::Duration;
use vapour_core::arch::{probe_machine, run_doctor, MachineDossier, BUILDING_BLOCKS};
use vapour_core::inventory::{confirm_exact_name, preview_removal, scan_inventory, ComponentEntry};
use vapour_core::noctalia::NoctaliaConfig;
use vapour_core::theme::{
    apply_theme_to_config_dir, hex_to_rgb, read_active_theme, theme_or_default, user_config_dir,
    THEMES,
};

#[derive(Parser, Debug)]
#[command(
    name = "vapour-cc",
    version,
    about = "VapourOS Control Centre — Omarchy + Noctalia + Ryoku 2 Standard"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Run Ryoku 2 style hardware, Vulkan, audio, and gaming health checks
    Doctor,
    /// Print Omarchy-style system component inventory (pacman, AUR, Flatpak, VapourOS)
    Inventory,
    /// Apply a VapourOS rice theme across GTK3/4, Qt, foot, fuzzel, mako, starship & Noctalia
    ApplyTheme { slug: String },
    /// Sync Noctalia settings.toml with the active VapourOS rice theme
    NoctaliaSync,
}

const ROOMS: &[&str] = &[
    "1. Overview & Rashin",
    "2. Rice & Themes",
    "3. Noctalia Shell",
    "4. Compositor & Display",
    "5. Inventory (Omarchy)",
    "6. System & Radios",
    "7. Snapshots & Rollback",
    "8. Gaming & Hardware",
    "9. Doctor & AI",
];

const COMPOSITORS: &[&str] = &["vapourwc (Blood native)", "hyprland", "niri"];

struct CcApp {
    room: usize,
    theme_idx: usize,
    compositor_idx: usize,
    dossier: MachineDossier,
    noctalia: NoctaliaConfig,
    inventory: Vec<ComponentEntry>,
    inv_idx: usize,
    remove_confirm: String,
    removing: bool,
    status: String,
}

impl CcApp {
    fn new() -> Self {
        let cfg_dir = user_config_dir();
        let active = read_active_theme(&cfg_dir);
        let theme_idx = THEMES.iter().position(|t| t.slug == active.slug).unwrap_or(0);
        let noctalia = NoctaliaConfig::load_or_default(&cfg_dir, active);
        let dossier = probe_machine();
        let inventory = scan_inventory();
        Self {
            room: 0,
            theme_idx,
            compositor_idx: 0,
            dossier,
            noctalia,
            inventory,
            inv_idx: 0,
            remove_confirm: String::new(),
            removing: false,
            status: "Omarchy + Noctalia + Ryoku 2 Control Centre  ·  [1-9/Tab] Room  [j/k] Select  [Enter] Apply  [q] Quit".into(),
        }
    }

    fn rgb(hex: &str) -> Color {
        let (r, g, b) = hex_to_rgb(hex);
        Color::Rgb(r, g, b)
    }

    fn apply_selected_theme(&mut self) {
        let pal = &THEMES[self.theme_idx];
        let dir = user_config_dir();
        self.noctalia.sync_theme(pal);
        match apply_theme_to_config_dir(&dir, pal) {
            Ok(files) => {
                let _ = self.noctalia.save(&dir);
                self.status = format!(
                    "Synced `{}` rice across {} configs + Noctalia in {}",
                    pal.title,
                    files.len(),
                    dir.display()
                );
            }
            Err(e) => self.status = format!("Theme apply error: {e}"),
        }
    }

    fn save_noctalia(&mut self, msg: &str) {
        let dir = user_config_dir();
        match self.noctalia.save(&dir) {
            Ok(p) => self.status = format!("{msg} -> saved {}", p.display()),
            Err(e) => self.status = format!("Noctalia save error: {e}"),
        }
    }

    fn render(&self, f: &mut Frame) {
        let pal = &THEMES[self.theme_idx];
        let bg = Self::rgb(pal.bg);
        let surface = Self::rgb(pal.surface);
        let fg = Self::rgb(pal.fg);
        let accent = Self::rgb(pal.accent);
        let accent_fg = Self::rgb(pal.accent_fg);
        let border = Self::rgb(pal.border_unfocused);

        let outer = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(12), Constraint::Length(3)])
            .split(f.area());

        let title = Paragraph::new(Line::from(vec![
            Span::styled(
                "  VAPOUROS CONTROL CENTRE  ",
                Style::default().bg(accent).fg(accent_fg).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "  Omarchy · Noctalia · Ryoku 2  |  Theme: {}  |  Host: {}",
                    pal.title, self.dossier.hostname
                ),
                Style::default().fg(fg),
            ),
        ]))
        .style(Style::default().bg(bg))
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(accent)));
        f.render_widget(title, outer[0]);

        let main = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(28), Constraint::Min(40)])
            .split(outer[1]);

        let nav_items: Vec<ListItem> = ROOMS
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let style = if i == self.room {
                    Style::default().bg(accent).fg(accent_fg).add_modifier(Modifier::BOLD)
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
            .title(format!(" {} ", ROOMS[self.room]))
            .borders(Borders::ALL)
            .style(Style::default().bg(bg).fg(fg))
            .border_style(Style::default().fg(accent));

        match self.room {
            0 => {
                let total_pkgs: usize = BUILDING_BLOCKS.iter().map(|b| b.packages.len()).sum();
                let lines = vec![
                    Line::from("  Rashin Machine Dossier (Ryoku 2 Standard)")
                        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                    Line::from(format!("  Distro:      {}", self.dossier.distro)),
                    Line::from(format!("  Kernel:      {}", self.dossier.kernel)),
                    Line::from(format!("  Memory:      {} MiB", self.dossier.total_mem_mib)),
                    Line::from(format!("  UEFI / TPM2: {} / {}", self.dossier.uefi, self.dossier.tpm2)),
                    Line::from(format!("  Lockdown:    {}", self.dossier.lockdown)),
                    Line::from(format!("  GPUs:        {}", self.dossier.gpu_vendors.join(", "))),
                    Line::from(""),
                    Line::from(format!("  Active Rice Theme:  {} ({})", pal.title, pal.slug)),
                    Line::from(format!("  Compositor:         {}", COMPOSITORS[self.compositor_idx])),
                    Line::from(format!("  Noctalia Shell:     bar={} dock={} sync={}", self.noctalia.bar.enabled, self.noctalia.dock.enabled, self.noctalia.general.wallpaper_color_sync)),
                    Line::from(format!("  Arch Building Blocks: {} groups ({total_pkgs} curated packages)", BUILDING_BLOCKS.len())),
                    Line::from(format!("  Tracked Components:   {} entries in Omarchy inventory", self.inventory.len())),
                ];
                f.render_widget(Paragraph::new(lines).block(panel).wrap(Wrap { trim: false }), main[1]);
            }
            1 => {
                let items: Vec<ListItem> = THEMES
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        let mark = if i == self.theme_idx { "●" } else { "○" };
                        let style = if i == self.theme_idx {
                            Style::default().fg(accent).add_modifier(Modifier::BOLD)
                        } else {
                            Style::default().fg(fg)
                        };
                        ListItem::new(format!(
                            "  {mark} {:12}  mode={:5}  bg={}  accent={}  [Enter to sync all apps]",
                            t.title,
                            if t.is_dark { "dark" } else { "light" },
                            t.bg,
                            t.accent
                        ))
                        .style(style)
                    })
                    .collect();
                f.render_widget(List::new(items).block(panel), main[1]);
            }
            2 => {
                let lines = vec![
                    Line::from("  Noctalia Shell Standard (~/.config/noctalia/settings.toml)")
                        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                    Line::from(format!("  [b] Top Bar Floating:      {} (height={}px, radius={})", self.noctalia.bar.floating, self.noctalia.bar.height, self.noctalia.bar.radius)),
                    Line::from(format!("  [d] Bottom Auto-Hide Dock: {}", self.noctalia.dock.enabled)),
                    Line::from(format!("  [w] Wallpaper Color Sync:  {}", self.noctalia.general.wallpaper_color_sync)),
                    Line::from(format!("  [o] OSD Overlays:          {}", self.noctalia.osd.enabled)),
                    Line::from(format!("  [l] Lock Screen Blur:      {} ({})", self.noctalia.lock_screen.blur, self.noctalia.lock_screen.shortcut)),
                    Line::from(format!("  [c] Clipboard History:     {} ({} entries via {})", self.noctalia.clipboard.enabled, self.noctalia.clipboard.history_limit, self.noctalia.clipboard.backend)),
                    Line::from(format!("  [u] Reboot-to-UEFI Action: {}", self.noctalia.control_center.show_reboot_uefi)),
                    Line::from(""),
                    Line::from("  Press [b/d/w/o/l/c/u] to toggle and live-save settings.toml."),
                ];
                f.render_widget(Paragraph::new(lines).block(panel).wrap(Wrap { trim: false }), main[1]);
            }
            3 => {
                let lines = vec![
                    Line::from(format!("  Active Compositor (press Enter to cycle): {}", COMPOSITORS[self.compositor_idx]))
                        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                    Line::from("  Native Blood Compositor: vapourwc (wlroots 0.20, XWayland on-demand, live gaps)"),
                    Line::from("  Optional Compositors:    hyprland (vapouros.conf), niri (vapouros.kdl)"),
                    Line::from("  Color Pipeline:          Plasma 6 wp_color_manager_v1 (203 cd/m² SDR ref; UI stays sRGB)"),
                    Line::from("  Display Safety:          15-second rollback on untested mode changes"),
                ];
                f.render_widget(Paragraph::new(lines).block(panel).wrap(Wrap { trim: false }), main[1]);
            }
            4 => {
                let mut lines = vec![
                    Line::from(format!(
                        "  Omarchy Component Inventory ({} items) — [j/k] navigate, [x] safe removal preview",
                        self.inventory.len()
                    ))
                    .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                ];
                let start = self.inv_idx.saturating_sub(6);
                for (i, item) in self.inventory.iter().enumerate().skip(start).take(12) {
                    let prefix = if i == self.inv_idx { "▸" } else { " " };
                    lines.push(Line::from(format!(
                        "  {prefix} [{:7}] {:24} {}",
                        item.source.badge(),
                        item.name,
                        item.version
                    )));
                }
                if let Some(cur) = self.inventory.get(self.inv_idx) {
                    let prev = preview_removal(cur);
                    lines.push(Line::from(""));
                    lines.push(Line::from(format!("  Preview: {} (root={})", prev.command, prev.needs_root)));
                    if prev.blocked {
                        lines.push(Line::from(format!(
                            "  GUARDRAIL BLOCKED: {}",
                            if prev.dependents.is_empty() {
                                "inspection-only component".into()
                            } else {
                                format!("required by: {}", prev.dependents.join(", "))
                            }
                        )));
                    } else if self.removing {
                        lines.push(Line::from(format!(
                            "  Type exact name `{}` and Enter (`yes` does nothing): {}_",
                            cur.name, self.remove_confirm
                        )));
                    }
                }
                f.render_widget(Paragraph::new(lines).block(panel).wrap(Wrap { trim: false }), main[1]);
            }
            5 => {
                let lines = vec![
                    Line::from("  System, Audio & Radios").style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                    Line::from("  Audio:     PipeWire + WirePlumber + pipewire-alsa/pulse/jack"),
                    Line::from("  Wi-Fi:     NetworkManager + iwd backend (5 GHz preference + regdom)"),
                    Line::from("  Bluetooth: bluez + bluez-utils (enabled on first boot)"),
                    Line::from("  Firewall:  nftables (default-drop inbound, Steam LAN ports)"),
                    Line::from("  MAC:       AppArmor (complain/enforce profiles)"),
                    Line::from("  Power:     systemctl reboot --firmware-setup (Reboot to UEFI)"),
                ];
                f.render_widget(Paragraph::new(lines).block(panel).wrap(Wrap { trim: false }), main[1]);
            }
            6 => {
                let lines = vec![
                    Line::from("  Btrfs Snapshots & Config Rollback (Ryoku 2 / Omarchy Standard)")
                        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                    Line::from("  Subvolume Layout: @, @home (never formatted), @snapshots, @log, @pkg"),
                    Line::from("  Pacman Hook:      snap-pac creates pre/post snapshots on every update"),
                    Line::from("  Boot Rollback:    Limine / systemd-boot snapshot entries (newest 5 kept)"),
                    Line::from("  Rice Rollback:    install.sh --uninstall restores ~/.local/state/vapour/backup-*"),
                ];
                f.render_widget(Paragraph::new(lines).block(panel).wrap(Wrap { trim: false }), main[1]);
            }
            7 => {
                let lines = vec![
                    Line::from("  Gaming, Vulkan & Anti-Cheat Readiness")
                        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                    Line::from(format!("  GPUs:              {}", self.dossier.gpu_vendors.join(", "))),
                    Line::from(format!("  vm.max_map_count:  {} (target 2147483642)", self.dossier.max_map_count)),
                    Line::from(format!("  /dev/ntsync:       {}", self.dossier.ntsync_present)),
                    Line::from(format!("  Kernel lockdown:   {}", self.dossier.lockdown)),
                    Line::from("  Online Provisioner: vapourised --on-connect --profile gaming (Steam, GameMode, MangoHud, scx-scheds)"),
                    Line::from("  Note: Fortnite Linux EAC enablement is controlled server-side by Epic Games."),
                ];
                f.render_widget(Paragraph::new(lines).block(panel).wrap(Wrap { trim: false }), main[1]);
            }
            _ => {
                let mut lines = vec![
                    Line::from("  VapourOS Doctor (Ryoku 2 Health Diagnostics) & AI Assistant")
                        .style(Style::default().fg(accent).add_modifier(Modifier::BOLD)),
                ];
                for c in run_doctor(&self.dossier) {
                    let badge = if c.ok { "[OK]" } else { "[WARN]" };
                    lines.push(Line::from(format!("  {badge:6} {:24} {}", c.name, c.detail)));
                }
                lines.push(Line::from(""));
                lines.push(Line::from("  AI Assistant: Grok (default) · Optional: Ollama, llama.cpp, OpenAI, Anthropic, Gemini"));
                lines.push(Line::from("  Privacy:      No API keys stored in repo; microphone stays off by default."));
                f.render_widget(Paragraph::new(lines).block(panel).wrap(Wrap { trim: false }), main[1]);
            }
        }

        let footer = Paragraph::new(format!("  {}", self.status))
            .style(Style::default().bg(surface).fg(fg))
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(border)));
        f.render_widget(footer, outer[2]);
    }
}

fn run_tui(app: &mut CcApp) -> io::Result<()> {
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
                    if app.removing && app.room == 4 {
                        match k.code {
                            KeyCode::Esc => {
                                app.removing = false;
                                app.remove_confirm.clear();
                            }
                            KeyCode::Backspace => {
                                app.remove_confirm.pop();
                            }
                            KeyCode::Char(c) => app.remove_confirm.push(c),
                            KeyCode::Enter => {
                                if let Some(cur) = app.inventory.get(app.inv_idx) {
                                    if confirm_exact_name(&cur.name, &app.remove_confirm) {
                                        let prev = preview_removal(cur);
                                        app.status = format!("Confirmed! Run in terminal: {}", prev.command);
                                    } else {
                                        app.status = format!("Exact name `{}` required (`yes` is ignored).", cur.name);
                                    }
                                }
                                app.removing = false;
                                app.remove_confirm.clear();
                            }
                            _ => {}
                        }
                        continue;
                    }
                    match k.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        KeyCode::Tab => app.room = (app.room + 1) % ROOMS.len(),
                        KeyCode::BackTab => app.room = (app.room + ROOMS.len() - 1) % ROOMS.len(),
                        KeyCode::Char(c) if ('1'..='9').contains(&c) => {
                            app.room = (c as usize) - ('1' as usize);
                        }
                        KeyCode::Down | KeyCode::Char('j') => match app.room {
                            1 => app.theme_idx = (app.theme_idx + 1) % THEMES.len(),
                            4 if !app.inventory.is_empty() => {
                                app.inv_idx = (app.inv_idx + 1) % app.inventory.len();
                            }
                            _ => {}
                        },
                        KeyCode::Up | KeyCode::Char('k') => match app.room {
                            1 => app.theme_idx = (app.theme_idx + THEMES.len() - 1) % THEMES.len(),
                            4 if !app.inventory.is_empty() => {
                                app.inv_idx = (app.inv_idx + app.inventory.len() - 1) % app.inventory.len();
                            }
                            _ => {}
                        },
                        KeyCode::Enter => match app.room {
                            1 => app.apply_selected_theme(),
                            3 => {
                                app.compositor_idx = (app.compositor_idx + 1) % COMPOSITORS.len();
                                app.status = format!("Compositor selected: {}", COMPOSITORS[app.compositor_idx]);
                            }
                            _ => {}
                        },
                        KeyCode::Char('x') if app.room == 4 => {
                            if let Some(cur) = app.inventory.get(app.inv_idx) {
                                let prev = preview_removal(cur);
                                if prev.blocked {
                                    app.status = "Removal blocked by Omarchy guardrail (dependents or inspection-only).".into();
                                } else {
                                    app.removing = true;
                                    app.remove_confirm.clear();
                                }
                            }
                        }
                        KeyCode::Char('b') if app.room == 2 => {
                            app.noctalia.bar.floating = !app.noctalia.bar.floating;
                            app.save_noctalia("Toggled Noctalia floating bar");
                        }
                        KeyCode::Char('d') if app.room == 2 => {
                            app.noctalia.dock.enabled = !app.noctalia.dock.enabled;
                            app.save_noctalia("Toggled Noctalia auto-hide dock");
                        }
                        KeyCode::Char('w') if app.room == 2 => {
                            app.noctalia.general.wallpaper_color_sync = !app.noctalia.general.wallpaper_color_sync;
                            app.save_noctalia("Toggled wallpaper color sync");
                        }
                        KeyCode::Char('o') if app.room == 2 => {
                            app.noctalia.osd.enabled = !app.noctalia.osd.enabled;
                            app.save_noctalia("Toggled Noctalia OSD");
                        }
                        KeyCode::Char('l') if app.room == 2 => {
                            app.noctalia.lock_screen.blur = !app.noctalia.lock_screen.blur;
                            app.save_noctalia("Toggled lock screen blur");
                        }
                        KeyCode::Char('c') if app.room == 2 => {
                            app.noctalia.clipboard.enabled = !app.noctalia.clipboard.enabled;
                            app.save_noctalia("Toggled clipboard history");
                        }
                        KeyCode::Char('u') if app.room == 2 => {
                            app.noctalia.control_center.show_reboot_uefi = !app.noctalia.control_center.show_reboot_uefi;
                            app.save_noctalia("Toggled Reboot-to-UEFI action");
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
    let cli = Cli::parse();
    match cli.cmd {
        Some(Cmd::Doctor) => {
            let d = probe_machine();
            println!("VapourOS Doctor (Rashin · {})", d.hostname);
            for c in run_doctor(&d) {
                println!("  [{}] {:24} {}", if c.ok { "OK  " } else { "WARN" }, c.name, c.detail);
            }
        }
        Some(Cmd::Inventory) => {
            let items = scan_inventory();
            println!("VapourOS Omarchy Component Inventory ({} items):", items.len());
            for item in items.iter().take(40) {
                println!("  [{:7}] {:24} {}", item.source.badge(), item.name, item.version);
            }
        }
        Some(Cmd::ApplyTheme { slug }) => {
            let pal = theme_or_default(&slug);
            let dir = user_config_dir();
            match apply_theme_to_config_dir(&dir, pal) {
                Ok(files) => {
                    let mut n = NoctaliaConfig::load_or_default(&dir, pal);
                    n.sync_theme(pal);
                    let _ = n.save(&dir);
                    println!("Applied VapourOS `{}` rice ({} files + Noctalia) in {}", pal.title, files.len(), dir.display());
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some(Cmd::NoctaliaSync) => {
            let dir = user_config_dir();
            let active = read_active_theme(&dir);
            let mut n = NoctaliaConfig::load_or_default(&dir, active);
            n.sync_theme(active);
            match n.save(&dir) {
                Ok(p) => println!("Synced Noctalia ({}) -> {}", active.title, p.display()),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        None => {
            let mut app = CcApp::new();
            if let Err(e) = run_tui(&mut app) {
                eprintln!("vapour-cc error: {e}");
                std::process::exit(1);
            }
        }
    }
}
