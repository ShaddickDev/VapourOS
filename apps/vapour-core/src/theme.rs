use std::fs;
use std::path::{Path, PathBuf};

/// Wallpaper presentation mode for every VapourOS theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallpaperMode {
    Still,
    Live,
}

impl WallpaperMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Still => "still",
            Self::Live => "live",
        }
    }

    pub fn from_slug(s: &str) -> Self {
        if s.eq_ignore_ascii_case("live") {
            Self::Live
        } else {
            Self::Still
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Still => Self::Live,
            Self::Live => Self::Still,
        }
    }
}

/// Canonical VapourOS rice theme token set with both STILL plate and LIVE motion profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
    pub slug: &'static str,
    pub title: &'static str,
    pub is_dark: bool,
    pub listed: bool,
    pub bg: &'static str,
    pub surface: &'static str,
    pub fg: &'static str,
    pub accent: &'static str,
    pub accent_alt: &'static str,
    pub accent_fg: &'static str,
    pub border_focused: &'static str,
    pub border_unfocused: &'static str,
    pub urgent: &'static str,
    pub plate: &'static str,
    pub live_preset: &'static str,
    pub live_hz: u16,
    pub scrim_percent: u8,
    /// Regular ANSI colors 1..=6 (red, green, yellow, blue, magenta, cyan).
    pub ansi_reg: [&'static str; 6],
    /// Bright ANSI colors 1..=6.
    pub ansi_bright: [&'static str; 6],
}

pub const THEMES: &[ThemePalette] = &[
    ThemePalette {
        slug: "stardust",
        title: "Stardust",
        is_dark: true,
        listed: true,
        bg: "#0b0d14",
        surface: "#131722",
        fg: "#e9ecf4",
        accent: "#e2b46b",
        accent_alt: "#8aa6f8",
        accent_fg: "#0b0d14",
        border_focused: "#e2b46b",
        border_unfocused: "#262d42",
        urgent: "#e87a82",
        plate: "/usr/share/vapour/plates/stardust.jpg",
        live_preset: "nebula-drift",
        live_hz: 24,
        scrim_percent: 42,
        ansi_reg: ["e87a82", "85d4a0", "e2b46b", "8aa6f8", "c29cf2", "72c8d6"],
        ansi_bright: ["f59aa0", "a2e3b8", "f2cb8a", "a6beff", "d6b8ff", "94dce8"],
    },
    ThemePalette {
        slug: "mosslight",
        title: "Mosslight",
        is_dark: true,
        listed: true,
        bg: "#0c1411",
        surface: "#14201b",
        fg: "#e5efe9",
        accent: "#9ad489",
        accent_alt: "#d6c57a",
        accent_fg: "#0a120e",
        border_focused: "#9ad489",
        border_unfocused: "#24382f",
        urgent: "#e5807c",
        plate: "/usr/share/vapour/plates/mosslight.jpg",
        live_preset: "canopy-sway",
        live_hz: 20,
        scrim_percent: 38,
        ansi_reg: ["e5807c", "9ad489", "d6c57a", "7fb8b0", "b8a8d8", "7ad1c2"],
        ansi_bright: ["f29e9a", "b6e6a8", "e8da98", "9ed1c9", "cfc2ea", "9ae6d9"],
    },
    ThemePalette {
        slug: "lilywater",
        title: "Lily Water",
        is_dark: true,
        listed: true,
        bg: "#0a1418",
        surface: "#122127",
        fg: "#e4f1f3",
        accent: "#69c9c4",
        accent_alt: "#8fb6e8",
        accent_fg: "#081214",
        border_focused: "#69c9c4",
        border_unfocused: "#213a42",
        urgent: "#e8848c",
        plate: "/usr/share/vapour/plates/lilywater.jpg",
        live_preset: "pond-ripple",
        live_hz: 24,
        scrim_percent: 40,
        ansi_reg: ["e8848c", "7fd1a8", "dfcb88", "8fb6e8", "b8a3df", "69c9c4"],
        ansi_bright: ["f5a2aa", "a0e3c2", "efe0a8", "adcbf5", "cfc0f0", "8ce0dc"],
    },
    ThemePalette {
        slug: "moss",
        title: "Moss",
        is_dark: true,
        listed: true,
        bg: "#0d1610",
        surface: "#16241b",
        fg: "#e6f2e8",
        accent: "#6ed894",
        accent_alt: "#b8d87e",
        accent_fg: "#09120c",
        border_focused: "#6ed894",
        border_unfocused: "#253b2d",
        urgent: "#e27d78",
        plate: "/usr/share/vapour/plates/moss.jpg",
        live_preset: "fern-breathe",
        live_hz: 18,
        scrim_percent: 36,
        ansi_reg: ["e27d78", "6ed894", "b8d87e", "74b9a8", "b0a0cf", "6ec9b8"],
        ansi_bright: ["f09b96", "92eaaf", "cfe89e", "96d1c2", "cabbe6", "92e0d1"],
    },
    ThemePalette {
        slug: "starlight",
        title: "Starlight",
        is_dark: true,
        listed: true,
        bg: "#120f20",
        surface: "#1d1833",
        fg: "#eeeafc",
        accent: "#b79aff",
        accent_alt: "#f0a6d4",
        accent_fg: "#100c1b",
        border_focused: "#b79aff",
        border_unfocused: "#342b57",
        urgent: "#f08498",
        plate: "/usr/share/vapour/plates/starlight.jpg",
        live_preset: "star-parallax",
        live_hz: 24,
        scrim_percent: 42,
        ansi_reg: ["f08498", "8ad6b0", "ebd08f", "96a8fa", "b79aff", "f0a6d4"],
        ansi_bright: ["faa2b3", "aae8c9", "f7e2ad", "b5c2ff", "cfbaFF", "f8c2e3"],
    },
    ThemePalette {
        slug: "lily",
        title: "Lily",
        is_dark: false,
        listed: true,
        bg: "#f2f6f4",
        surface: "#e4ece8",
        fg: "#182520",
        accent: "#2d7360",
        accent_alt: "#4a7c9b",
        accent_fg: "#f6faf8",
        border_focused: "#2d7360",
        border_unfocused: "#c4d4cc",
        urgent: "#b8404d",
        plate: "/usr/share/vapour/plates/lily.jpg",
        live_preset: "petal-shimmer",
        live_hz: 15,
        scrim_percent: 35,
        ansi_reg: ["b8404d", "2d7360", "9a7420", "4a7c9b", "76579e", "2c7f88"],
        ansi_bright: ["cf5461", "3d8c77", "b38a2e", "5f94b5", "8c6eb8", "3c98a3"],
    },
    ThemePalette {
        slug: "stormglow",
        title: "Stormglow",
        is_dark: true,
        listed: false,
        bg: "#0f1218",
        surface: "#191e28",
        fg: "#eaeef6",
        accent: "#f0a943",
        accent_alt: "#6ea8e5",
        accent_fg: "#120e08",
        border_focused: "#f0a943",
        border_unfocused: "#2c3445",
        urgent: "#e86f73",
        plate: "/usr/share/vapour/plates/stormglow.jpg",
        live_preset: "storm-squall",
        live_hz: 30,
        scrim_percent: 45,
        ansi_reg: ["e86f73", "7ec896", "f0a943", "6ea8e5", "b494e0", "64bcca"],
        ansi_bright: ["f58e91", "9ee0b3", "ffc26b", "92c2f5", "ccb2f0", "88d5e2"],
    },
];

pub fn find_theme(slug: &str) -> Option<&'static ThemePalette> {
    THEMES.iter().find(|t| t.slug.eq_ignore_ascii_case(slug))
}

