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
use vapour_core::ai::{AiConfig, AiMode, LOCAL_RUNTIMES, SUB_PROVIDERS};
use vapour_core::arch::{probe_machine, run_doctor, DoctorCheck, MachineDossier};
use vapour_core::inventory::{
    confirm_exact_name, preview_removal, scan_inventory, ComponentEntry, RemovalPreview,
};
use vapour_core::noctalia::NoctaliaConfig;
use vapour_core::omarchy_theme::{
    apply_imported_theme, install_omarchy_theme, list_installed_omarchy_themes, AgentKind,
};
use vapour_core::theme::{
    apply_theme_full, discover_cursor_themes, find_theme, read_active_theme, read_wallpaper_mode,
    theme_or_default, user_config_dir, visible_themes, CursorConfig, RiceGeometry, WallpaperMode,
    BAR_EDGES, BAR_STYLES, BIBATA_VARIANTS, NERD_FONTS, THEMES,
};
use vapour_core::vapourwc::VapourWcConfig;

#[derive(Parser, Debug)]
#[command(
    name = "vapour-cc",
    version,
    about = "VapourOS Settings — Themes, Bar, vapourwc & AI Auto-Setup"
)]
struct Cli {
    /// Open directly to a section (system, appearance, bar, effects, display, input, apps, safety, gaming, ai)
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
    /// Import any Omarchy theme (local dir, owner/repo, or https://github.com/...) with optional AI agent enrichment
    ImportOmarchy {
        source: String,
        #[arg(long, default_value = "auto")]
        agent: String,
        #[arg(
            long,
            default_value_t = true,
            num_args = 0..=1,
            default_missing_value = "true"
        )]
        apply: bool,
    },
    /// List all built-in VapourOS themes and imported Omarchy themes
    ListThemes,
    /// Sync Noctalia settings.toml with the active VapourOS theme, geometry & vapourwc
    NoctaliaSync,
    /// Sync vapourwc.toml, geometry.toml, and Noctalia settings together
    WcSync,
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
    /// Auto-configure Local (Ollama / llama.cpp / Odysseus + Ajax) and Subscription/API AI providers
    Ai {
        #[arg(long)]
        mode: Option<String>,
        #[arg(long)]
        local_runtime: Option<String>,
        #[arg(long)]
        provider: Option<String>,
        /// Wire the self-hosted Odysseus local AI workspace
        #[arg(long)]
        odysseus: bool,
        /// Pair with the local Ajax 9B agent model
        #[arg(long)]
        ajax: bool,
        /// Code execution mode: confirm, sandbox, or direct
        #[arg(long)]
        exec: Option<String>,
    },
    /// View, list, or change the cursor theme (defaults to Bibata-Modern-Ice)
    Cursor {
        /// Action: list, get, or set
        #[arg(default_value = "get")]
        action: String,
        /// Cursor theme name (required for `set`)
        theme: Option<String>,
        /// Cursor size in pixels (12..=96)
        #[arg(long)]
        size: Option<u16>,
    },
}

pub struct SettingsSection {
    pub id: &'static str,
    pub label: &'static str,
    pub keywords: &'static str,
}

