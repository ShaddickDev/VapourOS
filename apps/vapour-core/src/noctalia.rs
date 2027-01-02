use crate::theme::ThemePalette;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Noctalia Shell live configuration (`~/.config/noctalia/settings.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaConfig {
    pub general: NoctaliaGeneral,
    pub colors: NoctaliaColors,
    pub bar: NoctaliaBar,
    pub dock: NoctaliaDock,
    pub control_center: NoctaliaControlCenter,
    pub notifications: NoctaliaNotifications,
    pub osd: NoctaliaOsd,
    pub lock_screen: NoctaliaLockScreen,
    pub clipboard: NoctaliaClipboard,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaGeneral {
    pub profile: String,
    pub theme: String,
    pub font_family: String,
    pub font_size: u16,
    pub animations: bool,
    pub animation_ms: u16,
    pub wallpaper_color_sync: bool,
    pub wallpaper_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaColors {
    pub background: String,
    pub surface: String,
    pub foreground: String,
    pub accent: String,
    pub accent_foreground: String,
    pub border: String,
    pub urgent: String,
}

fn default_bar_style() -> String {
    "docked".into()
}

fn default_border_width() -> u16 {
    1
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaBar {
    pub enabled: bool,
    pub position: String,
    #[serde(default = "default_bar_style")]
    pub style: String,
    pub height: u16,
    pub floating: bool,
    pub radius: u16,
    #[serde(default = "default_border_width")]
    pub border_width: u16,
    pub opacity: f32,
    #[serde(default = "default_true")]
    pub desktop_context_menu: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaDock {
    pub enabled: bool,
    pub position: String,
    pub auto_hide: bool,
    pub icon_size: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaControlCenter {
    pub enabled: bool,
    pub shortcut: String,
    pub show_media: bool,
    pub show_brightness: bool,
    pub show_volume: bool,
    pub show_snapshots: bool,
    pub show_reboot_uefi: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaNotifications {
    pub enabled: bool,
    pub position: String,
    pub timeout_ms: u32,
    pub max_visible: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaOsd {
    pub enabled: bool,
    pub volume: bool,
    pub brightness: bool,
    pub caps_lock: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaLockScreen {
    pub enabled: bool,
    pub blur: bool,
    pub show_clock: bool,
    pub shortcut: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoctaliaClipboard {
    pub enabled: bool,
    pub history_limit: u16,
    pub backend: String,
}

impl NoctaliaConfig {
    pub fn for_theme(theme: &ThemePalette) -> Self {
        Self {
            general: NoctaliaGeneral {
                profile: "vapouros".into(),
                theme: theme.slug.into(),
                font_family: "JetBrainsMono Nerd Font".into(),
                font_size: 11,
                animations: true,
                animation_ms: 160,
                wallpaper_color_sync: true,
                wallpaper_path: theme.plate.into(),
            },
            colors: NoctaliaColors {
                background: theme.bg.into(),
                surface: theme.surface.into(),
                foreground: theme.fg.into(),
                accent: theme.accent.into(),
                accent_foreground: theme.accent_fg.into(),
                border: theme.border_unfocused.into(),
                urgent: theme.urgent.into(),
            },
            bar: NoctaliaBar {
                enabled: true,
                position: "top".into(),
                style: "docked".into(),
                height: 30,
                floating: false,
                radius: 4,
                border_width: 1,
                opacity: 0.92,
                desktop_context_menu: true,
            },
            dock: NoctaliaDock {
                enabled: false,
                position: "bottom".into(),
                auto_hide: true,
                icon_size: 36,
            },
            control_center: NoctaliaControlCenter {
                enabled: true,
                shortcut: "Ctrl+Space".into(),
                show_media: true,
                show_brightness: true,
                show_volume: true,
                show_snapshots: true,
                show_reboot_uefi: true,
            },
            notifications: NoctaliaNotifications {
                enabled: true,
                position: "top-right".into(),
                timeout_ms: 4500,
                max_visible: 5,
            },
            osd: NoctaliaOsd {
                enabled: true,
                volume: true,
                brightness: true,
                caps_lock: true,
            },
            lock_screen: NoctaliaLockScreen {
                enabled: true,
                blur: true,
                show_clock: true,
                shortcut: "Super+L".into(),
            },
            clipboard: NoctaliaClipboard {
                enabled: true,
                history_limit: 100,
                backend: "cliphist".into(),
            },
        }
    }

    pub fn sync_theme(&mut self, theme: &ThemePalette) {
        self.general.theme = theme.slug.into();
        self.general.wallpaper_path = theme.plate.into();
        self.colors.background = theme.bg.into();
        self.colors.surface = theme.surface.into();
        self.colors.foreground = theme.fg.into();
        self.colors.accent = theme.accent.into();
        self.colors.accent_foreground = theme.accent_fg.into();
        self.colors.border = theme.border_unfocused.into();
        self.colors.urgent = theme.urgent.into();
    }

    pub fn sync_geometry(&mut self, geom: &crate::theme::RiceGeometry) {
        self.general.font_family = geom.font_family.clone();
        self.general.font_size = geom.font_size;
        self.bar.position = geom.bar_edge.clone();
        self.bar.style = geom.bar_style.clone();
        self.bar.floating = geom.bar_style == "segmented";
        self.bar.radius = if geom.bar_style == "flush" {
            0
        } else {
            geom.bar_radius
        };
        self.bar.border_width = geom.border_width;
        self.bar.desktop_context_menu = geom.desktop_right_click;
    }

    pub fn load_or_default(config_dir: &Path, theme: &ThemePalette) -> Self {
        let path = config_dir.join("noctalia/settings.toml");
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cfg) = toml::from_str::<Self>(&raw) {
                return cfg;
            }
        }
        Self::for_theme(theme)
    }

    pub fn save(&self, config_dir: &Path) -> Result<PathBuf, String> {
        let path = config_dir.join("noctalia/settings.toml");
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        let body = toml::to_string_pretty(self).map_err(|e| format!("toml encode failed: {e}"))?;
        fs::write(&path, format!("# VapourOS Noctalia Shell Config\n{body}"))
            .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::theme_or_default;

    #[test]
    fn noctalia_roundtrip_and_sync() {
        let dir = std::env::temp_dir().join(format!("vapour-noctalia-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut cfg = NoctaliaConfig::for_theme(theme_or_default("stardust"));
        cfg.dock.enabled = true;
        cfg.sync_theme(theme_or_default("lily"));
        cfg.save(&dir).unwrap();
        let loaded = NoctaliaConfig::load_or_default(&dir, theme_or_default("stardust"));
        assert!(loaded.dock.enabled);
        assert_eq!(loaded.general.theme, "lily");
        assert_eq!(loaded.colors.accent, "#2d7360");
        let _ = fs::remove_dir_all(&dir);
    }
}