pub fn theme_or_default(slug: &str) -> &'static ThemePalette {
    find_theme(slug).unwrap_or(&THEMES[0])
}

pub fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return (16, 17, 22);
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(16);
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(17);
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(22);
    (r, g, b)
}

fn bare(hex: &str) -> &str {
    hex.trim_start_matches('#')
}

pub fn render_foot_ini(t: &ThemePalette) -> String {
    let [r1, r2, r3, r4, r5, r6] = t.ansi_reg;
    let [b1, b2, b3, b4, b5, b6] = t.ansi_bright;
    format!(
        "# VapourOS Rice — foot ({title})\n\
         [main]\n\
         font=JetBrainsMono Nerd Font:size=11,JetBrains Mono:size=11,DejaVu Sans Mono:size=11\n\
         pad=14x12 center\n\
         dpi-aware=yes\n\
         term=xterm-256color\n\n\
         [cursor]\n\
         style=beam\n\
         blink=no\n\n\
         [colors]\n\
         alpha={alpha}\n\
         background={bg}\n\
         foreground={fg}\n\
         selection-background={accent}\n\
         selection-foreground={accent_fg}\n\
         regular0={surface}\n\
         regular1={r1}\n\
         regular2={r2}\n\
         regular3={r3}\n\
         regular4={r4}\n\
         regular5={r5}\n\
         regular6={r6}\n\
         regular7={fg}\n\
         bright0={border}\n\
         bright1={b1}\n\
         bright2={b2}\n\
         bright3={b3}\n\
         bright4={b4}\n\
         bright5={b5}\n\
         bright6={b6}\n\
         bright7={fg}\n",
        title = t.title,
        alpha = if t.is_dark { "0.92" } else { "0.96" },
        bg = bare(t.bg),
        fg = bare(t.fg),
        accent = bare(t.accent),
        accent_fg = bare(t.accent_fg),
        surface = bare(t.surface),
        border = bare(t.border_unfocused),
    )
}