pub const SECTIONS: &[SettingsSection] = &[
    SettingsSection {
        id: "system",
        label: "System",
        keywords: "kernel memory gpu uefi bios distro packages hardware",
    },
    SettingsSection {
        id: "appearance",
        label: "Appearance",
        keywords: "theme wallpaper still live corners font right-click dionysus dark light",
    },
    SettingsSection {
        id: "bar",
        label: "Bar & Dock",
        keywords: "waybar noctalia dock auto-hide clock osd lock blur clipboard position style",
    },
    SettingsSection {
        id: "effects",
        label: "Effects",
        keywords: "vapourwc layout blur shadows dim animations gaps vrr adaptive sync",
    },
    SettingsSection {
        id: "display",
        label: "Display & Sound",
        keywords: "compositor night light gamma pipewire audio wifi bluetooth network",
    },
    SettingsSection {
        id: "input",
        label: "Input",
        keywords: "mouse touchpad keyboard pointer accel natural scroll tap repeat",
    },
    SettingsSection {
        id: "apps",
        label: "Apps",
        keywords: "packages inventory remove uninstall flatpak pacman aur",
    },
    SettingsSection {
        id: "safety",
        label: "Safety & Backups",
        keywords: "snapshots snapper rollback firewall nftables apparmor vprboot installer",
    },
    SettingsSection {
        id: "gaming",
        label: "Gaming",
        keywords: "steam proton ntsync max_map_count graphics vulkan vapourised",
    },
    SettingsSection {
        id: "ai",
        label: "AI Setup",
        keywords: "ollama llama odysseus ajax local cloud api key microphone exec",
    },
];

pub const COMPOSITORS: &[&str] = &["vapourwc (native)", "hyprland", "niri"];

fn compositor_slug(label: &str) -> &'static str {
    let lower = label.to_ascii_lowercase();
    if lower.starts_with("hyprland") {
        "hyprland"
    } else if lower.starts_with("niri") {
        "niri"
    } else {
        "vapourwc"
    }
}

fn read_compositor_idx(cfg_dir: &std::path::Path) -> usize {
    let Ok(raw) = std::fs::read_to_string(cfg_dir.join("vapour/compositor")) else {
        return 0;
    };
    let slug = raw.trim().to_ascii_lowercase();
    COMPOSITORS
        .iter()
        .position(|c| compositor_slug(c) == slug)
        .unwrap_or(0)
}

fn persist_compositor(cfg_dir: &std::path::Path, label: &str) -> io::Result<()> {
    let path = cfg_dir.join("vapour/compositor");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, format!("{}\n", compositor_slug(label)))
}

