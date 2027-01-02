use crate::theme::{hex_to_rgb, ThemePalette};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Maximum number of read-only Btrfs rollback snapshot entries emitted in `vprboot`.
pub const VPRBOOT_MAX_SNAPSHOTS: usize = 5;

/// Seamless handoff specification connecting `vprboot` -> Plymouth -> desktop wallpaper.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CinematicBootSpec {
    pub theme_slug: String,
    pub plate_esp_path: String,
    pub plate_plymouth_path: String,
    pub plate_desktop_path: String,
    /// Keeps the final Plymouth frame on screen for `greetd` / `vapourwc` / `vapour-walld`
    /// via `plymouth quit --retain-splash` with zero black frame.
    pub retain_splash: bool,
    /// Strictly single-pass, continuous, never loops.
    pub loop_animation: bool,
}

/// A single menu entry in a `vprboot` (`limine.conf`-compatible) bootloader configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VprBootEntry {
    pub title: String,
    pub protocol: String,
    pub kernel_path: String,
    pub ucode_path: Option<String>,
    pub initrd_path: Option<String>,
    pub cmdline: Option<String>,
    pub comment: Option<String>,
}

/// VapourOS `vprboot` bootloader configuration & Btrfs snapshot menu engine.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VprBootConfig {
    pub timeout_secs: u32,
    pub default_entry: usize,
    pub wallpaper_path: String,
    pub bg_hex: String,
    pub fg_hex: String,
    /// Limine palette index (0..=7) for `interface_branding_color`.
    pub branding_color_index: u8,
    pub entries: Vec<VprBootEntry>,
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|s| !s.is_empty())
}

impl VprBootConfig {
    /// Generates a VapourOS-themed `vprboot` config (limine.conf compatible) with Btrfs rollback entries.
    pub fn for_vapouros(
        theme: &ThemePalette,
        root_subvol: &str,
        snapshots: &[String],
        dual_boot_efi: Option<&str>,
    ) -> Self {
        Self::for_vapouros_luks(theme, root_subvol, None, None, snapshots, dual_boot_efi)
    }

    /// Generates a VapourOS-themed `vprboot` config with optional LUKS2 root unlock and CPU microcode.
    pub fn for_vapouros_luks(
        theme: &ThemePalette,
        root_subvol: &str,
        luks_uuid: Option<&str>,
        ucode_path: Option<&str>,
        snapshots: &[String],
        dual_boot_efi: Option<&str>,
    ) -> Self {
        let sec_flags = "quiet splash loglevel=3 rd.udev.log_level=3 vt.global_cursor_default=0 lockdown=integrity lsm=landlock,lockdown,yama,integrity,bpf,apparmor";
        let crypt_part = non_empty(luks_uuid)
            .map(|u| format!("rd.luks.name={u}=cryptroot "))
            .unwrap_or_default();
        let ucode = non_empty(ucode_path).map(str::to_string);

        let mut entries = vec![VprBootEntry {
            title: "VapourOS (Linux)".into(),
            protocol: "linux".into(),
            kernel_path: "boot():/vmlinuz-linux".into(),
            ucode_path: ucode.clone(),
            initrd_path: Some("boot():/initramfs-linux.img".into()),
            cmdline: Some(format!(
                "{crypt_part}rootflags=subvol={root_subvol} rw {sec_flags}"
            )),
            comment: Some("Default VapourOS boot entry (vprboot)".into()),
        }];

        for snap in snapshots
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .take(VPRBOOT_MAX_SNAPSHOTS)
        {
            entries.push(VprBootEntry {
                title: format!("VapourOS Snapshot · {snap}"),
                protocol: "linux".into(),
                kernel_path: "boot():/vmlinuz-linux".into(),
                ucode_path: ucode.clone(),
                initrd_path: Some("boot():/initramfs-linux.img".into()),
                cmdline: Some(format!(
                    "{crypt_part}rootflags=subvol=@snapshots/{snap}/snapshot ro {sec_flags}"
                )),
                comment: Some("Read-only Btrfs rollback snapshot".into()),
            });
        }

        if let Some(efi) = non_empty(dual_boot_efi) {
            entries.push(VprBootEntry {
                title: "Other OS (EFI Chainload)".into(),
                protocol: "efi_chainload".into(),
                kernel_path: efi.into(),
                ucode_path: None,
                initrd_path: None,
                cmdline: None,
                comment: Some("Dual-boot entry".into()),
            });
        }

        Self {
            timeout_secs: 3,
            default_entry: 1,
            // ESP-relative path (copied to /boot/vapour/plates/<slug>.jpg by installer)
            wallpaper_path: format!("boot():/vapour/plates/{}.jpg", theme.slug),
            bg_hex: theme.bg.trim_start_matches('#').into(),
            fg_hex: theme.fg.trim_start_matches('#').into(),
            branding_color_index: if theme.is_dark { 2 } else { 6 },
            entries,
        }
    }