pub fn render_gtk_css(t: &ThemePalette) -> String {
    format!(
        "/* VapourOS GTK theme: {slug} */\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color {fg};\n\
         @define-color view_bg_color {surface};\n\
         @define-color view_fg_color {fg};\n\
         @define-color headerbar_bg_color {surface};\n\
         @define-color headerbar_fg_color {fg};\n\
         @define-color card_bg_color {surface};\n\
         @define-color card_fg_color {fg};\n\
         @define-color accent_bg_color {accent};\n\
         @define-color accent_fg_color {accent_fg};\n\
         @define-color error_color {urgent};\n",
        slug = t.slug,
        bg = t.bg,
        fg = t.fg,
        surface = t.surface,
        accent = t.accent,
        accent_fg = t.accent_fg,
        urgent = t.urgent,
    )
}

pub fn render_kdeglobals(t: &ThemePalette) -> String {
    format!(
        "# VapourOS Qt / KDE palette: {slug}\n\
         [General]\n\
         ColorScheme=VapourOS-{title}\n\
         Name=VapourOS {title}\n\
         [Colors:Window]\n\
         BackgroundNormal={bg}\n\
         ForegroundNormal={fg}\n\
         [Colors:View]\n\
         BackgroundNormal={surface}\n\
         ForegroundNormal={fg}\n\
         [Colors:Button]\n\
         BackgroundNormal={surface}\n\
         ForegroundNormal={fg}\n\
         [Colors:Selection]\n\
         BackgroundNormal={accent}\n\
         ForegroundNormal={accent_fg}\n\
         [Colors:Tooltip]\n\
         BackgroundNormal={surface}\n\
         ForegroundNormal={fg}\n",
        slug = t.slug,
        title = t.title,
        bg = t.bg,
        fg = t.fg,
        surface = t.surface,
        accent = t.accent,
        accent_fg = t.accent_fg,
    )
}

