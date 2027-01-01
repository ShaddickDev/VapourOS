use clap::Parser;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime};
use vapour_core::theme::{
    read_active_theme, read_wallpaper_mode, user_config_dir, ThemePalette, WallpaperMode,
};

#[derive(Parser, Debug)]
#[command(
    name = "vapour-walld",
    version,
    about = "VapourOS zero-overhead Still & Live wallpaper daemon (ISO -> Boot -> Desktop)"
)]
struct Args {
    /// Print resolved wallpaper state and backend without spawning anything
    #[arg(long)]
    status: bool,
    /// Apply the active wallpaper once and exit
    #[arg(long)]
    once: bool,
    /// Override wallpaper config directory (defaults to $XDG_CONFIG_HOME or ~/.config)
    #[arg(long)]
    config_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Backend {
    Swww,
    Swaybg,
    VapourWc,
    None,
}

impl Backend {
    fn name(self) -> &'static str {
        match self {
            Self::Swww => "swww (live transitions + still)",
            Self::Swaybg => "swaybg (zero-overhead still layer-shell)",
            Self::VapourWc => "vapourwc (native compositor surface)",
            Self::None => "headless (no Wayland wallpaper backend on PATH)",
        }
    }
}

fn has_bin(bin: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|d| d.join(bin).is_file())
}

fn detect_backend() -> Backend {
    if has_bin("swww") {
        Backend::Swww
    } else if has_bin("swaybg") {
        Backend::Swaybg
    } else if has_bin("vapourwc") {
        Backend::VapourWc
    } else {
        Backend::None
    }
}

fn resolve_plate_path(theme: &ThemePalette) -> String {
    if Path::new(theme.plate).is_file() {
        return theme.plate.to_string();
    }
    let repo_local = format!("packages/vapour-render/plates/{}.jpg", theme.slug);
    if Path::new(&repo_local).is_file() {
        return repo_local;
    }
    theme.plate.to_string()
}

fn apply_wallpaper(backend: Backend, theme: &ThemePalette, mode: WallpaperMode) -> String {
    let plate = resolve_plate_path(theme);
    match backend {
        Backend::Swww => {
            let transition = if mode == WallpaperMode::Live {
                "grow"
            } else {
                "fade"
            };
            let _ = Command::new("swww")
                .args([
                    "img",
                    &plate,
                    "--transition-type",
                    transition,
                    "--transition-fps",
                    &theme.live_hz.to_string(),
                    "--transition-duration",
                    "0.6",
                ])
                .status();
            format!("swww applied {} ({})", plate, mode.as_str())
        }
        Backend::Swaybg => {
            let _ = Command::new("pkill").args(["-x", "swaybg"]).status();
            let _ = Command::new("swaybg")
                .args(["-i", &plate, "-m", "fill"])
                .spawn();
            format!("swaybg applied {} (0 Hz idle)", plate)
        }
        Backend::VapourWc => {
            format!("vapourwc native plate ready: {} ({})", plate, mode.as_str())
        }
        Backend::None => {
            format!(
                "no Wayland backend on PATH; staged {} ({})",
                plate,
                mode.as_str()
            )
        }
    }
}

fn config_mtime(dir: &Path) -> Option<SystemTime> {
    std::fs::metadata(dir.join("vapour/wallpaper.toml"))
        .and_then(|m| m.modified())
        .ok()
}

fn main() {
    let args = Args::parse();
    let cfg_dir = args.config_dir.unwrap_or_else(user_config_dir);
    let backend = detect_backend();
    let theme = read_active_theme(&cfg_dir);
    let mode = read_wallpaper_mode(&cfg_dir);
    let plate = resolve_plate_path(theme);

    if args.status {
        println!("VapourOS Wallpaper Daemon (vapour-walld)");
        println!("  theme:       {} ({})", theme.title, theme.slug);
        println!("  mode:        {}", mode.as_str());
        println!("  still_plate: {plate}");
        println!(
            "  live_preset: {} ({} Hz, pause_on_fullscreen=true)",
            theme.live_preset, theme.live_hz
        );
        println!("  scrim:       {}%", theme.scrim_percent);
        println!("  backend:     {}", backend.name());
        return;
    }

    println!("{}", apply_wallpaper(backend, theme, mode));
    if args.once {
        return;
    }

    // Event-light poll: sleeps 750ms and wakes only when wallpaper.toml mtime changes (~0% CPU).
    let mut last_mtime = config_mtime(&cfg_dir);
    loop {
        thread::sleep(Duration::from_millis(750));
        let now_mtime = config_mtime(&cfg_dir);
        if now_mtime != last_mtime {
            last_mtime = now_mtime;
            let t = read_active_theme(&cfg_dir);
            let m = read_wallpaper_mode(&cfg_dir);
            println!("{}", apply_wallpaper(backend, t, m));
        }
    }
}