    /// Describes the continuous, non-looping cinematic boot handoff for `theme`.
    pub fn cinematic_spec(&self, theme: &ThemePalette) -> CinematicBootSpec {
        CinematicBootSpec {
            theme_slug: theme.slug.to_string(),
            plate_esp_path: format!("boot():/vapour/plates/{}.jpg", theme.slug),
            plate_plymouth_path: "/usr/share/plymouth/themes/vapour-cinematic/wallpaper.jpg"
                .to_string(),
            plate_desktop_path: format!("/usr/share/vapouros/plates/{}.jpg", theme.slug),
            retain_splash: true,
            loop_animation: false,
        }
    }

    /// Renders the `vapour-cinematic.plymouth` theme descriptor.
    pub fn render_plymouth_theme_conf() -> String {
        "[Plymouth Theme]\n\
         Name=VapourOS Cinematic\n\
         Description=Continuous, non-looping Vapour-Boot to desktop wallpaper handoff\n\
         ModuleName=script\n\n\
         [script]\n\
         ImageDir=/usr/share/plymouth/themes/vapour-cinematic\n\
         ScriptFile=/usr/share/plymouth/themes/vapour-cinematic/vapour-cinematic.script\n"
            .to_string()
    }

    /// Renders the continuous, strictly non-looping Plymouth script synced to `theme`.
    pub fn render_plymouth_script(theme: &ThemePalette) -> String {
        let (r, g, b) = hex_to_rgb(theme.bg);
        let rf = f64::from(r) / 255.0;
        let gf = f64::from(g) / 255.0;
        let bf = f64::from(b) / 255.0;
        format!(
            "// VapourOS Cinematic Plymouth Theme ({title} / {slug})\n\
             // Continuous, single-pass, non-looping transition from vprboot plate to pure desktop wallpaper.\n\
             // Hand off with: plymouth quit --retain-splash\n\n\
             Window.SetBackgroundTopColor({rf:.4}, {gf:.4}, {bf:.4});\n\
             Window.SetBackgroundBottomColor({rf:.4}, {gf:.4}, {bf:.4});\n\n\
             screen_w = Window.GetWidth();\n\
             screen_h = Window.GetHeight();\n\n\
             wallpaper_img = Image(\"wallpaper.jpg\");\n\
             wallpaper_sprite = NULL;\n\
             if (wallpaper_img) {{\n\
                 wallpaper_scaled = wallpaper_img.Scale(screen_w, screen_h);\n\
                 wallpaper_sprite = Sprite(wallpaper_scaled);\n\
                 wallpaper_sprite.SetPosition(0, 0, 0);\n\
                 wallpaper_sprite.SetOpacity(1.0);\n\
             }}\n\n\
             veil_img = Image(\"veil.png\");\n\
             veil_sprite = NULL;\n\
             if (veil_img) {{\n\
                 veil_sprite = Sprite(veil_img.Scale(screen_w, screen_h));\n\
                 veil_sprite.SetPosition(0, 0, 10);\n\
                 veil_sprite.SetOpacity(0.55);\n\
             }} else if (wallpaper_sprite) {{\n\
                 wallpaper_sprite.SetOpacity(0.45);\n\
             }}\n\n\
             emblem_img = Image(\"emblem.png\");\n\
             emblem_sprite = NULL;\n\
             if (emblem_img) {{\n\
                 emblem_sprite = Sprite(emblem_img);\n\
                 emblem_sprite.SetPosition(\n\
                     (screen_w - emblem_img.GetWidth()) / 2,\n\
                     (screen_h - emblem_img.GetHeight()) / 2,\n\
                     20\n\
                 );\n\
                 emblem_sprite.SetOpacity(1.0);\n\
             }}\n\n\
             // Monotonic non-looping progress state: 0.0 -> 1.0, locked at 1.0 once reached.\n\
             clamped = 0.0;\n\n\
             fun advance_progress(target) {{\n\
                 if (target < 0.0) target = 0.0;\n\
                 if (target > 1.0) target = 1.0;\n\
                 if (target > clamped) {{\n\
                     clamped = target;\n\
                 }}\n\
                 if (clamped >= 1.0) {{\n\
                     clamped = 1.0;\n\
                 }}\n\
             }}\n\n\
             fun render_frame() {{\n\
                 inv = 1.0 - clamped;\n\
                 ease_out = 1.0 - (inv * inv * inv);\n\
                 veil_opacity = 0.55 * (1.0 - ease_out);\n\
                 if (clamped >= 1.0) {{\n\
                     veil_opacity = 0.0;\n\
                 }}\n\n\
                 if (clamped <= 0.72) {{\n\
                     emblem_opacity = 1.0;\n\
                 }} else {{\n\
                     phase = (clamped - 0.72) / 0.28;\n\
                     if (phase > 1.0) phase = 1.0;\n\
                     phase_inv = 1.0 - phase;\n\
                     phase_ease = 1.0 - (phase_inv * phase_inv * phase_inv);\n\
                     emblem_opacity = 1.0 - phase_ease;\n\
                 }}\n\
                 if (clamped >= 1.0) {{\n\
                     emblem_opacity = 0.0;\n\
                 }}\n\n\
                 if (veil_sprite) {{\n\
                     veil_sprite.SetOpacity(veil_opacity);\n\
                 }} else if (wallpaper_sprite) {{\n\
                     wallpaper_sprite.SetOpacity(1.0 - veil_opacity);\n\
                 }}\n\
                 if (emblem_sprite) {{\n\
                     emblem_sprite.SetOpacity(emblem_opacity);\n\
                 }}\n\
             }}\n\n\
             fun boot_progress_callback(duration, progress) {{\n\
                 advance_progress(progress);\n\
                 render_frame();\n\
             }}\n\n\
             fun refresh_callback() {{\n\
                 if (clamped < 1.0) {{\n\
                     advance_progress(clamped + 0.008);\n\
                     render_frame();\n\
                 }}\n\
             }}\n\n\
             fun quit_callback() {{\n\
                 clamped = 1.0;\n\
                 render_frame();\n\
             }}\n\n\
             Plymouth.SetBootProgressFunction(boot_progress_callback);\n\
             Plymouth.SetRefreshFunction(refresh_callback);\n\
             Plymouth.SetQuitFunction(quit_callback);\n\
             render_frame();\n",
            title = theme.title,
            slug = theme.slug,
        )
    }

