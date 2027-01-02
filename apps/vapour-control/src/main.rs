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
    apply_theme_full, read_active_theme, read_wallpaper_mode, theme_or_default, user_config_dir,
    RiceGeometry, WallpaperMode, BAR_EDGES, BAR_STYLES, NERD_FONTS, THEMES,
};

#[derive(Parser, Debug)]
#[command(
    name = "vapour-cc",
    version,
    about = "VapourOS Administrator Settings — YaST2-style Control Centre"
)]
struct Cli {
    /// Open directly to a specific module (system, appearance, hardware, software, security, gaming, diagnostics)
    #[arg(long)]
    module: Option<String>,

    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Run system hardware, Vulkan, audio, and gaming health checks
    Doctor,
    /// Print system component inventory (pacman, AUR, Flatpak, VapourOS)
    Inventory,
    /// Apply a VapourOS rice theme across GTK3/4, Qt, foot, fuzzel, mako, starship & Noctalia
    ApplyTheme { slug: String },
    /// Sync Noctalia settings.toml with the active VapourOS theme and geometry
    NoctaliaSync,
    /// Auto-detect locale, timezone, XKB layout, and console keymap via HTTPS geolocation
    AutoRegion,
    /// Switch active wallpaper mode between still, live, or toggle
    Wallpaper { mode: String },
    /// Adjust corner radius, border width, gaps, bar edge/style, and Nerd Font family
    Geometry {
        #[arg(long)]
        radius: Option<u16>,
        #[arg(long)]
        border: Option<u16>,
        #[arg(long)]
        gaps_in: Option<u16>,
        #[arg(long)]
        gaps_out: Option<u16>,
        #[arg(long)]
        edge: Option<String>,
        #[arg(long)]
        bar_style: Option<String>,
        #[arg(long)]
        font: Option<String>,
    },
}

pub struct YastCategory {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub subtitle: &'static str,
}

pub const CATEGORIES: &[YastCategory] = &[
    YastCategory {
        id: "system",
        label: "System",
        icon: "⚙",
        subtitle: "Machine dossier, kernel, locale & services",
    },
    YastCategory {
        id: "appearance",
        label: "Appearance",
        icon: "◧",
        subtitle: "Themes, corners, bar edge, Nerd Fonts & wallpaper",
    },
    YastCategory {
        id: "hardware",
        label: "Hardware",
        icon: "⎚",
        subtitle: "Compositor, display pipeline, audio & radios",
    },
    YastCategory {
        id: "software",
        label: "Software",
        icon: "◫",
        subtitle: "Package inventory, Arch blocks & safe removal",
    },
    YastCategory {
        id: "security",
        label: "Security",
        icon: "⛨",
        subtitle: "Btrfs snapshots, nftables, AppArmor & UEFI",
    },
    YastCategory {
        id: "gaming",
        label: "Gaming",
        icon: "◈",
        subtitle: "Vulkan, ntsync, EAC readiness & vapourised",
    },
    YastCategory {
        id: "diagnostics",
        label: "Diagnostics",
        icon: "✦",
        subtitle: "System Doctor & AI assistant settings",
    },
];

pub const COMPOSITORS: &[&str] = &["vapourwc (native)", "hyprland", "niri"];

pub struct CcApp {
    pub cat: usize,
    pub theme_idx: usize,
    pub wallpaper_mode: WallpaperMode,
    pub geometry: RiceGeometry,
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
    fn new(initial_module: Option<&str>) -> Self {
        let cfg_dir = user_config_dir();
        let active = read_active_theme(&cfg_dir);
        let wallpaper_mode = read_wallpaper_mode(&cfg_dir);
        let geometry = RiceGeometry::load_or_default(&cfg_dir);
        let theme_idx = THEMES
            .iter()
            .position(|t| t.slug == active.slug)
            .unwrap_or(0);
        let mut noctalia = NoctaliaConfig::load_or_default(&cfg_dir, active);
        noctalia.sync_geometry(&geometry);
        let dossier = probe_machine();
        let doctor_checks = run_doctor(&dossier);
        let inventory = scan_inventory();
        let cached_preview = inventory.first().map(preview_removal);
        let cat = initial_module
            .and_then(|m| {
                let m = m.to_ascii_lowercase();
                if m == "display" {
                    return Some(2);
                }
                CATEGORIES.iter().position(|c| c.id == m)
            })
            .unwrap_or(0);
        Self {
            cat,
            theme_idx,
            wallpaper_mode,
            geometry,
            compositor_idx: 0,
            dossier,
            doctor_checks,
            noctalia,
            inventory,
            inv_idx: 0,
            cached_preview,
            remove_confirm: String::new(),
            removing: false,
            status: "VapourOS Administrator Settings  ·  [1-7/Tab] Category  [j/k] Select  [r/b/e/s/f/g/m] Adjust  [Enter] Apply  [q] Quit".into(),
        }
    }

