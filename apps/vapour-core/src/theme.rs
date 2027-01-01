use std::fs;
use std::path::{Path, PathBuf};

/// Canonical VapourOS rice theme token set, synced with `packages/vapour-render/toolkit_theme.blood`.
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
    pub accent_fg: &'static str,
    pub border_focused: &'static str,
    pub border_unfocused: &'static str,
    pub plate: &'static str,
}

pub const THEMES: &[ThemePalette] = &[
    ThemePalette {
        slug: "stardust",
        title: "Stardust",
        is_dark: true,
        listed: true,
        bg: "#08090c",
        surface: "#101116",
        fg: "#e4e6eb",
        accent: "#c49458",
        accent_fg: "#08090c",
        border_focused: "#c49458",
        border_unfocused: "#252834",
        plate: "/usr/share/vapour/plates/stardust.jpg",
    },
    ThemePalette {
        slug: "mosslight",
        title: "Mosslight",
        is_dark: true,
        listed: true,
        bg: "#08090c",
        surface: "#101116",
        fg: "#e4e6eb",
        accent: "#c49458",
        accent_fg: "#08090c",
        border_focused: "#c49458",
        border_unfocused: "#252834",
        plate: "/usr/share/vapour/plates/mosslight.jpg",
    },
    ThemePalette {
        slug: "lilywater",
        title: "Lily Water",
        is_dark: true,
        listed: true,
        bg: "#08090c",
        surface: "#101116",
        fg: "#e4e6eb",
        accent: "#c49458",
        accent_fg: "#08090c",
        border_focused: "#c49458",
        border_unfocused: "#252834",
        plate: "/usr/share/vapour/plates/lilywater.jpg",
    },
    ThemePalette {
        slug: "moss",
        title: "Moss",
        is_dark: true,
        listed: true,
        bg: "#101712",
        surface: "#18221b",
        fg: "#e6efe8",
        accent: "#7fd49b",
        accent_fg: "#0c140e",
        border_focused: "#7fd49b",
        border_unfocused: "#27382c",
        plate: "/usr/share/vapour/plates/moss.jpg",
    },
    ThemePalette {
        slug: "starlight",
        title: "Starlight",
        is_dark: true,
        listed: true,
        bg: "#161228",
        surface: "#241e3e",
        fg: "#ece8f8",
        accent: "#b092ff",
        accent_fg: "#120e1c",
        border_focused: "#b092ff",
        border_unfocused: "#372e5c",
        plate: "/usr/share/vapour/plates/starlight.jpg",
    },
    ThemePalette {
        slug: "lily",
        title: "Lily",
        is_dark: false,
        listed: true,
        bg: "#f3f6f4",
        surface: "#e6ede9",
        fg: "#1d2a24",
        accent: "#3d7a68",
        accent_fg: "#f7faf8",
        border_focused: "#3d7a68",
        border_unfocused: "#c8d6ce",
        plate: "/usr/share/vapour/plates/lily.jpg",
    },
    ThemePalette {
        slug: "stormglow",
        title: "Stormglow",
        is_dark: true,
        listed: false,
        bg: "#121318",
        surface: "#1b1d25",
        fg: "#eceef4",
        accent: "#e8a849",
        accent_fg: "#14110b",
        border_focused: "#e8a849",
        border_unfocused: "#2d303d",
        plate: "/usr/share/vapour/plates/stormglow.jpg",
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
         alpha=0.92\n\
         background={bg}\n\
         foreground={fg}\n\
         selection-background={accent}\n\
         selection-foreground={accent_fg}\n\
         regular0={surface}\n\
         regular1=e06c75\n\
         regular2=7fd49b\n\
         regular3={accent}\n\
         regular4=7aa2f7\n\
         regular5=b092ff\n\
         regular6=56b6c2\n\
         regular7={fg}\n",
        title = t.title,
        bg = bare(t.bg),
        fg = bare(t.fg),
        accent = bare(t.accent),
        accent_fg = bare(t.accent_fg),
        surface = bare(t.surface),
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
         @define-color accent_fg_color {accent_fg};\n",
        slug = t.slug,
        bg = t.bg,
        fg = t.fg,
        surface = t.surface,
        accent = t.accent,
        accent_fg = t.accent_fg,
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
         default-timeout=4500\n",
        title = t.title,
        surface = t.surface,
        fg = t.fg,
        border = t.border_focused,
    )
}

pub fn render_starship_toml(t: &ThemePalette) -> String {
    format!(
        "# VapourOS Rice — Starship ({title})\n\
         add_newline = false\n\
         format = \"$directory$git_branch$git_status$rust$character\"\n\n\
         [directory]\n\
         style = \"bold {accent}\"\n\
         truncation_length = 3\n\n\
         [character]\n\
         success_symbol = \"[❯](bold {accent})\"\n\
         error_symbol = \"[❯](bold #e06c75)\"\n",
        title = t.title,
        accent = t.accent,
    )
}

/// Writes the active VapourOS rice theme across all desktop targets under `config_dir`.
pub fn apply_theme_to_config_dir(
    config_dir: &Path,
    theme: &ThemePalette,
) -> Result<Vec<PathBuf>, String> {
    let files: Vec<(PathBuf, String)> = vec![
        (config_dir.join("vapour/theme"), format!("{}\n", theme.slug)),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_themes_render_non_empty_configs() {
        for t in THEMES {
            assert!(render_foot_ini(t).contains(bare(t.bg)));
            assert!(render_gtk_css(t).contains(t.accent));
            assert!(render_kdeglobals(t).contains(t.fg));
            assert!(render_fuzzel_ini(t).contains(bare(t.accent)));
            assert!(render_mako_config(t).contains(t.border_focused));
            assert!(render_starship_toml(t).contains(t.accent));
        }
    }

    #[test]
    fn apply_theme_writes_all_files() {
        let dir = std::env::temp_dir().join(format!("vapour-theme-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let written = apply_theme_to_config_dir(&dir, theme_or_default("moss")).unwrap();
        assert_eq!(written.len(), 8);
        assert_eq!(read_active_theme(&dir).slug, "moss");
        let _ = fs::remove_dir_all(&dir);
    }
}