    /// Writes `vprboot.conf`, `vapour-cinematic.plymouth`, and `vapour-cinematic.script` into `out_dir`.
    pub fn sync_theme_bundle(
        &self,
        out_dir: &Path,
        theme: &ThemePalette,
    ) -> io::Result<Vec<PathBuf>> {
        fs::create_dir_all(out_dir)?;
        let conf_path = out_dir.join("vprboot.conf");
        let plymouth_path = out_dir.join("vapour-cinematic.plymouth");
        let script_path = out_dir.join("vapour-cinematic.script");

        fs::write(&conf_path, self.render_conf())?;
        fs::write(&plymouth_path, Self::render_plymouth_theme_conf())?;
        fs::write(&script_path, Self::render_plymouth_script(theme))?;

        Ok(vec![conf_path, plymouth_path, script_path])
    }

    /// Renders this configuration in `limine.conf`-compatible text format.
    pub fn render_conf(&self) -> String {
        let mut out = String::new();
        out.push_str("# VapourOS vprboot Configuration (limine.conf compatible)\n");
        let _ = writeln!(out, "timeout: {}", self.timeout_secs.min(30));
        let _ = writeln!(out, "default_entry: {}", self.default_entry.max(1));
        let _ = writeln!(out, "wallpaper: {}", self.wallpaper_path);
        out.push_str("wallpaper_style: stretched\n");
        let _ = writeln!(out, "term_background: {}", self.bg_hex);
        let _ = writeln!(out, "term_foreground: {}", self.fg_hex);
        out.push_str("interface_branding: VapourOS · vprboot\n");
        let _ = writeln!(
            out,
            "interface_branding_color: {}\n",
            self.branding_color_index.min(7)
        );

        for entry in &self.entries {
            let _ = writeln!(out, "/{}", entry.title);
            if let Some(c) = &entry.comment {
                let _ = writeln!(out, "    comment: {c}");
            }
            let _ = writeln!(out, "    protocol: {}", entry.protocol);
            let _ = writeln!(out, "    path: {}", entry.kernel_path);
            if entry.protocol == "linux" {
                if let Some(ucode) = &entry.ucode_path {
                    let _ = writeln!(out, "    module_path: {ucode}");
                }
                if let Some(initrd) = &entry.initrd_path {
                    let _ = writeln!(out, "    module_path: {initrd}");
                }
                if let Some(cmdline) = &entry.cmdline {
                    let _ = writeln!(out, "    cmdline: {cmdline}");
                }
            }
            out.push('\n');
        }
        out
    }

