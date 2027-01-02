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
    // Native VapourOS theme adapted from pewdiepie-archdaemon/dionysus.
    ThemePalette {
        slug: "dionysus",
        title: "Dionysus",
        is_dark: true,
        listed: true,
        bg: "#282c34",
        surface: "#292d35",
        fg: "#9cdef2",
        accent: "#61afef",
        accent_alt: "#56b6c2",
        accent_fg: "#282c34",
        border_focused: "#61afef",
        border_unfocused: "#3b4252",
        urgent: "#e06c75",
        plate: "/usr/share/vapour/plates/dionysus.jpg",
        live_preset: "nord-pulse",
        live_hz: 24,
        scrim_percent: 38,
        ansi_reg: ["e06c75", "56b6c2", "e5c07b", "61afef", "c678dd", "9cdef2"],
        ansi_bright: ["e88a92", "72cfd9", "f0d396", "7fc0f5", "d496e6", "b5e9f8"],
    },
];

/// Returns all native themes visible in VapourOS Settings.
pub fn visible_themes(_ajax_enabled: bool) -> Vec<&'static ThemePalette> {
    THEMES.iter().filter(|t| t.listed).collect()
}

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

pub const NERD_FONTS: &[&str] = &[
    "JetBrainsMono Nerd Font",
    "FiraCode Nerd Font",
    "CaskaydiaCove Nerd Font",
    "Hack Nerd Font",
    "Iosevka Nerd Font",
    "MesloLGS Nerd Font",
];

pub const BAR_EDGES: &[&str] = &["top", "bottom", "left", "right"];
pub const BAR_STYLES: &[&str] = &["flush", "docked", "segmented"];
pub const CORNER_RADII: &[u16] = &[0, 2, 4, 6, 8, 12];

/// Adjustable desktop geometry & typography synced across Hyprland, Niri, fuzzel, mako, foot, and Noctalia.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RiceGeometry {
    pub corner_radius: u16,
    pub border_width: u16,
    pub gaps_in: u16,
    pub gaps_out: u16,
    pub bar_edge: String,
    pub bar_style: String,
    pub bar_radius: u16,
    pub font_family: String,
    pub font_size: u16,
    pub desktop_right_click: bool,
}

impl Default for RiceGeometry {
    fn default() -> Self {
        Self {
            corner_radius: 4,
            border_width: 1,
            gaps_in: 4,
            gaps_out: 8,
            bar_edge: "top".into(),
            bar_style: "docked".into(),
            bar_radius: 4,
            font_family: NERD_FONTS[0].into(),
            font_size: 11,
            desktop_right_click: true,
        }
    }
}

/// Exact geometry from `pewdiepie-archdaemon/dionysus` (`rounding=1..2`, `border=2`, `gaps=5/20`).
pub fn dionysus_geometry() -> RiceGeometry {
    RiceGeometry {
        corner_radius: 2,
        border_width: 2,
        gaps_in: 5,
        gaps_out: 20,
        bar_edge: "top".into(),
        bar_style: "docked".into(),
        bar_radius: 2,
        font_family: NERD_FONTS[0].into(),
        font_size: 11,
        desktop_right_click: true,
    }
}

pub fn render_dionysus_cava() -> &'static str {
    "# VapourOS Dionysus Cava Config (Nord Cyan gradient)\n\
     [general]\n\
     framerate = 60\n\
     autosens = 1\n\
     bars = 28\n\n\
     [color]\n\
     gradient = 1\n\
     gradient_count = 3\n\
     gradient_color_1 = '#08c0d0'\n\
     gradient_color_2 = '#56b6c2'\n\
     gradient_color_3 = '#61afef'\n"
}

pub fn render_dionysus_native_bar() -> &'static str {
    include_str!("../../../packaging/arch/rice/dionysus/vapour-bar.toml")
}

pub fn render_dionysus_waybar_style() -> &'static str {
    include_str!("../../../packaging/arch/rice/dionysus/waybar-style.css")
}

pub fn render_dionysus_waybar_config() -> &'static str {
    include_str!("../../../packaging/arch/rice/dionysus/waybar-config.jsonc")
}