pub fn render_fuzzel_ini(t: &ThemePalette) -> String {
    format!(
        "# VapourOS Rice — fuzzel ({title})\n\
         [main]\n\
         font=JetBrainsMono Nerd Font:size=12\n\
         prompt=\"vapour ❯ \"\n\
         width=44\n\
         lines=10\n\
         terminal=foot\n\n\
         [colors]\n\
         background={surface}ee\n\
         text={fg}ff\n\
         prompt={accent}ff\n\
         input={fg}ff\n\
         match={accent}ff\n\
         selection={accent}ff\n\
         selection-text={accent_fg}ff\n\
         border={border}cc\n\n\
         [border]\n\
         width=2\n\
         radius=12\n",
        title = t.title,
        surface = bare(t.surface),
        fg = bare(t.fg),
        accent = bare(t.accent),
        accent_fg = bare(t.accent_fg),
        border = bare(t.border_focused),
    )
}

pub fn render_mako_config(t: &ThemePalette) -> String {
    format!(
        "# VapourOS Rice — mako ({title})\n\
         font=JetBrainsMono Nerd Font 10\n\
         background-color={surface}e6\n\
         text-color={fg}\n\
         border-color={border}\n\
         border-size=2\n\
         border-radius=12\n\
         padding=14\n\
         margin=12\n\
         default-timeout=4500\n\n\
         [urgency=high]\n\
         border-color={urgent}\n\
         default-timeout=0\n",
        title = t.title,
        surface = t.surface,
        fg = t.fg,
        border = t.border_focused,
        urgent = t.urgent,
    )
}

pub fn render_starship_toml(t: &ThemePalette) -> String {
    format!(
        "# VapourOS Rice — Starship ({title})\n\
         add_newline = false\n\
         format = \"$directory$git_branch$git_status$character\"\n\n\
         [directory]\n\
         style = \"bold {accent}\"\n\
         truncation_length = 3\n\n\
         [git_branch]\n\
         style = \"bold {accent_alt}\"\n\n\
         [character]\n\
         success_symbol = \"[❯](bold {accent})\"\n\
         error_symbol = \"[❯](bold {urgent})\"\n",
        title = t.title,
        accent = t.accent,
        accent_alt = t.accent_alt,
        urgent = t.urgent,
    )
}

pub fn render_hypr_conf(t: &ThemePalette) -> String {
    format!(
        "# VapourOS Rice — Hyprland ({title})\n\
         general {{\n\
             gaps_in = 6\n\
             gaps_out = 12\n\
             border_size = 2\n\
             col.active_border = rgb({focused}) rgb({alt}) 45deg\n\
             col.inactive_border = rgb({unfocused})\n\
             layout = dwindle\n\
         }}\n",
        title = t.title,
        focused = bare(t.border_focused),
        alt = bare(t.accent_alt),
        unfocused = bare(t.border_unfocused),
    )
}

pub fn render_niri_kdl(t: &ThemePalette) -> String {
    format!(
        "// VapourOS Rice — Niri ({title})\n\
         layout {{\n\
             gaps 12\n\
             focus-ring {{\n\
                 width 2\n\
                 active-color \"{focused}\"\n\
                 inactive-color \"{unfocused}\"\n\
             }}\n\
         }}\n",
        title = t.title,
        focused = t.border_focused,
        unfocused = t.border_unfocused,
    )
}

pub fn render_wallpaper_toml(t: &ThemePalette, mode: WallpaperMode) -> String {
    format!(
        "# VapourOS Wallpaper Profile — {title} (Live & Still)\n\
         theme = \"{slug}\"\n\
         mode = \"{mode}\"\n\
         still_plate = \"{plate}\"\n\
         live_preset = \"{preset}\"\n\
         live_hz = {hz}\n\
         scrim_percent = {scrim}\n\
         pause_on_fullscreen = true\n",
        title = t.title,
        slug = t.slug,
        mode = mode.as_str(),
        plate = t.plate,
        preset = t.live_preset,
        hz = t.live_hz,
        scrim = t.scrim_percent,
    )
}