    fn refresh_preview(&mut self) {
        self.cached_preview = self.inventory.get(self.inv_idx).map(preview_removal);
    }

    fn apply_rice_and_geometry(&mut self, note: &str) {
        let pal = &THEMES[self.theme_idx];
        let dir = user_config_dir();
        self.noctalia.sync_theme(pal);
        self.noctalia.sync_geometry(&self.geometry);
        match apply_theme_full(&dir, pal, self.wallpaper_mode, &self.geometry) {
            Ok(files) => {
                let _ = self.noctalia.save(&dir);
                self.status = format!(
                    "{note}  ·  {} ({}, r={}px, edge={}, font={}) -> {} configs",
                    pal.title,
                    self.wallpaper_mode.as_str(),
                    self.geometry.corner_radius,
                    self.geometry.bar_edge,
                    self.geometry.font_family,
                    files.len()
                );
            }
            Err(e) => self.status = format!("Apply error: {e}"),
        }
    }

    fn handle_key(&mut self, code: KeyCode) -> bool {
        if self.removing && self.cat == 3 {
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
            KeyCode::Tab => self.cat = (self.cat + 1) % CATEGORIES.len(),
            KeyCode::BackTab => self.cat = (self.cat + CATEGORIES.len() - 1) % CATEGORIES.len(),
            KeyCode::Char(c) if ('1'..='7').contains(&c) => {
                self.cat = (c as usize) - ('1' as usize);
            }
            KeyCode::Down | KeyCode::Char('j') => match self.cat {
                1 => self.theme_idx = (self.theme_idx + 1) % THEMES.len(),
                3 if !self.inventory.is_empty() => {
                    self.inv_idx = (self.inv_idx + 1) % self.inventory.len();
                    self.refresh_preview();
                }
                _ => {}
            },
            KeyCode::Up | KeyCode::Char('k') => match self.cat {
                1 => self.theme_idx = (self.theme_idx + THEMES.len() - 1) % THEMES.len(),
                3 if !self.inventory.is_empty() => {
                    self.inv_idx = (self.inv_idx + self.inventory.len() - 1) % self.inventory.len();
                    self.refresh_preview();
                }
                _ => {}
            },
            KeyCode::Enter => match self.cat {
                1 => self.apply_rice_and_geometry("Applied theme & geometry"),
                2 => {
                    self.compositor_idx = (self.compositor_idx + 1) % COMPOSITORS.len();
                    self.status =
                        format!("Compositor selected: {}", COMPOSITORS[self.compositor_idx]);
                }
                _ => {}
            },
            KeyCode::Char('m') if self.cat == 1 => {
                self.wallpaper_mode = self.wallpaper_mode.toggle();
                self.apply_rice_and_geometry("Toggled wallpaper mode");
            }
            KeyCode::Char('r') if self.cat == 1 => {
                self.geometry.cycle_corner_radius();
                self.apply_rice_and_geometry("Updated corner radius");
            }
            KeyCode::Char('b') if self.cat == 1 => {
                self.geometry.cycle_border_width();
                self.apply_rice_and_geometry("Updated border width");
            }
            KeyCode::Char('e') if self.cat == 1 => {
                self.geometry.cycle_bar_edge();
                self.apply_rice_and_geometry("Moved bar edge");
            }
            KeyCode::Char('s') if self.cat == 1 => {
                self.geometry.cycle_bar_style();
                self.apply_rice_and_geometry("Switched bar style");
            }
            KeyCode::Char('f') if self.cat == 1 => {
                self.geometry.cycle_font_family();
                self.apply_rice_and_geometry("Updated Nerd Font");
            }
            KeyCode::Char('g') if self.cat == 1 => {
                (self.geometry.gaps_in, self.geometry.gaps_out) = match self.geometry.gaps_in {
                    0 => (4, 8),
                    4 => (6, 12),
                    6 => (8, 16),
                    _ => (0, 0),
                };
                self.apply_rice_and_geometry("Updated window gaps");
            }
            KeyCode::Char('c') if self.cat == 1 => {
                self.geometry.desktop_right_click = !self.geometry.desktop_right_click;
                self.apply_rice_and_geometry("Toggled desktop right-click menu");
            }
            KeyCode::Char('x') if self.cat == 3 => {
                if let Some(prev) = &self.cached_preview {
                    if prev.blocked {
                        self.status =
                            "Removal blocked by guardrail (dependents or inspection-only).".into();
                    } else {
                        self.removing = true;
                        self.remove_confirm.clear();
                    }
                }
            }
            _ => {}
        }
        false
    }
}