impl RiceGeometry {
    pub fn load_or_default(config_dir: &Path) -> Self {
        let p = config_dir.join("vapour/geometry.toml");
        if let Ok(raw) = fs::read_to_string(p) {
            if let Ok(g) = toml::from_str::<Self>(&raw) {
                return g;
            }
        }
        Self::default()
    }

    pub fn save(&self, config_dir: &Path) -> Result<PathBuf, String> {
        let p = config_dir.join("vapour/geometry.toml");
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        let body = toml::to_string_pretty(self).map_err(|e| format!("toml encode failed: {e}"))?;
        fs::write(
            &p,
            format!("# VapourOS Adjustable Geometry & Typography\n{body}"),
        )
        .map_err(|e| format!("failed to write {}: {e}", p.display()))?;
        Ok(p)
    }

    pub fn cycle_corner_radius(&mut self) {
        let pos = CORNER_RADII
            .iter()
            .position(|&r| r == self.corner_radius)
            .unwrap_or(0);
        self.corner_radius = CORNER_RADII[(pos + 1) % CORNER_RADII.len()];
        self.bar_radius = self.corner_radius;
    }

    pub fn cycle_border_width(&mut self) {
        self.border_width = match self.border_width {
            1 => 2,
            2 => 3,
            _ => 1,
        };
    }

    pub fn cycle_bar_edge(&mut self) {
        let pos = BAR_EDGES
            .iter()
            .position(|&e| e == self.bar_edge)
            .unwrap_or(0);
        self.bar_edge = BAR_EDGES[(pos + 1) % BAR_EDGES.len()].into();
    }

    pub fn cycle_bar_style(&mut self) {
        let pos = BAR_STYLES
            .iter()
            .position(|&s| s == self.bar_style)
            .unwrap_or(0);
        self.bar_style = BAR_STYLES[(pos + 1) % BAR_STYLES.len()].into();
    }

    pub fn cycle_font_family(&mut self) {
        let pos = NERD_FONTS
            .iter()
            .position(|&f| f == self.font_family)
            .unwrap_or(0);
        self.font_family = NERD_FONTS[(pos + 1) % NERD_FONTS.len()].into();
    }
}

pub fn render_foot_ini(t: &ThemePalette) -> String {
    render_foot_ini_with_geometry(t, &RiceGeometry::default())
}

pub fn render_foot_ini_with_geometry(t: &ThemePalette, g: &RiceGeometry) -> String {
    let [r1, r2, r3, r4, r5, r6] = t.ansi_reg;
    let [b1, b2, b3, b4, b5, b6] = t.ansi_bright;
    format!(
        "# VapourOS Rice — foot ({title})\n\
         [main]\n\
         font={font}:size={size},Symbols Nerd Font Mono:size={size},Noto Color Emoji:size={size},DejaVu Sans Mono:size={size}\n\
         pad=12x10 center\n\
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
        font = g.font_family,
        size = g.font_size,
        alpha = if t.is_dark { "0.94" } else { "0.97" },
        bg = bare(t.bg),
        fg = bare(t.fg),
        accent = bare(t.accent),
        accent_fg = bare(t.accent_fg),
        surface = bare(t.surface),
        border = bare(t.border_unfocused),
    )
}

pub fn render_gtk_css(t: &ThemePalette) -> String {
    render_gtk_css_with_geometry(t, &RiceGeometry::default())
}

