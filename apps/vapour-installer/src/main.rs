mod ui;

use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::Terminal;
use std::io::{self, stdout, Write};
use std::process::{Command, Stdio};
use std::time::Duration;
use vapour_core::arch::{list_block_disks, probe_machine, run_doctor, DoctorCheck, MachineDossier};
use vapour_core::install_plan::{BootloaderKind, InstallConfig, InstallMode, InstallProfile};
use vapour_core::noctalia::NoctaliaConfig;
use vapour_core::theme::{apply_theme_to_config_dir, theme_or_default, user_config_dir, THEMES};

#[derive(Parser, Debug)]
#[command(name = "vapour-installer", version, about = "VapourOS Installer")]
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
    /// Auto-detect locale, timezone, and keyboard layout via HTTPS IP geolocation
    #[arg(long)]
    auto_region: bool,
    /// Execute the generated install script (requires root and exact confirmation word)
    #[arg(long)]
    execute: bool,
}

pub const STEPS: &[&str] = &["Start", "Ready", "Apps", "Look", "Account", "Review"];

const COMPOSITORS: &[&str] = &["vapourwc", "hyprland", "niri"];

pub struct InstallerApp {
    pub step: usize,
    pub cfg: InstallConfig,
    pub dossier: MachineDossier,
    pub doctor_checks: Vec<DoctorCheck>,
    pub disks: Vec<String>,
    pub confirm_buf: String,
    pub status_msg: String,
    theme_idx: usize,
    compositor_idx: usize,
    execute: bool,
}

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
        let dossier = probe_machine();
        let doctor_checks = run_doctor(&dossier);
        let disks = list_block_disks();
        let target_disk = disks
            .first()
            .and_then(|d| d.split_whitespace().next())
            .unwrap_or("/dev/nvme0n1")
            .to_string();
        let region = if args.auto_region {
            vapour_core::geo::detect_region_online()
        } else {
            vapour_core::geo::AutoRegion::default()
        };
        let cfg = InstallConfig {
            mode,
            profile: InstallProfile::from_slug(&args.profile),
            theme: THEMES[theme_idx].slug.into(),
            compositor: COMPOSITORS[compositor_idx].into(),
            target_disk,
            locale: region.locale,
            keymap: region.keymap,
            timezone: region.timezone,
            dry_run: args.dry_run,
            ..InstallConfig::default()
        };
        Self {
            step: 0,
            cfg,
            dossier,
            doctor_checks,
            disks,
            confirm_buf: String::new(),
            status_msg: String::new(),
            theme_idx,
            compositor_idx,
            execute: args.execute,
        }
    }

    fn sync_rice_now(&mut self) {
        let cfg_dir = user_config_dir();
        let pal = theme_or_default(&self.cfg.theme);
        match apply_theme_to_config_dir(&cfg_dir, pal) {
            Ok(_) => {
                let _ = NoctaliaConfig::for_theme(pal).save(&cfg_dir);
                self.status_msg = format!("Applied {} theme.", pal.title);
            }
            Err(e) => self.status_msg = format!("Could not apply theme: {e}"),
        }
    }

    fn handle_key(&mut self, code: KeyCode) -> bool {
        if self.step == STEPS.len() - 1 {
            match code {
                KeyCode::Char(c) if c.is_ascii_uppercase() => {
                    self.confirm_buf.push(c);
                    return false;
                }
                KeyCode::Backspace => {
                    self.confirm_buf.pop();
                    return false;
                }
                KeyCode::Enter => {
                    if self.cfg.verify_confirmation(&self.confirm_buf)
                        || (self.cfg.dry_run && self.confirm_buf.is_empty())
                    {
                        if self.cfg.dry_run {
                            self.status_msg = "Preview complete — no changes were made.".into();
                        } else if self.execute {
                            match execute_install_script(&self.cfg, &self.confirm_buf) {
                                Ok(()) => {
                                    self.sync_rice_now();
                                    self.status_msg = "Installation script finished.".into();
                                }
                                Err(e) => {
                                    self.status_msg = format!("Execution refused/failed: {e}");
                                }
                            }
                        } else {
                            self.sync_rice_now();
                        }
                        self.confirm_buf.clear();
                    } else {
                        self.status_msg = format!(
                            "Type {} and press Enter to confirm.",
                            self.cfg.mode.confirmation_word()
                        );
                    }
                    return false;
                }
                _ => {}
            }
        }
        match code {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Tab | KeyCode::Right => self.step = (self.step + 1) % STEPS.len(),
            KeyCode::BackTab | KeyCode::Left => {
                self.step = (self.step + STEPS.len() - 1) % STEPS.len();
            }
            KeyCode::Up | KeyCode::Char('k') if self.step == 0 => {
                self.cfg.mode = match self.cfg.mode {
                    InstallMode::ArchOverlay => InstallMode::AlongsideDualBoot,
                    InstallMode::FreshDiskPacstrap => InstallMode::ArchOverlay,
                    InstallMode::AlongsideDualBoot => InstallMode::FreshDiskPacstrap,
                };
            }
            KeyCode::Down | KeyCode::Char('j') if self.step == 0 => {
                self.cfg.mode = match self.cfg.mode {
                    InstallMode::ArchOverlay => InstallMode::FreshDiskPacstrap,
                    InstallMode::FreshDiskPacstrap => InstallMode::AlongsideDualBoot,
                    InstallMode::AlongsideDualBoot => InstallMode::ArchOverlay,
                };
            }
            KeyCode::Up | KeyCode::Char('k') if self.step == 2 => {
                self.cfg.profile = match self.cfg.profile {
                    InstallProfile::Minimal => InstallProfile::Gaming,
                    InstallProfile::Full => InstallProfile::Minimal,
                    InstallProfile::Gaming => InstallProfile::Full,
                };
            }
            KeyCode::Down | KeyCode::Char('j') if self.step == 2 => {
                self.cfg.profile = match self.cfg.profile {
                    InstallProfile::Minimal => InstallProfile::Full,
                    InstallProfile::Full => InstallProfile::Gaming,
                    InstallProfile::Gaming => InstallProfile::Minimal,
                };
            }
            KeyCode::Char('p') => {
                self.cfg.profile = match self.cfg.profile {
                    InstallProfile::Minimal => InstallProfile::Full,
                    InstallProfile::Full => InstallProfile::Gaming,
                    InstallProfile::Gaming => InstallProfile::Minimal,
                };
            }
            KeyCode::Char('t') => {
                self.theme_idx = (self.theme_idx + 1) % THEMES.len();
                self.cfg.theme = THEMES[self.theme_idx].slug.into();
            }
            KeyCode::Char('c') => {
                self.compositor_idx = (self.compositor_idx + 1) % COMPOSITORS.len();
                self.cfg.compositor = COMPOSITORS[self.compositor_idx].into();
            }
            KeyCode::Char('n') => self.cfg.include_noctalia = !self.cfg.include_noctalia,
            KeyCode::Char('e') => self.cfg.luks_encrypt = !self.cfg.luks_encrypt,
            KeyCode::Char('b') => {
                self.cfg.bootloader = match self.cfg.bootloader {
                    BootloaderKind::SystemdBoot => BootloaderKind::VprBoot,
                    BootloaderKind::VprBoot => BootloaderKind::SystemdBoot,
                };
            }
            KeyCode::Char('d') => self.cfg.dry_run = !self.cfg.dry_run,
            KeyCode::Char('r') => self.sync_rice_now(),
            _ => {}
        }
        false
    }
}