    /// Parses top-level entry titles and timeout from an existing `vprboot` / `limine.conf`.
    pub fn parse_summary(raw: &str) -> (Option<u32>, Vec<String>) {
        let mut timeout = None;
        let mut titles = Vec::new();
        for line in raw.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("timeout:") {
                timeout = rest.trim().parse::<u32>().ok();
            } else if let Some(title) = line.strip_prefix('/') {
                let title = title.trim();
                if !title.is_empty() {
                    titles.push(title.to_string());
                }
            }
        }
        (timeout, titles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::theme_or_default;

    #[test]
    fn generates_themed_vprboot_conf_with_snapshots_and_dual_boot() {
        let snaps = vec!["101".into(), "102".into(), "103".into()];
        let cfg = VprBootConfig::for_vapouros_luks(
            theme_or_default("mosslight"),
            "@",
            Some("11111111-2222-3333-4444-555555555555"),
            Some("boot():/amd-ucode.img"),
            &snaps,
            Some("boot():/EFI/Microsoft/Boot/bootmgfw.efi"),
        );
        let conf = cfg.render_conf();
        assert!(conf.contains("vprboot"));
        assert!(conf.contains("timeout: 3"));
        assert!(conf.contains("rd.luks.name=11111111-2222-3333-4444-555555555555=cryptroot"));
        assert!(conf.contains("boot():/amd-ucode.img"));
        assert!(conf.contains("boot():/vapour/plates/mosslight.jpg"));
        assert!(conf.contains("interface_branding_color: 2"));
        assert!(conf.contains("lockdown=integrity"));
        assert!(conf.contains("efi_chainload"));
        let (timeout, titles) = VprBootConfig::parse_summary(&conf);
        assert_eq!(timeout, Some(3));
        assert_eq!(titles.len(), 5);
    }

    #[test]
    fn cmdline_includes_seamless_flicker_free_flags() {
        let theme = theme_or_default("stardust");
        let cfg = VprBootConfig::for_vapouros(theme, "@", &["42".into()], None);
        let conf = cfg.render_conf();
        assert!(conf.contains("quiet splash"));
        assert!(conf.contains("loglevel=3"));
        assert!(conf.contains("rd.udev.log_level=3"));
        assert!(conf.contains("vt.global_cursor_default=0"));
        assert!(
            conf.contains("lockdown=integrity lsm=landlock,lockdown,yama,integrity,bpf,apparmor")
        );
        assert!(conf.contains("rootflags=subvol=@"));
    }

    #[test]
    fn cinematic_spec_is_single_pass_non_looping_with_matching_slug() {
        let theme = theme_or_default("lilywater");
        let cfg = VprBootConfig::for_vapouros(theme, "@", &[], None);
        let spec = cfg.cinematic_spec(theme);
        assert_eq!(spec.theme_slug, "lilywater");
        assert_eq!(spec.plate_esp_path, "boot():/vapour/plates/lilywater.jpg");
        assert_eq!(
            spec.plate_plymouth_path,
            "/usr/share/plymouth/themes/vapour-cinematic/wallpaper.jpg"
        );
        assert_eq!(
            spec.plate_desktop_path,
            "/usr/share/vapouros/plates/lilywater.jpg"
        );
        assert!(spec.retain_splash);
        assert!(!spec.loop_animation);
    }

    #[test]
    fn sync_theme_bundle_writes_all_three_files_with_monotonic_fade_to_zero() {
        let theme = theme_or_default("mosslight");
        let cfg = VprBootConfig::for_vapouros(theme, "@", &[], None);
        let out_dir =
            std::env::temp_dir().join(format!("vapour-vprboot-bundle-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&out_dir);

        let files = cfg
            .sync_theme_bundle(&out_dir, theme)
            .expect("sync_theme_bundle should write all files");
        assert_eq!(files.len(), 3);
        for p in &files {
            assert!(p.exists(), "expected {} to exist", p.display());
        }

        let conf = fs::read_to_string(out_dir.join("vprboot.conf")).unwrap();
        assert!(conf.contains("boot():/vapour/plates/mosslight.jpg"));

        let plymouth = fs::read_to_string(out_dir.join("vapour-cinematic.plymouth")).unwrap();
        assert!(plymouth.contains("[Plymouth Theme]"));
        assert!(plymouth.contains("ModuleName=script"));
        assert!(plymouth.contains("vapour-cinematic.script"));

        let script = fs::read_to_string(out_dir.join("vapour-cinematic.script")).unwrap();
        assert!(script.contains("Image(\"wallpaper.jpg\")"));
        assert!(script.contains("Image(\"emblem.png\")"));
        assert!(script.contains("boot_progress_callback(duration, progress)"));
        assert!(script.contains("refresh_callback()"));
        assert!(script.contains("if (clamped >= 1.0)"));
        assert!(script.contains("clamped = 1.0;"));
        assert!(script.contains("veil_opacity = 0.0;"));
        assert!(script.contains("emblem_opacity = 0.0;"));
        assert!(script.contains("0.72"));

        let _ = fs::remove_dir_all(&out_dir);
    }
}
