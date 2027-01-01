mod ui;

use clap::{Parser, Subcommand};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::Terminal;
use std::io::{self, stdout};
use std::time::Duration;
use vapour_core::arch::{probe_machine, run_doctor, DoctorCheck, MachineDossier};
use vapour_core::inventory::{
    confirm_exact_name, preview_removal, scan_inventory, ComponentEntry, RemovalPreview,
};
use vapour_core::noctalia::NoctaliaConfig;
use vapour_core::theme::{
    apply_theme_with_mode, read_active_theme, read_wallpaper_mode, theme_or_default,
    user_config_dir, WallpaperMode, THEMES,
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
    /// Auto-detect locale, timezone, XKB layout, and console keymap via HTTPS geolocation
    AutoRegion,
    /// Switch active wallpaper mode between still plate and low-overhead live mode
    Wallpaper { mode: String },
}

pub const ROOMS: &[&str] = &[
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

pub const COMPOSITORS: &[&str] = &["vapourwc (Blood native)", "hyprland", "niri"];

pub struct CcApp {
    pub room: usize,
    pub theme_idx: usize,
    pub wallpaper_mode: WallpaperMode,
    pub compositor_idx: usize,
    pub dossier: MachineDossier,
    pub doctor_checks: Vec<DoctorCheck>,
    pub noctalia: NoctaliaConfig,
    pub inventory: Vec<ComponentEntry>,
    pub inv_idx: usize,
    pub cached_preview: Option<RemovalPreview>,
    pub remove_confirm: String,
    pub removing: bool,
    pub status: String,
}

impl CcApp {
    fn new() -> Self {
        let cfg_dir = user_config_dir();
        let active = read_active_theme(&cfg_dir);
        let wallpaper_mode = read_wallpaper_mode(&cfg_dir);
        let theme_idx = THEMES
            .iter()
            .position(|t| t.slug == active.slug)
            .unwrap_or(0);
        let noctalia = NoctaliaConfig::load_or_default(&cfg_dir, active);
        let dossier = probe_machine();
        let doctor_checks = run_doctor(&dossier);
        let inventory = scan_inventory();
        let cached_preview = inventory.first().map(preview_removal);
        Self {
            room: 0,
            theme_idx,
            wallpaper_mode,
            compositor_idx: 0,
            dossier,
            doctor_checks,
            noctalia,
            inventory,
            inv_idx: 0,
            cached_preview,
            remove_confirm: String::new(),
            removing: false,
            status: "VapourOS Control Centre  ·  [1-9/Tab] Room  [j/k] Select  [m] Live/Still  [Enter] Apply  [q] Quit".into(),
        }
    }

    fn refresh_preview(&mut self) {
        self.cached_preview = self.inventory.get(self.inv_idx).map(preview_removal);
    }

    fn apply_selected_theme(&mut self) {
        let pal = &THEMES[self.theme_idx];
        let dir = user_config_dir();
        self.noctalia.sync_theme(pal);
        match apply_theme_with_mode(&dir, pal, self.wallpaper_mode) {
            Ok(files) => {
                let _ = self.noctalia.save(&dir);
                self.status = format!(
                    "Synced `{}` ({}) across {} configs + Noctalia in {}",
                    pal.title,
                    self.wallpaper_mode.as_str(),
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

    fn handle_key(&mut self, code: KeyCode) -> bool {
        if self.removing && self.room == 4 {
            match code {
                KeyCode::Esc => {
                    self.removing = false;
                    self.remove_confirm.clear();
                }
                KeyCode::Backspace => {
                    self.remove_confirm.pop();
                }
                KeyCode::Char(c) => self.remove_confirm.push(c),
                KeyCode::Enter => {
                    if let Some(prev) = &self.cached_preview {
                        if confirm_exact_name(&prev.component, &self.remove_confirm) {
                            self.status = format!("Confirmed! Run in terminal: {}", prev.command);
                        } else {
                            self.status = format!(
                                "Exact name `{}` required (`yes` is ignored).",
                                prev.component
                            );
                        }
                    }
                    self.removing = false;
                    self.remove_confirm.clear();
                }
                _ => {}
            }
            return false;
        }
        match code {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Tab => self.room = (self.room + 1) % ROOMS.len(),
            KeyCode::BackTab => self.room = (self.room + ROOMS.len() - 1) % ROOMS.len(),
            KeyCode::Char(c) if ('1'..='9').contains(&c) => {
                self.room = (c as usize) - ('1' as usize);
            }
            KeyCode::Down | KeyCode::Char('j') => match self.room {
                1 => self.theme_idx = (self.theme_idx + 1) % THEMES.len(),
                4 if !self.inventory.is_empty() => {
                    self.inv_idx = (self.inv_idx + 1) % self.inventory.len();
                    self.refresh_preview();
                }
                _ => {}
            },
            KeyCode::Up | KeyCode::Char('k') => match self.room {
                1 => self.theme_idx = (self.theme_idx + THEMES.len() - 1) % THEMES.len(),
                4 if !self.inventory.is_empty() => {
                    self.inv_idx = (self.inv_idx + self.inventory.len() - 1) % self.inventory.len();
                    self.refresh_preview();
                }
                _ => {}
            },
            KeyCode::Enter => match self.room {
                1 => self.apply_selected_theme(),
                3 => {
                    self.compositor_idx = (self.compositor_idx + 1) % COMPOSITORS.len();
                    self.status =
                        format!("Compositor selected: {}", COMPOSITORS[self.compositor_idx]);
                }
                _ => {}
            },
            KeyCode::Char('x') if self.room == 4 => {
                if let Some(prev) = &self.cached_preview {
                    if prev.blocked {
                        self.status =
                            "Removal blocked by Omarchy guardrail (dependents or inspection-only)."
                                .into();
                    } else {
                        self.removing = true;
                        self.remove_confirm.clear();
                    }
                }
            }
            KeyCode::Char('b') if self.room == 2 => {
                self.noctalia.bar.floating = !self.noctalia.bar.floating;
                self.save_noctalia("Toggled Noctalia floating bar");
            }
            KeyCode::Char('d') if self.room == 2 => {
                self.noctalia.dock.enabled = !self.noctalia.dock.enabled;
                self.save_noctalia("Toggled Noctalia auto-hide dock");
            }
            KeyCode::Char('w') if self.room == 2 => {
                self.noctalia.general.wallpaper_color_sync =
                    !self.noctalia.general.wallpaper_color_sync;
                self.save_noctalia("Toggled wallpaper color sync");
            }
            KeyCode::Char('o') if self.room == 2 => {
                self.noctalia.osd.enabled = !self.noctalia.osd.enabled;
                self.save_noctalia("Toggled Noctalia OSD");
            }
            KeyCode::Char('l') if self.room == 2 => {
                self.noctalia.lock_screen.blur = !self.noctalia.lock_screen.blur;
                self.save_noctalia("Toggled lock screen blur");
            }
            KeyCode::Char('c') if self.room == 2 => {
                self.noctalia.clipboard.enabled = !self.noctalia.clipboard.enabled;
                self.save_noctalia("Toggled clipboard history");
            }
            KeyCode::Char('m') if self.room == 1 => {
                self.wallpaper_mode = self.wallpaper_mode.toggle();
                self.apply_selected_theme();
            }
            KeyCode::Char('u') if self.room == 2 => {
                self.noctalia.control_center.show_reboot_uefi =
                    !self.noctalia.control_center.show_reboot_uefi;
                self.save_noctalia("Toggled Reboot-to-UEFI action");
            }
            _ => {}
        }
        false
    }
}

fn run_tui(app: &mut CcApp) -> io::Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let backend = ratatui::backend::CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;

    let res = (|| -> io::Result<()> {
        loop {
            terminal.draw(|f| ui::render(app, f))?;
            if event::poll(Duration::from_millis(120))? {
                if let Event::Key(k) = event::read()? {
                    if k.kind == KeyEventKind::Press && app.handle_key(k.code) {
                        break;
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
                println!(
                    "  [{}] {:24} {}",
                    if c.ok { "OK  " } else { "WARN" },
                    c.name,
                    c.detail
                );
            }
        }
        Some(Cmd::Inventory) => {
            let items = scan_inventory();
            println!(
                "VapourOS Omarchy Component Inventory ({} items):",
                items.len()
            );
            for item in items.iter().take(40) {
                println!(
                    "  [{:7}] {:24} {}",
                    item.source.badge(),
                    item.name,
                    item.version
                );
            }
        }
        Some(Cmd::ApplyTheme { slug }) => {
            let pal = theme_or_default(&slug);
            let dir = user_config_dir();
            let mode = read_wallpaper_mode(&dir);
            match apply_theme_with_mode(&dir, pal, mode) {
                Ok(files) => {
                    let mut n = NoctaliaConfig::load_or_default(&dir, pal);
                    n.sync_theme(pal);
                    let _ = n.save(&dir);
                    println!(
                        "Applied VapourOS `{}` rice ({}, {} files + Noctalia) in {}",
                        pal.title,
                        mode.as_str(),
                        files.len(),
                        dir.display()
                    );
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
        Some(Cmd::AutoRegion) => {
            let r = vapour_core::geo::detect_region_online();
            println!(
                "VapourOS Auto Region (source: {})\n  country:    {}\n  locale:     {}\n  xkb_layout: {}\n  keymap:     {}\n  timezone:   {}",
                r.source, r.country_code, r.locale, r.xkb_layout, r.keymap, r.timezone
            );
        }
        Some(Cmd::Wallpaper { mode }) => {
            let dir = user_config_dir();
            let active = read_active_theme(&dir);
            let wp_mode = WallpaperMode::from_slug(&mode);
            match apply_theme_with_mode(&dir, active, wp_mode) {
                Ok(_) => println!(
                    "VapourOS wallpaper set to `{}` for `{}` (preset={}, {} Hz, pause_on_fullscreen=true)",
                    wp_mode.as_str(), active.title, active.live_preset, active.live_hz
                ),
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
