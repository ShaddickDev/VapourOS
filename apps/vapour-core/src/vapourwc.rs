use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const WC_LAYOUTS: &[&str] = &["dwindle", "master", "scrolling"];
pub const ANIM_PRESETS: &[&str] = &["smooth", "fast", "off"];
pub const VRR_MODES: &[&str] = &["auto", "on", "off"];
pub const NIGHT_LIGHT_MODES: &[u16] = &[0, 4500, 3800, 3200];

/// Noctalia-level `vapourwc` compositor, shell, effect & input integration (`~/.config/vapour/vapourwc.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VapourWcConfig {
    // Window management
    pub layout: String,
    pub xwayland_on_demand: bool,
    pub focus_follows_mouse: bool,
    pub allow_tearing: bool,
    pub vrr: String,

    // Visual effects
    pub blur: bool,
    pub blur_strength: u8,
    pub shadows: bool,
    pub dim_inactive: bool,
    pub animations: String,

    // Shell / Noctalia integration
    pub bar_auto_hide: bool,
    pub dock_enabled: bool,
    pub clock_24h: bool,
    pub night_light_k: u16,
    pub dnd_enabled: bool,
    pub osd_enabled: bool,
    pub lock_blur: bool,
    pub clipboard_history: u16,

    // Input
    pub mouse_accel: String,
    pub natural_scroll: bool,
    pub tap_to_click: bool,
    pub repeat_rate: u16,
    pub display_rollback_secs: u16,
}

impl Default for VapourWcConfig {
    fn default() -> Self {
        Self {
            layout: "dwindle".into(),
            xwayland_on_demand: true,
            focus_follows_mouse: true,
            allow_tearing: false,
            vrr: "auto".into(),

            blur: true,
            blur_strength: 6,
            shadows: true,
            dim_inactive: false,
            animations: "smooth".into(),

            bar_auto_hide: false,
            dock_enabled: false,
            clock_24h: true,
            night_light_k: 0,
            dnd_enabled: false,
            osd_enabled: true,
            lock_blur: true,
            clipboard_history: 100,

            mouse_accel: "flat".into(),
            natural_scroll: false,
            tap_to_click: true,
            repeat_rate: 35,
            display_rollback_secs: 15,
        }
    }
}

impl VapourWcConfig {
    pub fn load_or_default(config_dir: &Path) -> Self {
        let p = config_dir.join("vapour/vapourwc.toml");
        if let Ok(raw) = fs::read_to_string(p) {
            if let Ok(cfg) = toml::from_str::<Self>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self, config_dir: &Path) -> Result<PathBuf, String> {
        let p = config_dir.join("vapour/vapourwc.toml");
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        let body = toml::to_string_pretty(self).map_err(|e| format!("toml encode failed: {e}"))?;
        fs::write(
            &p,
            format!("# VapourOS vapourwc — Noctalia-level Compositor Integration\n{body}"),
        )
        .map_err(|e| format!("failed to write {}: {e}", p.display()))?;
        Ok(p)
    }

    pub fn cycle_layout(&mut self) {
        let pos = WC_LAYOUTS
            .iter()
            .position(|l| *l == self.layout)
            .unwrap_or(0);
        self.layout = WC_LAYOUTS[(pos + 1) % WC_LAYOUTS.len()].into();
    }

    pub fn cycle_animations(&mut self) {
        let pos = ANIM_PRESETS
            .iter()
            .position(|a| *a == self.animations)
            .unwrap_or(0);
        self.animations = ANIM_PRESETS[(pos + 1) % ANIM_PRESETS.len()].into();
    }

    pub fn cycle_vrr(&mut self) {
        let pos = VRR_MODES.iter().position(|v| *v == self.vrr).unwrap_or(0);
        self.vrr = VRR_MODES[(pos + 1) % VRR_MODES.len()].into();
    }

    pub fn cycle_night_light(&mut self) {
        let pos = NIGHT_LIGHT_MODES
            .iter()
            .position(|&k| k == self.night_light_k)
            .unwrap_or(0);
        self.night_light_k = NIGHT_LIGHT_MODES[(pos + 1) % NIGHT_LIGHT_MODES.len()];
    }

    pub fn toggle_mouse_accel(&mut self) {
        self.mouse_accel = if self.mouse_accel == "flat" {
            "adaptive".into()
        } else {
            "flat".into()
        };
    }

    pub fn night_light_label(&self) -> String {
        if self.night_light_k == 0 {
            "Off".into()
        } else {
            format!("{}K", self.night_light_k)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vapourwc_roundtrip_and_cycles() {
        let dir = std::env::temp_dir().join(format!("vapour-wc-cfg-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut cfg = VapourWcConfig::default();
        cfg.cycle_layout();
        cfg.cycle_animations();
        cfg.cycle_night_light();
        cfg.toggle_mouse_accel();
        cfg.save(&dir).unwrap();
        let loaded = VapourWcConfig::load_or_default(&dir);
        assert_eq!(loaded.layout, "master");
        assert_eq!(loaded.animations, "fast");
        assert_eq!(loaded.night_light_k, 4500);
        assert_eq!(loaded.mouse_accel, "adaptive");
        let _ = fs::remove_dir_all(&dir);
    }
}