pub fn render_gtk_css_with_geometry(t: &ThemePalette, g: &RiceGeometry) -> String {
    format!(
        "/* VapourOS GTK theme: {slug} (radius={r}px, border={b}px) */\n\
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
         @define-color error_color {urgent};\n\
         window, .card, button, entry, popover > contents {{ border-radius: {r}px; }}\n",
        slug = t.slug,
        r = g.corner_radius,
        b = g.border_width,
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
    render_fuzzel_ini_with_geometry(t, &RiceGeometry::default())
}

pub fn render_fuzzel_ini_with_geometry(t: &ThemePalette, g: &RiceGeometry) -> String {
    format!(
        "# VapourOS Rice — fuzzel ({title})\n\
         [main]\n\
         font={font}:size={size}\n\
         prompt=\"vapour ❯ \"\n\
         width=44\n\
         lines=10\n\
         terminal=foot\n\n\
         [colors]\n\
         background={surface}f2\n\
         text={fg}ff\n\
         prompt={accent}ff\n\
         input={fg}ff\n\
         match={accent}ff\n\
         selection={accent}ff\n\
         selection-text={accent_fg}ff\n\
         border={border}dd\n\n\
         [border]\n\
         width={bw}\n\
         radius={r}\n",
        title = t.title,
        font = g.font_family,
        size = g.font_size + 1,
        surface = bare(t.surface),
        fg = bare(t.fg),
        accent = bare(t.accent),
        accent_fg = bare(t.accent_fg),
        border = bare(t.border_focused),
        bw = g.border_width,
        r = g.corner_radius,
    )
}

pub fn render_mako_config(t: &ThemePalette) -> String {
    render_mako_config_with_geometry(t, &RiceGeometry::default())
}

pub fn render_mako_config_with_geometry(t: &ThemePalette, g: &RiceGeometry) -> String {
    format!(
        "# VapourOS Rice — mako ({title})\n\
         font={font} {size}\n\
         background-color={surface}ee\n\
         text-color={fg}\n\
         border-color={border}\n\
         border-size={bw}\n\
         border-radius={r}\n\
         padding=12\n\
         margin={margin}\n\
         default-timeout=4500\n\n\
         [urgency=high]\n\
         border-color={urgent}\n\
         default-timeout=0\n",
        title = t.title,
        font = g.font_family,
        size = g.font_size.saturating_sub(1).max(9),
        surface = t.surface,
        fg = t.fg,
        border = t.border_focused,
        bw = g.border_width,
        r = g.corner_radius,
        margin = g.gaps_out.max(8),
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
    render_hypr_conf_with_geometry(t, &RiceGeometry::default())
}

pub fn render_hypr_conf_with_geometry(t: &ThemePalette, g: &RiceGeometry) -> String {
    format!(
        "# VapourOS Rice — Hyprland ({title})\n\
         general {{\n\
             gaps_in = {gi}\n\
             gaps_out = {go}\n\
             border_size = {bw}\n\
             col.active_border = rgb({focused}) rgb({alt}) 45deg\n\
             col.inactive_border = rgb({unfocused})\n\
             layout = dwindle\n\
         }}\n\
         decoration {{\n\
             rounding = {r}\n\
         }}\n",
        title = t.title,
        gi = g.gaps_in,
        go = g.gaps_out,
        bw = g.border_width,
        r = g.corner_radius,
        focused = bare(t.border_focused),
        alt = bare(t.accent_alt),
        unfocused = bare(t.border_unfocused),
    )
}

pub fn render_niri_kdl(t: &ThemePalette) -> String {
    render_niri_kdl_with_geometry(t, &RiceGeometry::default())
}

pub fn render_niri_kdl_with_geometry(t: &ThemePalette, g: &RiceGeometry) -> String {
    format!(
        "// VapourOS Rice — Niri ({title})\n\
         layout {{\n\
             gaps {go}\n\
             focus-ring {{\n\
                 width {bw}\n\
                 active-color \"{focused}\"\n\
                 inactive-color \"{unfocused}\"\n\
             }}\n\
         }}\n\
         window-rule {{\n\
             geometry-corner-radius {r}\n\
             clip-to-geometry true\n\
         }}\n",
        title = t.title,
        go = g.gaps_out,
        bw = g.border_width,
        r = g.corner_radius,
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
    let geom = RiceGeometry::load_or_default(config_dir);
    apply_theme_full(config_dir, theme, mode, &geom)
}

pub fn apply_theme_with_mode(
    config_dir: &Path,
    theme: &ThemePalette,
    mode: WallpaperMode,
) -> Result<Vec<PathBuf>, String> {
    let geom = RiceGeometry::load_or_default(config_dir);
    apply_theme_full(config_dir, theme, mode, &geom)
}

pub fn apply_theme_full(
    config_dir: &Path,
    theme: &ThemePalette,
    mode: WallpaperMode,
    geom: &RiceGeometry,
) -> Result<Vec<PathBuf>, String> {
    let effective_geom = if theme.slug == "dionysus" {
        dionysus_geometry()
    } else {
        geom.clone()
    };
    effective_geom.save(config_dir)?;
    let geom = &effective_geom;
    let mut files: Vec<(PathBuf, String)> = vec![
        (config_dir.join("vapour/theme"), format!("{}\n", theme.slug)),
        (
            config_dir.join("vapour/wallpaper.toml"),
            render_wallpaper_toml(theme, mode),
        ),
        (
            config_dir.join("foot/foot.ini"),
            render_foot_ini_with_geometry(theme, geom),
        ),
        (
            config_dir.join("gtk-3.0/gtk.css"),
            render_gtk_css_with_geometry(theme, geom),
        ),
        (
            config_dir.join("gtk-4.0/gtk.css"),
            render_gtk_css_with_geometry(theme, geom),
        ),
        (config_dir.join("kdeglobals"), render_kdeglobals(theme)),
        (
            config_dir.join("fuzzel/fuzzel.ini"),
            render_fuzzel_ini_with_geometry(theme, geom),
        ),
        (
            config_dir.join("mako/config"),
            render_mako_config_with_geometry(theme, geom),
        ),
        (
            config_dir.join("starship.toml"),
            render_starship_toml(theme),
        ),
        (
            config_dir.join("hypr/vapouros.conf"),
            render_hypr_conf_with_geometry(theme, geom),
        ),
        (
            config_dir.join("niri/vapouros.kdl"),
            render_niri_kdl_with_geometry(theme, geom),
        ),
    ];
    if theme.slug == "dionysus" {
        files.push((
            config_dir.join("vapour/bar.toml"),
            render_dionysus_native_bar().to_string(),
        ));
        files.push((
            config_dir.join("waybar/config"),
            render_dionysus_waybar_config().to_string(),
        ));
        files.push((
            config_dir.join("waybar/style.css"),
            render_dionysus_waybar_style().to_string(),
        ));
        files.push((
            config_dir.join("cava/config"),
            render_dionysus_cava().to_string(),
        ));
    }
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

/// Default VapourOS cursor theme (provided by AUR package `bibata-cursor-theme-bin`).
pub const DEFAULT_CURSOR_THEME: &str = "Bibata-Modern-Ice";
pub const DEFAULT_CURSOR_SIZE: u16 = 24;
pub const CURSOR_SIZES: &[u16] = &[16, 20, 24, 28, 32, 36, 48];

/// Common Bibata cursor variants available from `bibata-cursor-theme-bin`.
pub const BIBATA_VARIANTS: &[&str] = &[
    "Bibata-Modern-Ice",
    "Bibata-Modern-Classic",
    "Bibata-Modern-Amber",
    "Bibata-Original-Ice",
    "Bibata-Original-Classic",
    "Bibata-Original-Amber",
];

/// Persistent VapourOS cursor configuration synced across XCursor, Hyprcursor, GTK3/4, and `~/.icons/default`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CursorConfig {
    pub theme: String,
    pub size: u16,
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self {
            theme: DEFAULT_CURSOR_THEME.to_string(),
            size: DEFAULT_CURSOR_SIZE,
        }
    }
}

impl CursorConfig {
    pub fn sanitized(theme: &str, size: u16) -> Result<Self, String> {
        let trimmed = theme.trim();
        if trimmed.is_empty() {
            return Err("cursor theme name cannot be empty".into());
        }
        if !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err(format!(
                "invalid cursor theme name '{trimmed}' (use letters, digits, '-', '_', or '.')"
            ));
        }
        let clamped_size = size.clamp(12, 96);
        Ok(Self {
            theme: trimmed.to_string(),
            size: clamped_size,
        })
    }

    pub fn load_or_default(config_dir: &Path) -> Self {
        let p = config_dir.join("vapour/cursor.toml");
        if let Ok(raw) = fs::read_to_string(p) {
            if let Ok(cfg) = toml::from_str::<Self>(&raw) {
                if let Ok(clean) = Self::sanitized(&cfg.theme, cfg.size) {
                    return clean;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self, config_dir: &Path) -> Result<PathBuf, String> {
        let p = config_dir.join("vapour/cursor.toml");
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        let body = toml::to_string_pretty(self).map_err(|e| format!("toml encode failed: {e}"))?;
        fs::write(
            &p,
            format!(
                "# VapourOS Cursor Theme (default: Bibata via `vpr -S bibata-cursor-theme-bin`)\n{body}"
            ),
        )
        .map_err(|e| format!("failed to write {}: {e}", p.display()))?;
        Ok(p)
    }

    /// Writes cursor settings across VapourOS, `~/.icons/default`, GTK3/4, `environment.d`, and Hyprland.
    pub fn apply_to_dirs(&self, config_dir: &Path, home_dir: &Path) -> Result<Vec<PathBuf>, String> {
        let clean = Self::sanitized(&self.theme, self.size)?;
        let mut written = Vec::new();
        written.push(clean.save(config_dir)?);

        let files: Vec<(PathBuf, String)> = vec![
            (
                home_dir.join(".icons/default/index.theme"),
                format!(
                    "[Icon Theme]\nName=Default\nComment=VapourOS Default Cursor\nInherits={}\n",
                    clean.theme
                ),
            ),
            (
                config_dir.join("gtk-3.0/settings.ini"),
                format!(
                    "[Settings]\ngtk-cursor-theme-name={}\ngtk-cursor-theme-size={}\n",
                    clean.theme, clean.size
                ),
            ),
            (
                config_dir.join("gtk-4.0/settings.ini"),
                format!(
                    "[Settings]\ngtk-cursor-theme-name={}\ngtk-cursor-theme-size={}\n",
                    clean.theme, clean.size
                ),
            ),
            (
                config_dir.join("environment.d/vapour-cursor.conf"),
                format!(
                    "XCURSOR_THEME={}\nXCURSOR_SIZE={}\nHYPRCURSOR_THEME={}\nHYPRCURSOR_SIZE={}\n",
                    clean.theme, clean.size, clean.theme, clean.size
                ),
            ),
            (
                config_dir.join("hypr/vapour-cursor.conf"),
                format!(
                    "# VapourOS cursor config (auto-managed by vapour-cc cursor)\n\
                     env = XCURSOR_THEME,{}\n\
                     env = XCURSOR_SIZE,{}\n\
                     env = HYPRCURSOR_THEME,{}\n\
                     env = HYPRCURSOR_SIZE,{}\n",
                    clean.theme, clean.size, clean.theme, clean.size
                ),
            ),
        ];

        for (path, body) in files {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
            }
            fs::write(&path, body)
                .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
            written.push(path);
        }
        Ok(written)
    }

    /// Best-effort live reload on the active Wayland / GTK session.
    pub fn apply_live(&self) {
        let size_s = self.size.to_string();
        let _ = std::process::Command::new("hyprctl")
            .args(["setcursor", &self.theme, &size_s])
            .status();
        let _ = std::process::Command::new("gsettings")
            .args(["set", "org.gnome.desktop.interface", "cursor-theme", &self.theme])
            .status();
        let _ = std::process::Command::new("gsettings")
            .args(["set", "org.gnome.desktop.interface", "cursor-size", &size_s])
            .status();
    }
}

/// Discovers installed cursor themes (directories containing a `cursors/` subdirectory)
/// across `/usr/share/icons`, `~/.local/share/icons`, and `~/.icons`.
pub fn discover_cursor_themes(extra_roots: &[&Path]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for root in extra_roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.join("cursors").is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name != "default" && seen.insert(name.to_string()) {
                        found.push(name.to_string());
                    }
                }
            }
        }
    }
    found.sort();
    found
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
            assert!(render_foot_ini(t).contains("Noto Color Emoji"));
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

    #[test]
    fn adjustable_geometry_and_nerd_font_sync_across_configs() {
        let dir = std::env::temp_dir().join(format!("vapour-geom-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let geom = RiceGeometry {
            corner_radius: 0,
            border_width: 2,
            gaps_in: 2,
            gaps_out: 6,
            bar_edge: "bottom".into(),
            bar_style: "flush".into(),
            bar_radius: 0,
            font_family: "FiraCode Nerd Font".into(),
            font_size: 12,
            desktop_right_click: true,
        };
        apply_theme_full(
            &dir,
            theme_or_default("mosslight"),
            WallpaperMode::Still,
            &geom,
        )
        .unwrap();
        let reloaded = RiceGeometry::load_or_default(&dir);
        assert_eq!(reloaded, geom);
        let hypr = fs::read_to_string(dir.join("hypr/vapouros.conf")).unwrap();
        assert!(hypr.contains("rounding = 0"));
        assert!(hypr.contains("border_size = 2"));
        let foot = fs::read_to_string(dir.join("foot/foot.ini")).unwrap();
        assert!(foot.contains("FiraCode Nerd Font:size=12"));
        assert!(foot.contains("Noto Color Emoji"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn dionysus_is_native_theme_with_bar_modules_and_cava() {
        assert!(visible_themes(false).iter().any(|t| t.slug == "dionysus"));
        assert!(visible_themes(true).iter().any(|t| t.slug == "dionysus"));
        let theme = theme_or_default("dionysus");
        assert!(theme.listed);
        assert!(theme.plate.ends_with("dionysus.jpg"));
        assert_eq!(theme.live_preset, "nord-pulse");
        let dir = std::env::temp_dir().join(format!("vapour-dionysus-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let written = apply_theme_with_mode(&dir, theme, WallpaperMode::Still).unwrap();
        assert_eq!(written.len(), 15);
        let bar = fs::read_to_string(dir.join("vapour/bar.toml")).unwrap();
        assert!(
            bar.contains("vpn")
                && bar.contains("bluetooth")
                && bar.contains("backlight")
                && bar.contains("vpr-lock")
                && bar.contains("vpr menu")
        );
        let wb = fs::read_to_string(dir.join("waybar/config")).unwrap();
        assert!(wb.contains("custom/vpn") && wb.contains("bluetooth") && wb.contains("backlight"));
        let css = fs::read_to_string(dir.join("waybar/style.css")).unwrap();
        assert!(
            css.contains("#21252c")
                && css.contains("#61afef")
                && css.contains("#dce4ee")
                && css.contains("#3b4252")
        );
        assert!(dir.join("cava/config").is_file());
        let g = RiceGeometry::load_or_default(&dir);
        assert_eq!(g.corner_radius, 2);
        assert_eq!(g.border_width, 2);
        assert_eq!(g.gaps_out, 20);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cursor_defaults_to_bibata_and_applies_custom_theme() {
        let def = CursorConfig::default();
        assert_eq!(def.theme, "Bibata-Modern-Ice");
        assert_eq!(def.size, 24);
        assert!(BIBATA_VARIANTS.contains(&def.theme.as_str()));
        assert!(CursorConfig::sanitized("../bad", 24).is_err());

        let base = std::env::temp_dir().join(format!("vapour-cursor-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let cfg_dir = base.join(".config");
        let home_dir = base.clone();

        let custom = CursorConfig::sanitized("Adwaita", 32).unwrap();
        let written = custom.apply_to_dirs(&cfg_dir, &home_dir).unwrap();
        assert_eq!(written.len(), 6);

        let loaded = CursorConfig::load_or_default(&cfg_dir);
        assert_eq!(loaded, custom);
        assert!(fs::read_to_string(home_dir.join(".icons/default/index.theme"))
            .unwrap()
            .contains("Inherits=Adwaita"));
        assert!(fs::read_to_string(cfg_dir.join("gtk-3.0/settings.ini"))
            .unwrap()
            .contains("gtk-cursor-theme-name=Adwaita"));
        assert!(fs::read_to_string(cfg_dir.join("environment.d/vapour-cursor.conf"))
            .unwrap()
            .contains("HYPRCURSOR_SIZE=32"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn discover_cursor_themes_finds_valid_cursor_dirs() {
        let base =
            std::env::temp_dir().join(format!("vapour-cursor-discover-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("Bibata-Modern-Ice/cursors")).unwrap();
        fs::create_dir_all(base.join("Breeze_Snow/cursors")).unwrap();
        fs::create_dir_all(base.join("default/cursors")).unwrap();
        fs::create_dir_all(base.join("Papirus")).unwrap(); // no cursors/ subdir

        let found = discover_cursor_themes(&[base.as_path()]);
        assert_eq!(found, vec!["Bibata-Modern-Ice", "Breeze_Snow"]);

        let _ = fs::remove_dir_all(&base);
    }
}