fn run_interactive(app: &mut CcApp) -> io::Result<()> {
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
            println!("VapourOS Doctor ({})", d.hostname);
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
            println!("VapourOS Component Inventory ({} items):", items.len());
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
            let geom = RiceGeometry::load_or_default(&dir);
            match apply_theme_full(&dir, pal, mode, &geom) {
                Ok(files) => {
                    let mut n = NoctaliaConfig::load_or_default(&dir, pal);
                    n.sync_theme(pal);
                    n.sync_geometry(&geom);
                    let _ = n.save(&dir);
                    println!(
                        "Applied VapourOS `{}` ({}, r={}px, edge={}, {} files + Noctalia) in {}",
                        pal.title,
                        mode.as_str(),
                        geom.corner_radius,
                        geom.bar_edge,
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
            let geom = RiceGeometry::load_or_default(&dir);
            let mut n = NoctaliaConfig::load_or_default(&dir, active);
            n.sync_theme(active);
            n.sync_geometry(&geom);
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
            let geom = RiceGeometry::load_or_default(&dir);
            let wp_mode = if mode.eq_ignore_ascii_case("toggle") {
                read_wallpaper_mode(&dir).toggle()
            } else {
                WallpaperMode::from_slug(&mode)
            };
            match apply_theme_full(&dir, active, wp_mode, &geom) {
                Ok(_) => println!(
                    "VapourOS wallpaper set to `{}` for `{}` (preset={}, {} Hz, pause_on_fullscreen=true)",
                    wp_mode.as_str(),
                    active.title,
                    active.live_preset,
                    active.live_hz
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some(Cmd::Geometry {
            radius,
            border,
            gaps_in,
            gaps_out,
            edge,
            bar_style,
            font,
        }) => {
            let dir = user_config_dir();
            let active = read_active_theme(&dir);
            let mode = read_wallpaper_mode(&dir);
            let mut geom = RiceGeometry::load_or_default(&dir);
            if let Some(r) = radius {
                geom.corner_radius = r.min(16);
                geom.bar_radius = geom.corner_radius;
            }
            if let Some(b) = border {
                geom.border_width = b.clamp(1, 4);
            }
            if let Some(gi) = gaps_in {
                geom.gaps_in = gi.min(24);
            }
            if let Some(go) = gaps_out {
                geom.gaps_out = go.min(32);
            }
            if let Some(e) = edge {
                if BAR_EDGES.contains(&e.as_str()) {
                    geom.bar_edge = e;
                }
            }
            if let Some(s) = bar_style {
                if BAR_STYLES.contains(&s.as_str()) {
                    geom.bar_style = s;
                }
            }
            if let Some(f) = font {
                if !f.trim().is_empty() {
                    geom.font_family = NERD_FONTS
                        .iter()
                        .find(|nf| nf.eq_ignore_ascii_case(&f))
                        .map(|s| (*s).to_string())
                        .unwrap_or(f);
                }
            }
            match apply_theme_full(&dir, active, mode, &geom) {
                Ok(_) => {
                    let mut n = NoctaliaConfig::load_or_default(&dir, active);
                    n.sync_theme(active);
                    n.sync_geometry(&geom);
                    let _ = n.save(&dir);
                    println!(
                        "Geometry updated: radius={}px border={}px gaps={}/{} edge={} style={} font=\"{}\"",
                        geom.corner_radius,
                        geom.border_width,
                        geom.gaps_in,
                        geom.gaps_out,
                        geom.bar_edge,
                        geom.bar_style,
                        geom.font_family
                    );
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        None => {
            let mut app = CcApp::new(cli.module.as_deref());
            if let Err(e) = run_interactive(&mut app) {
                eprintln!("vapour-cc error: {e}");
                std::process::exit(1);
            }
        }
    }
}