fn run_tui(app: &mut InstallerApp) -> io::Result<()> {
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

fn is_root() -> bool {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return false;
    };
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            // Format: Uid:\treal\teffective\tsaved\tfs
            return rest.split_whitespace().nth(1) == Some("0");
        }
    }
    false
}

fn execute_install_script(cfg: &InstallConfig, confirm: &str) -> Result<(), String> {
    if cfg.dry_run {
        return Err("refusing to execute while --dry-run is active".into());
    }
    if !cfg.verify_confirmation(confirm) {
        return Err(format!(
            "exact confirmation word `{}` is required",
            cfg.mode.confirmation_word()
        ));
    }
    if !is_root() {
        return Err("root privileges (euid 0) are required to execute install script".into());
    }

    let script = cfg.render_install_script();
    let mut child = Command::new("bash")
        .args(["-euo", "pipefail"])
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn bash: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(script.as_bytes())
            .map_err(|e| format!("failed to pipe install script to bash: {e}"))?;
    }

    let status = child
        .wait()
        .map_err(|e| format!("failed to wait on bash: {e}"))?;
    if !status.success() {
        return Err(format!("install script exited with status {status}"));
    }
    Ok(())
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
                println!(
                    "VapourOS rice `{}` applied ({} files + Noctalia) in {}",
                    pal.title,
                    files.len(),
                    dir.display()
                );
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
        println!(
            "  Profile:    {} ({} Arch building-block packages)",
            app.cfg.profile.slug(),
            app.cfg.selected_packages().len()
        );
        println!("  Rice Theme: {}", app.cfg.theme);
        println!(
            "  Compositor: {} (Noctalia Shell: {})",
            app.cfg.compositor, app.cfg.include_noctalia
        );
        println!(
            "  Bootloader: {} (LUKS2: {})",
            app.cfg.bootloader.name(),
            app.cfg.luks_encrypt
        );
        println!("Steps:");
        for (i, step) in app.cfg.build_steps().iter().enumerate() {
            println!("  {}. {step}", i + 1);
        }
        return;
    }

    if args.execute {
        if app.cfg.dry_run {
            eprintln!("error: --execute cannot be combined with --dry-run");
            std::process::exit(1);
        }
        if !is_root() {
            eprintln!("error: --execute requires root privileges (euid 0)");
            std::process::exit(1);
        }
        let word = app.cfg.mode.confirmation_word();
        println!(
            "About to execute VapourOS {} install targeting `{}`.",
            app.cfg.mode.title(),
            app.cfg.target_disk
        );
        print!("Type `{word}` to confirm: ");
        let _ = io::stdout().flush();
        let mut line = String::new();
        if let Err(e) = io::stdin().read_line(&mut line) {
            eprintln!("error reading confirmation: {e}");
            std::process::exit(1);
        }
        if let Err(e) = execute_install_script(&app.cfg, &line) {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
        println!("VapourOS installation completed successfully.");
        return;
    }

    if let Err(e) = run_tui(&mut app) {
        eprintln!("vapour-installer error: {e}");
        std::process::exit(1);
    }
}