fn trigger_live_reload() {
    use std::process::{Command, Stdio};

    let cmds: &[(&str, &[&str])] = &[
        ("hyprctl", &["reload"]),
        ("niri", &["msg", "action", "load-config-file"]),
        ("pkill", &["-USR2", "waybar"]),
        ("makoctl", &["reload"]),
    ];

    for (bin, args) in cmds {
        let _ = Command::new(bin)
            .args(*args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

pub struct CcApp {
    pub cat: usize,
    pub theme_idx: usize,
    pub wallpaper_mode: WallpaperMode,
    pub geometry: RiceGeometry,
    pub wc: VapourWcConfig,
    pub ai: AiConfig,
    pub compositor_idx: usize,
    pub dossier: MachineDossier,
    pub doctor_checks: Vec<DoctorCheck>,
    pub noctalia: NoctaliaConfig,
    pub inventory: Vec<ComponentEntry>,
    pub inv_idx: usize,
    pub cached_preview: Option<RemovalPreview>,
    pub remove_confirm: String,
    pub removing: bool,
    pub searching: bool,
    pub search_query: String,
    pub status: String,
}

impl CcApp {
    fn new(initial_module: Option<&str>) -> Self {
        let cfg_dir = user_config_dir();
        let active = read_active_theme(&cfg_dir);
        let wallpaper_mode = read_wallpaper_mode(&cfg_dir);
        let geometry = RiceGeometry::load_or_default(&cfg_dir);
        let wc = VapourWcConfig::load_or_default(&cfg_dir);
        let ai = AiConfig::load_or_default(&cfg_dir);
        let theme_idx = THEMES
            .iter()
            .position(|t| t.slug == active.slug)
            .unwrap_or(0);
        let mut noctalia = NoctaliaConfig::load_or_default(&cfg_dir, active);
        noctalia.sync_geometry(&geometry);
        noctalia.dock.enabled = wc.dock_enabled;
        noctalia.osd.enabled = wc.osd_enabled;
        noctalia.lock_screen.blur = wc.lock_blur;
        noctalia.clipboard.history_limit = wc.clipboard_history;
        let dossier = probe_machine();
        let doctor_checks = run_doctor(&dossier);
        let inventory = scan_inventory();
        let cached_preview = inventory.first().map(preview_removal);
        let cat = initial_module
            .and_then(|m| {
                let m = m.to_ascii_lowercase();
                SECTIONS.iter().position(|c| c.id == m)
            })
            .unwrap_or(1);
        let compositor_idx = read_compositor_idx(&cfg_dir);
        Self {
            cat,
            theme_idx,
            wallpaper_mode,
            geometry,
            wc,
            ai,
            compositor_idx,
            dossier,
            doctor_checks,
            noctalia,
            inventory,
            inv_idx: 0,
            cached_preview,
            remove_confirm: String::new(),
            removing: false,
            searching: false,
            search_query: String::new(),
            status: "↑/↓ Move   ·   Enter Apply   ·   Tab Section   ·   / Search   ·   Esc Close"
                .into(),
        }
    }

    pub fn filtered_sections(&self) -> Vec<usize> {
        let q = self.search_query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return (0..SECTIONS.len()).collect();
        }
        SECTIONS
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                s.label.to_ascii_lowercase().contains(&q)
                    || s.id.contains(&q)
                    || s.keywords.contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn refresh_preview(&mut self) {
        self.cached_preview = self.inventory.get(self.inv_idx).map(preview_removal);
    }

    fn sync_all(&mut self, note: &str) {
        let pal = &THEMES[self.theme_idx];
        let dir = user_config_dir();
        self.noctalia.sync_theme(pal);
        self.noctalia.sync_geometry(&self.geometry);
        self.noctalia.dock.enabled = self.wc.dock_enabled;
        self.noctalia.osd.enabled = self.wc.osd_enabled;
        self.noctalia.lock_screen.blur = self.wc.lock_blur;
        self.noctalia.clipboard.history_limit = self.wc.clipboard_history;
        let _ = self.wc.save(&dir);
        let _ = self.noctalia.save(&dir);
        match apply_theme_full(&dir, pal, self.wallpaper_mode, &self.geometry) {
            Ok(_) => {
                trigger_live_reload();
                self.status = format!("{note} (saved to ~/.config/vapour/)");
            }
            Err(e) => self.status = format!("Save error: {e}"),
        }
    }

    fn save_ai(&mut self, note: &str) {
        let dir = user_config_dir();
        match self.ai.save(&dir) {
            Ok(_) => self.status = format!("{note} (saved to ~/.config/vapour/ai.toml)"),
            Err(e) => self.status = format!("AI save error: {e}"),
        }
    }

    fn handle_key(&mut self, code: KeyCode) -> bool {
        if self.removing && self.cat == 6 {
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

        if self.searching {
            match code {
                KeyCode::Esc => {
                    self.searching = false;
                    self.search_query.clear();
                    self.status = "Search cleared".into();
                }
                KeyCode::Enter => {
                    self.searching = false;
                    let matches = self.filtered_sections();
                    self.status = if matches.is_empty() {
                        "No matching sections — press / to search again".into()
                    } else {
                        format!(
                            "Showing {} matching section(s) — Esc or / to adjust",
                            matches.len()
                        )
                    };
                }
                KeyCode::Backspace => {
                    self.search_query.pop();
                    if let Some(&first) = self.filtered_sections().first() {
                        self.cat = first;
                    }
                }
                KeyCode::Char(c) => {
                    self.search_query.push(c);
                    if let Some(&first) = self.filtered_sections().first() {
                        self.cat = first;
                    }
                }
                _ => {}
            }
            return false;
        }

        match code {
            KeyCode::Char('q') => return true,
            KeyCode::Esc => {
                if !self.search_query.is_empty() {
                    self.search_query.clear();
                    self.status = "Search cleared".into();
                    return false;
                }
                return true;
            }
            KeyCode::Char('/') => {
                self.searching = true;
                self.status = "Type to filter sections · Enter done · Esc clear".into();
                return false;
            }
            KeyCode::Tab => {
                let vis = self.filtered_sections();
                if let Some(pos) = vis.iter().position(|&i| i == self.cat) {
                    self.cat = vis[(pos + 1) % vis.len()];
                } else if let Some(&first) = vis.first() {
                    self.cat = first;
                }
            }
            KeyCode::BackTab => {
                let vis = self.filtered_sections();
                if let Some(pos) = vis.iter().position(|&i| i == self.cat) {
                    self.cat = vis[(pos + vis.len() - 1) % vis.len()];
                } else if let Some(&last) = vis.last() {
                    self.cat = last;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => match self.cat {
                1 => {
                    let count = visible_themes(self.ai.ajax_enabled).len();
                    self.theme_idx = (self.theme_idx + 1) % count;
                }
                6 if !self.inventory.is_empty() => {
                    self.inv_idx = (self.inv_idx + 1) % self.inventory.len();
                    self.refresh_preview();
                }
                9 if code == KeyCode::Char('j') => {
                    self.ai.ajax_enabled = !self.ai.ajax_enabled;
                    let count = visible_themes(self.ai.ajax_enabled).len();
                    if self.theme_idx >= count {
                        self.theme_idx = 0;
                    }
                    self.save_ai(&format!(
                        "Ajax local model {}{}",
                        if self.ai.ajax_enabled {
                            "enabled — Dionysus theme unlocked!"
                        } else {
                            "disabled"
                        },
                        ""
                    ));
                }
                _ => {}
            },
            KeyCode::Up | KeyCode::Char('k') => match self.cat {
                1 => {
                    let count = visible_themes(self.ai.ajax_enabled).len();
                    self.theme_idx = (self.theme_idx + count - 1) % count;
                }
                6 if !self.inventory.is_empty() => {
                    self.inv_idx = (self.inv_idx + self.inventory.len() - 1) % self.inventory.len();
                    self.refresh_preview();
                }
                _ => {}
            },
            KeyCode::Enter => match self.cat {
                1 => self.sync_all(&format!("Applied {}", THEMES[self.theme_idx].title)),
                4 => {
                    self.compositor_idx = (self.compositor_idx + 1) % COMPOSITORS.len();
                    let label = COMPOSITORS[self.compositor_idx];
                    let dir = user_config_dir();
                    match persist_compositor(&dir, label) {
                        Ok(()) => {
                            trigger_live_reload();
                            self.status = format!(
                                "Desktop set to {} (saved to ~/.config/vapour/compositor)",
                                label
                            );
                        }
                        Err(e) => {
                            self.status = format!("Desktop set to {label} (save error: {e})");
                        }
                    }
                }
                9 => {
                    self.ai = AiConfig::auto_setup(&self.dossier, None);
                    self.save_ai(&format!(
                        "AI auto-setup: {} · {}",
                        self.ai.mode.label(),
                        self.ai.local_model
                    ));
                }
                _ => {}
            },
            // Appearance (cat 1)
            KeyCode::Char('m') if self.cat == 1 => {
                self.wallpaper_mode = self.wallpaper_mode.toggle();
                self.sync_all("Switched wallpaper mode");
            }
            KeyCode::Char('r') if self.cat == 1 => {
                self.geometry.cycle_corner_radius();
                self.sync_all("Updated corner style");
            }
            KeyCode::Char('f') if self.cat == 1 => {
                self.geometry.cycle_font_family();
                self.sync_all("Updated font");
            }
            KeyCode::Char('c') if self.cat == 1 => {
                self.geometry.desktop_right_click = !self.geometry.desktop_right_click;
                self.sync_all("Toggled desktop right-click menu");
            }
            // Bar & Dock (cat 2)
            KeyCode::Char('e') if self.cat == 2 => {
                self.geometry.cycle_bar_edge();
                self.sync_all("Moved bar edge");
            }
            KeyCode::Char('s') if self.cat == 2 => {
                self.geometry.cycle_bar_style();
                self.sync_all("Updated bar style");
            }
            KeyCode::Char('h') if self.cat == 2 => {
                self.wc.bar_auto_hide = !self.wc.bar_auto_hide;
                self.sync_all("Toggled bar auto-hide");
            }
            KeyCode::Char('d') if self.cat == 2 => {
                self.wc.dock_enabled = !self.wc.dock_enabled;
                self.sync_all("Toggled bottom dock");
            }
            KeyCode::Char('t') if self.cat == 2 => {
                self.wc.clock_24h = !self.wc.clock_24h;
                self.sync_all("Switched clock format");
            }
            KeyCode::Char('o') if self.cat == 2 => {
                self.wc.osd_enabled = !self.wc.osd_enabled;
                self.sync_all("Toggled pop-up indicators");
            }
            KeyCode::Char('l') if self.cat == 2 => {
                self.wc.lock_blur = !self.wc.lock_blur;
                self.sync_all("Toggled lock screen blur");
            }
            // Effects (cat 3)
            KeyCode::Char('w') if self.cat == 3 => {
                self.wc.cycle_layout();
                self.sync_all("Updated window layout");
            }
            KeyCode::Char('b') if self.cat == 3 => {
                self.wc.blur = !self.wc.blur;
                self.sync_all("Toggled background blur");
            }
            KeyCode::Char('s') if self.cat == 3 => {
                self.wc.shadows = !self.wc.shadows;
                self.sync_all("Toggled window shadows");
            }
            KeyCode::Char('d') if self.cat == 3 => {
                self.wc.dim_inactive = !self.wc.dim_inactive;
                self.sync_all("Toggled inactive window dim");
            }
            KeyCode::Char('a') if self.cat == 3 => {
                self.wc.cycle_animations();
                self.sync_all("Updated animation speed");
            }
            KeyCode::Char('g') if self.cat == 3 => {
                (self.geometry.gaps_in, self.geometry.gaps_out) = match self.geometry.gaps_in {
                    0 => (4, 8),
                    4 => (6, 12),
                    _ => (0, 0),
                };
                self.sync_all("Updated window gaps");
            }
            KeyCode::Char('v') if self.cat == 3 => {
                self.wc.cycle_vrr();
                self.sync_all("Updated adaptive sync (VRR)");
            }
            // Display & Sound (cat 4)
            KeyCode::Char('n') if self.cat == 4 => {
                self.wc.cycle_night_light();
                self.sync_all("Updated Night Light");
            }
            // Input (cat 5)
            KeyCode::Char('a') if self.cat == 5 => {
                self.wc.toggle_mouse_accel();
                self.sync_all("Updated pointer feel");
            }
            KeyCode::Char('n') if self.cat == 5 => {
                self.wc.natural_scroll = !self.wc.natural_scroll;
                self.sync_all("Toggled natural scrolling");
            }
            KeyCode::Char('t') if self.cat == 5 => {
                self.wc.tap_to_click = !self.wc.tap_to_click;
                self.sync_all("Toggled tap to click");
            }
            // Apps safe removal (cat 6)
            KeyCode::Char('x') if self.cat == 6 => {
                if let Some(prev) = &self.cached_preview {
                    if prev.blocked {
                        self.status = "Protected: required by the system.".into();
                    } else {
                        self.removing = true;
                        self.remove_confirm.clear();
                    }
                }
            }
            // AI Setup (cat 9)
            KeyCode::Char('m') if self.cat == 9 => {
                self.ai.mode = self.ai.mode.cycle();
                self.save_ai(&format!("AI mode set to {}", self.ai.mode.label()));
            }
            KeyCode::Char('l') if self.cat == 9 => {
                self.ai.cycle_local_runtime();
                self.save_ai(&format!("Local runtime set to {}", self.ai.local_runtime));
            }
            KeyCode::Char('p') if self.cat == 9 => {
                self.ai.cycle_sub_provider();
                self.save_ai(&format!("Cloud provider set to {}", self.ai.sub_provider));
            }
            KeyCode::Char('a') if self.cat == 9 => {
                self.ai = AiConfig::auto_setup(&self.dossier, None);
                self.save_ai("Auto-configured local & cloud AI");
            }
            KeyCode::Char('o') if self.cat == 9 => {
                self.ai.odysseus_enabled = !self.ai.odysseus_enabled;
                self.save_ai(&format!(
                    "Odysseus workspace {}",
                    if self.ai.odysseus_enabled {
                        "enabled"
                    } else {
                        "disabled"
                    }
                ));
            }
            KeyCode::Char('x') if self.cat == 9 => {
                self.ai.cycle_exec_mode();
                self.save_ai(&format!("Code execution: {}", self.ai.exec_mode_label()));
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
            println!("VapourOS Health Check ({})", d.hostname);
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
            println!("VapourOS Apps Inventory ({} items):", items.len());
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
            let dir = user_config_dir();
            if let Some(pal) = find_theme(&slug) {
                let mode = read_wallpaper_mode(&dir);
                let geom = RiceGeometry::load_or_default(&dir);
                match apply_theme_full(&dir, pal, mode, &geom) {
                    Ok(files) => {
                        let mut n = NoctaliaConfig::load_or_default(&dir, pal);
                        n.sync_theme(pal);
                        n.sync_geometry(&geom);
                        let _ = n.save(&dir);
                        println!(
                            "Applied `{}` ({}, {} files + Noctalia)",
                            pal.title,
                            mode.as_str(),
                            files.len()
                        );
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        std::process::exit(1);
                    }
                }
            } else if let Some(imported) = list_installed_omarchy_themes(&dir)
                .into_iter()
                .find(|t| t.slug.eq_ignore_ascii_case(&slug))
            {
                match apply_imported_theme(&dir, &imported) {
                    Ok(files) => {
                        println!(
                            "Applied Omarchy theme `{}` ({}, {} files + Noctalia)",
                            imported.title,
                            imported.slug,
                            files.len()
                        );
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        std::process::exit(1);
                    }
                }
            } else {
                let pal = theme_or_default(&slug);
                let mode = read_wallpaper_mode(&dir);
                let geom = RiceGeometry::load_or_default(&dir);
                match apply_theme_full(&dir, pal, mode, &geom) {
                    Ok(files) => {
                        let mut n = NoctaliaConfig::load_or_default(&dir, pal);
                        n.sync_theme(pal);
                        n.sync_geometry(&geom);
                        let _ = n.save(&dir);
                        println!(
                            "Applied `{}` ({}, {} files + Noctalia)",
                            pal.title,
                            mode.as_str(),
                            files.len()
                        );
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        std::process::exit(1);
                    }
                }
            }
        }
        Some(Cmd::ImportOmarchy {
            source,
            agent,
            apply,
        }) => {
            let dir = user_config_dir();
            let agent_kind = AgentKind::parse(&agent);
            match install_omarchy_theme(&source, &dir, agent_kind, apply) {
                Ok(theme) => {
                    println!(
                        "Imported Omarchy theme `{}` ({}) via {} agent",
                        theme.title, theme.slug, theme.agent_used
                    );
                    println!(
                        "  Palette:   bg={} surface={} fg={} accent={} alt={} urgent={}",
                        theme.bg,
                        theme.surface,
                        theme.fg,
                        theme.accent,
                        theme.accent_alt,
                        theme.urgent
                    );
                    if let Some(wp) = &theme.wallpaper_path {
                        println!("  Wallpaper: {wp}");
                    }
                    if theme.waybar_css.is_some() {
                        println!("  Waybar:    bundled style.css detected");
                    }
                    println!(
                        "  Status:    {}",
                        if apply {
                            "saved and applied across VapourOS desktop targets"
                        } else {
                            "saved to ~/.config/vapour/themes/"
                        }
                    );
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some(Cmd::ListThemes) => {
            let dir = user_config_dir();
            let active_slug = std::fs::read_to_string(dir.join("vapour/theme"))
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|_| read_active_theme(&dir).slug.to_string());
            println!("Built-in VapourOS Themes:");
            for t in THEMES {
                let marker = if t.slug.eq_ignore_ascii_case(&active_slug) {
                    "*"
                } else {
                    " "
                };
                println!(
                    "  {marker} {:18} {:14} {}  bg={} accent={}",
                    t.slug,
                    t.title,
                    if t.is_dark { "dark " } else { "light" },
                    t.bg,
                    t.accent
                );
            }
            let imported = list_installed_omarchy_themes(&dir);
            println!("\nImported Omarchy Themes ({}):", imported.len());
            if imported.is_empty() {
                println!("  (none — install with `vapour-cc import-omarchy <owner/repo|path>`)");
            } else {
                for t in imported {
                    let marker = if t.slug.eq_ignore_ascii_case(&active_slug) {
                        "*"
                    } else {
                        " "
                    };
                    println!(
                        "  {marker} {:18} {:14} {}  bg={} accent={}  [agent: {}]",
                        t.slug,
                        t.title,
                        if t.is_dark { "dark " } else { "light" },
                        t.bg,
                        t.accent,
                        t.agent_used
                    );
                }
            }
        }
        Some(Cmd::NoctaliaSync) | Some(Cmd::WcSync) => {
            let dir = user_config_dir();
            let active = read_active_theme(&dir);
            let geom = RiceGeometry::load_or_default(&dir);
            let wc = VapourWcConfig::load_or_default(&dir);
            let _ = wc.save(&dir);
            let mut n = NoctaliaConfig::load_or_default(&dir, active);
            n.sync_theme(active);
            n.sync_geometry(&geom);
            n.dock.enabled = wc.dock_enabled;
            n.osd.enabled = wc.osd_enabled;
            n.lock_screen.blur = wc.lock_blur;
            n.clipboard.history_limit = wc.clipboard_history;
            match n.save(&dir) {
                Ok(p) => println!(
                    "Synced vapourwc + geometry + Noctalia ({}) -> {}",
                    active.title,
                    p.display()
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some(Cmd::AutoRegion) => {
            let r = vapour_core::geo::detect_region_online();
            println!(
                "Region ({}): {} · {} · {} · {}",
                r.source, r.country_code, r.locale, r.xkb_layout, r.timezone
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
                    "Wallpaper set to `{}` for `{}`",
                    wp_mode.as_str(),
                    active.title
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some(Cmd::Cursor {
            action,
            theme,
            size,
        }) => {
            let dir = user_config_dir();
            let home = std::env::var_os("HOME")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| dir.parent().unwrap_or(&dir).to_path_buf());
            match action.to_ascii_lowercase().as_str() {
                "get" | "show" => {
                    let cfg = CursorConfig::load_or_default(&dir);
                    println!("{} ({}px)", cfg.theme, cfg.size);
                }
                "list" => {
                    let sys = std::path::Path::new("/usr/share/icons");
                    let local = home.join(".local/share/icons");
                    let dot = home.join(".icons");
                    let installed = discover_cursor_themes(&[sys, &local, &dot]);
                    let active = CursorConfig::load_or_default(&dir);
                    println!("Active: {} ({}px)", active.theme, active.size);
                    println!("\nBibata presets (vpr -S bibata-cursor-theme-bin):");
                    for b in BIBATA_VARIANTS {
                        let mark = if *b == active.theme { "*" } else { " " };
                        println!("  {mark} {b}");
                    }
                    if !installed.is_empty() {
                        println!("\nInstalled cursor themes:");
                        for t in installed {
                            let mark = if t == active.theme { "*" } else { " " };
                            println!("  {mark} {t}");
                        }
                    }
                }
                "set" => {
                    let current = CursorConfig::load_or_default(&dir);
                    let target = match theme {
                        Some(t) => t,
                        None => {
                            eprintln!("error: usage: vapour-cc cursor set <theme> [--size <px>]");
                            std::process::exit(1);
                        }
                    };
                    let px = size.unwrap_or(current.size);
                    match CursorConfig::sanitized(&target, px)
                        .and_then(|c| c.apply_to_dirs(&dir, &home).map(|w| (c, w)))
                    {
                        Ok((cfg, written)) => {
                            cfg.apply_live();
                            println!(
                                "Cursor set to {} ({}px) across {} files",
                                cfg.theme,
                                cfg.size,
                                written.len()
                            );
                        }
                        Err(e) => {
                            eprintln!("error: {e}");
                            std::process::exit(1);
                        }
                    }
                }
                other => {
                    eprintln!("error: unknown cursor action '{other}' (use list, get, or set)");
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
        Some(Cmd::Ai {
            mode,
            local_runtime,
            provider,
            odysseus,
            ajax,
            exec,
        }) => {
            let dir = user_config_dir();
            let d = probe_machine();
            let parsed_mode = mode.as_deref().map(AiMode::from_slug);
            let mut cfg = AiConfig::auto_setup(&d, parsed_mode);
            if let Some(rt) = local_runtime {
                if let Some((name, ep)) = LOCAL_RUNTIMES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(&rt))
                {
                    cfg.local_runtime = (*name).into();
                    cfg.local_endpoint = (*ep).into();
                    if *name == "odysseus" {
                        cfg.odysseus_enabled = true;
                    }
                }
            }
            if odysseus {
                cfg.odysseus_enabled = true;
            }
            if ajax {
                cfg.ajax_enabled = true;
            }
            if let Some(em) = exec {
                if vapour_core::ai::EXEC_MODES.contains(&em.as_str()) {
                    cfg.code_exec_mode = em;
                }
            }
            if let Some(p) = provider {
                if let Some((name, env_key, model)) = SUB_PROVIDERS
                    .iter()
                    .find(|(n, _, _)| n.eq_ignore_ascii_case(&p))
                {
                    cfg.sub_provider = (*name).into();
                    cfg.sub_api_key_env = (*env_key).into();
                    cfg.sub_model = (*model).into();
                }
            }
            match cfg.save(&dir) {
                Ok(path) => {
                    println!("VapourOS AI Auto-Setup saved -> {}", path.display());
                    println!("  Mode:          {}", cfg.mode.label());
                    println!(
                        "  Local model:   {} via {} ({})",
                        cfg.local_model, cfg.local_runtime, cfg.local_endpoint
                    );
                    println!(
                        "  Odysseus:      {} ({})",
                        if cfg.odysseus_enabled { "on" } else { "off" },
                        cfg.odysseus_endpoint
                    );
                    println!(
                        "  Ajax model:    {} ({})",
                        if cfg.ajax_enabled { "on" } else { "off" },
                        cfg.ajax_model
                    );
                    println!("  Run code:      {}", cfg.exec_mode_label());
                    println!(
                        "  Cloud / Sub:   {} ({}, key env: {}, present: {})",
                        cfg.sub_provider,
                        cfg.sub_model,
                        cfg.sub_api_key_env,
                        cfg.sub_key_present()
                    );
                    let cmds = cfg.setup_commands();
                    if !cmds.is_empty() {
                        println!("  Next steps:");
                        for c in cmds {
                            println!("    {c}");
                        }
                    }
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