/// Writes the complete VapourOS rice (all 11 targets including live/still wallpaper config).
pub fn apply_theme_to_config_dir(
    config_dir: &Path,
    theme: &ThemePalette,
) -> Result<Vec<PathBuf>, String> {
    let mode = read_wallpaper_mode(config_dir);
    apply_theme_with_mode(config_dir, theme, mode)
}

pub fn apply_theme_with_mode(
    config_dir: &Path,
    theme: &ThemePalette,
    mode: WallpaperMode,
) -> Result<Vec<PathBuf>, String> {
    let files: Vec<(PathBuf, String)> = vec![
        (config_dir.join("vapour/theme"), format!("{}\n", theme.slug)),
        (
            config_dir.join("vapour/wallpaper.toml"),
            render_wallpaper_toml(theme, mode),
        ),
        (config_dir.join("foot/foot.ini"), render_foot_ini(theme)),
        (config_dir.join("gtk-3.0/gtk.css"), render_gtk_css(theme)),
        (config_dir.join("gtk-4.0/gtk.css"), render_gtk_css(theme)),
        (config_dir.join("kdeglobals"), render_kdeglobals(theme)),
        (
            config_dir.join("fuzzel/fuzzel.ini"),
            render_fuzzel_ini(theme),
        ),
        (config_dir.join("mako/config"), render_mako_config(theme)),
        (
            config_dir.join("starship.toml"),
            render_starship_toml(theme),
        ),
        (
            config_dir.join("hypr/vapouros.conf"),
            render_hypr_conf(theme),
        ),
        (config_dir.join("niri/vapouros.kdl"), render_niri_kdl(theme)),
    ];
    let mut written = Vec::with_capacity(files.len());
    for (path, content) in files {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        fs::write(&path, content)
            .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
        written.push(path);
    }
    Ok(written)
}

pub fn user_config_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join(".config")
}

pub fn read_active_theme(config_dir: &Path) -> &'static ThemePalette {
    let p = config_dir.join("vapour/theme");
    if let Ok(raw) = fs::read_to_string(p) {
        if let Some(found) = find_theme(raw.trim()) {
            return found;
        }
    }
    &THEMES[0]
}

pub fn read_wallpaper_mode(config_dir: &Path) -> WallpaperMode {
    let p = config_dir.join("vapour/wallpaper.toml");
    if let Ok(raw) = fs::read_to_string(p) {
        if raw.contains("mode = \"live\"") {
            return WallpaperMode::Live;
        }
    }
    WallpaperMode::Still
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_seven_themes_are_distinct_and_render_complete_rice() {
        let mut bgs = Vec::new();
        for t in THEMES {
            assert!(!bgs.contains(&t.bg), "duplicate bg on {}", t.slug);
            bgs.push(t.bg);
            assert!(render_foot_ini(t).contains(bare(t.bg)));
            assert!(render_foot_ini(t).contains("bright7="));
            assert!(render_gtk_css(t).contains(t.accent));
            assert!(render_kdeglobals(t).contains(t.fg));
            assert!(render_fuzzel_ini(t).contains(bare(t.accent)));
            assert!(render_mako_config(t).contains(t.border_focused));
            assert!(render_starship_toml(t).contains(t.accent_alt));
            assert!(render_hypr_conf(t).contains(bare(t.border_focused)));
            assert!(render_niri_kdl(t).contains(t.border_focused));
            assert!(render_wallpaper_toml(t, WallpaperMode::Live).contains(t.live_preset));
        }
    }

    #[test]
    fn apply_theme_writes_all_eleven_targets_and_preserves_mode() {
        let dir = std::env::temp_dir().join(format!("vapour-theme-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let written =
            apply_theme_with_mode(&dir, theme_or_default("lilywater"), WallpaperMode::Live)
                .unwrap();
        assert_eq!(written.len(), 11);
        assert_eq!(read_active_theme(&dir).slug, "lilywater");
        assert_eq!(read_wallpaper_mode(&dir), WallpaperMode::Live);
        let _ = fs::remove_dir_all(&dir);
    }
}
