use crate::theme::{hex_to_rgb, ThemePalette};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Maximum number of read-only Btrfs rollback snapshot entries emitted in `vpr-boot`.
pub const VPRBOOT_MAX_SNAPSHOTS: usize = 5;

/// Canonical directory holding real VapourOS theme background plates on the ISO and installed system.
pub const VPR_ISO_PLATES_DIR: &str = "/usr/share/vapour/plates";

/// Canonical directory holding native `vpr-splash` boot themes (Plymouth-independent).
pub const VPR_SPLASH_THEMES_DIR: &str = "/usr/share/vapour/boot/themes";

/// Canonical initial veil opacity in permille (`550` = `0.55`).
pub const VPR_SPLASH_INITIAL_VEIL_PERMILLE: u32 = 550;

/// Canonical progress threshold in permille (`720` = `0.72`) where the emblem begins fading out.
pub const VPR_SPLASH_EMBLEM_FADE_START_PERMILLE: u32 = 720;

/// Universal typed identifier for core VapourOS (`vpr-*`) distro components.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum VprComponent {
    Vpr,
    VprBoot,
    VprSplash,
    VprLock,
    VprShot,
    VprClip,
    VprNotify,
    VprPolkit,
    VprPortal,
    VprMedia,
    VprPhoenix,
    VprWc,
    VprCc,
    VprWall,
}

impl VprComponent {
    /// Canonical kebab-case `vpr-*` identifier used across Rust, Blood, Ship, configs, and docs.
    pub const fn canonical_name(self) -> &'static str {
        match self {
            Self::Vpr => "vpr",
            Self::VprBoot => "vpr-boot",
            Self::VprSplash => "vpr-splash",
            Self::VprLock => "vpr-lock",
            Self::VprShot => "vpr-shot",
            Self::VprClip => "vpr-clip",
            Self::VprNotify => "vpr-notify",
            Self::VprPolkit => "vpr-polkit",
            Self::VprPortal => "vpr-portal",
            Self::VprMedia => "vpr-media",
            Self::VprPhoenix => "vpr-phoenix",
            Self::VprWc => "vpr-wc",
            Self::VprCc => "vpr-cc",
            Self::VprWall => "vpr-wall",
        }
    }
}

/// Ordered stages of the native, Plymouth-independent VapourOS boot sequence.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum VprBootStage {
    BootMenu,
    LuksUnlock,
    SplashReveal,
    DesktopHandoff,
}

impl VprBootStage {
    pub const ALL: [Self; 4] = [
        Self::BootMenu,
        Self::LuksUnlock,
        Self::SplashReveal,
        Self::DesktopHandoff,
    ];

    pub const fn index(self) -> u8 {
        match self {
            Self::BootMenu => 1,
            Self::LuksUnlock => 2,
            Self::SplashReveal => 3,
            Self::DesktopHandoff => 4,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::BootMenu => "vpr-boot",
            Self::LuksUnlock => "LUKS unlock",
            Self::SplashReveal => "vpr-splash reveal",
            Self::DesktopHandoff => "Desktop",
        }
    }
}

/// Clamps boot reveal progress to `0..=1000` permille (single-pass, never wraps).
pub const fn clamp_progress_permille(progress_permille: u32) -> u32 {
    if progress_permille > 1000 {
        1000
    } else {
        progress_permille
    }
}

/// Computes cubic ease-out veil opacity (`550` -> `0` permille). Matches Blood & Ship kernels.
pub fn veil_opacity_permille(progress_permille: u32) -> u32 {
    let p = clamp_progress_permille(progress_permille) as u64;
    let inv = 1000_u64 - p;
    // (inv / 1000)^3 = inv^3 / 10^9; veil = 550 * (inv^3 / 10^9)
    let inv_cubed = inv * inv * inv;
    ((u64::from(VPR_SPLASH_INITIAL_VEIL_PERMILLE) * inv_cubed) / 1_000_000_000_u64) as u32
}

/// Computes emblem opacity (`1000` until `720`, then cubic ease-out to `0`). Matches Blood & Ship kernels.
pub fn emblem_opacity_permille(progress_permille: u32) -> u32 {
    let p = clamp_progress_permille(progress_permille);
    if p <= VPR_SPLASH_EMBLEM_FADE_START_PERMILLE {
        return 1000;
    }
    if p >= 1000 {
        return 0;
    }
    let span = 1000_u64 - u64::from(VPR_SPLASH_EMBLEM_FADE_START_PERMILLE); // 280
    let rem = 1000_u64 - u64::from(p);
    // phase_inv = rem / span; opacity = 1000 * (rem / span)^3
    let rem_cubed = rem * rem * rem;
    let span_cubed = span * span * span;
    ((1000_u64 * rem_cubed) / span_cubed) as u32
}

/// Seamless, Plymouth-independent handoff specification connecting `vpr-boot` -> `vpr-splash` -> `vpr-wc`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CinematicBootSpec {
    pub theme_slug: String,
    pub plate_esp_path: String,
    pub plate_splash_path: String,
    pub plate_desktop_path: String,
    /// Keeps the final `vpr-splash` frame retained on screen for `vpr-lock` / `vpr-wc` / `vpr-wall`
    /// with zero black frame and no Plymouth dependency.
    pub retain_frame: bool,
    /// Strictly single-pass, continuous, never loops.
    pub loop_animation: bool,
    /// Confirms this boot manager runs independently of Plymouth.
    pub plymouth_independent: bool,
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

    /// Describes the continuous, non-looping, Plymouth-independent boot handoff for `theme`.
    pub fn cinematic_spec(&self, theme: &ThemePalette) -> CinematicBootSpec {
        CinematicBootSpec {
            theme_slug: theme.slug.to_string(),
            plate_esp_path: format!("boot():/vapour/plates/{}.jpg", theme.slug),
            plate_splash_path: format!("{}/{}/background.jpg", VPR_SPLASH_THEMES_DIR, theme.slug),
            plate_desktop_path: format!("{}/{}.jpg", VPR_ISO_PLATES_DIR, theme.slug),
            retain_frame: true,
            loop_animation: false,
            plymouth_independent: true,
        }
    }

    /// Renders the native, Plymouth-independent `vpr-splash.toml` descriptor synced to `theme`.
    pub fn render_splash_manifest(theme: &ThemePalette) -> String {
        let (r, g, b) = hex_to_rgb(theme.bg);
        let rf = f64::from(r) / 255.0;
        let gf = f64::from(g) / 255.0;
        let bf = f64::from(b) / 255.0;
        format!(
            "# VapourOS Native Boot Splash Manifest (Plymouth-independent)\n\
             [splash]\n\
             engine = \"{splash}\"\n\
             theme = \"{slug}\"\n\
             title = \"{title}\"\n\
             background = \"{plates_dir}/{slug}.jpg\"\n\
             esp_plate = \"boot():/vapour/plates/{slug}.jpg\"\n\
             emblem = \"/usr/share/vapour/vpr-phoenix.png\"\n\
             bg_rgb = [{rf:.4}, {gf:.4}, {bf:.4}]\n\
             bg_hex = \"{bg_hex}\"\n\
             accent_hex = \"{accent_hex}\"\n\
             plymouth_independent = true\n\n\
             [transition]\n\
             curve = \"cubic_ease_out\"\n\
             initial_veil_permille = {veil}\n\
             final_veil_permille = 0\n\
             emblem_fade_start_permille = {fade_start}\n\
             emblem_final_permille = 0\n\
             retain_frame = true\n\
             loop_animation = false\n\n\
             [handoff]\n\
             boot_menu = \"{boot}\"\n\
             lock = \"{lock}\"\n\
             compositor = \"{wc}\"\n\
             wallpaper = \"{wall}\"\n",
            splash = VprComponent::VprSplash.canonical_name(),
            slug = theme.slug,
            title = theme.title,
            plates_dir = VPR_ISO_PLATES_DIR,
            bg_hex = theme.bg,
            accent_hex = theme.accent,
            veil = VPR_SPLASH_INITIAL_VEIL_PERMILLE,
            fade_start = VPR_SPLASH_EMBLEM_FADE_START_PERMILLE,
            boot = VprComponent::VprBoot.canonical_name(),
            lock = VprComponent::VprLock.canonical_name(),
            wc = VprComponent::VprWc.canonical_name(),
            wall = VprComponent::VprWall.canonical_name(),
        )
    }

    /// Renders the `vpr-boot-theme.toml` registry entry binding boot menu, splash, and desktop plates.
    pub fn render_boot_sync_manifest(&self, theme: &ThemePalette) -> String {
        let spec = self.cinematic_spec(theme);
        format!(
            "# VapourOS Boot Theme Sync Manifest (universal vpr-* schema)\n\
             schema = \"vpr-boot-theme/v1\"\n\
             theme_slug = \"{slug}\"\n\
             plate_esp = \"{esp}\"\n\
             plate_splash = \"{splash}\"\n\
             plate_desktop = \"{desktop}\"\n\
             plymouth_independent = true\n\
             retain_frame = true\n\
             loop_animation = false\n\
             stages = [\"vpr-boot\", \"LUKS unlock\", \"vpr-splash reveal\", \"Desktop\"]\n",
            slug = spec.theme_slug,
            esp = spec.plate_esp_path,
            splash = spec.plate_splash_path,
            desktop = spec.plate_desktop_path,
        )
    }

    /// Writes `vprboot.conf`, `vpr-splash.toml`, and `vpr-boot-theme.toml` into `out_dir` (no Plymouth).
    pub fn sync_theme_bundle(
        &self,
        out_dir: &Path,
        theme: &ThemePalette,
    ) -> io::Result<Vec<PathBuf>> {
        fs::create_dir_all(out_dir)?;
        let conf_path = out_dir.join("vprboot.conf");
        let splash_path = out_dir.join("vpr-splash.toml");
        let sync_path = out_dir.join("vpr-boot-theme.toml");

        fs::write(&conf_path, self.render_conf())?;
        fs::write(&splash_path, Self::render_splash_manifest(theme))?;
        fs::write(&sync_path, self.render_boot_sync_manifest(theme))?;

        Ok(vec![conf_path, splash_path, sync_path])
    }

    /// Syncs the real ISO theme background plate `<plates_dir>/<slug>.jpg` alongside the native boot bundle.
    /// Copies the real plate to both `<out_dir>/plates/<slug>.jpg` (ESP layout) and `<out_dir>/background.jpg`.
    pub fn sync_iso_theme_bundle(
        &self,
        out_dir: &Path,
        plates_dir: &Path,
        theme: &ThemePalette,
    ) -> io::Result<Vec<PathBuf>> {
        let src_plate = plates_dir.join(format!("{}.jpg", theme.slug));
        let meta = fs::metadata(&src_plate)?;
        if meta.len() == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("ISO theme plate is empty: {}", src_plate.display()),
            ));
        }
        let mut files = self.sync_theme_bundle(out_dir, theme)?;
        let esp_plates_dir = out_dir.join("plates");
        fs::create_dir_all(&esp_plates_dir)?;
        let esp_plate = esp_plates_dir.join(format!("{}.jpg", theme.slug));
        let splash_bg = out_dir.join("background.jpg");
        fs::copy(&src_plate, &esp_plate)?;
        fs::copy(&src_plate, &splash_bg)?;
        files.push(esp_plate);
        files.push(splash_bg);
        Ok(files)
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
    fn cinematic_spec_is_plymouth_independent_with_iso_plate_paths() {
        let theme = theme_or_default("lilywater");
        let cfg = VprBootConfig::for_vapouros(theme, "@", &[], None);
        let spec = cfg.cinematic_spec(theme);
        assert_eq!(spec.theme_slug, "lilywater");
        assert_eq!(spec.plate_esp_path, "boot():/vapour/plates/lilywater.jpg");
        assert_eq!(
            spec.plate_splash_path,
            "/usr/share/vapour/boot/themes/lilywater/background.jpg"
        );
        assert_eq!(
            spec.plate_desktop_path,
            "/usr/share/vapour/plates/lilywater.jpg"
        );
        assert!(spec.retain_frame);
        assert!(!spec.loop_animation);
        assert!(spec.plymouth_independent);
    }

    #[test]
    fn universal_vpr_component_names_and_boot_stages_match_spec() {
        assert_eq!(VprComponent::Vpr.canonical_name(), "vpr");
        assert_eq!(VprComponent::VprBoot.canonical_name(), "vpr-boot");
        assert_eq!(VprComponent::VprSplash.canonical_name(), "vpr-splash");
        assert_eq!(VprComponent::VprLock.canonical_name(), "vpr-lock");
        assert_eq!(VprComponent::VprWc.canonical_name(), "vpr-wc");
        assert_eq!(VprComponent::VprCc.canonical_name(), "vpr-cc");
        assert_eq!(VprComponent::VprPhoenix.canonical_name(), "vpr-phoenix");
        assert_eq!(VprBootStage::ALL.len(), 4);
        assert_eq!(VprBootStage::SplashReveal.label(), "vpr-splash reveal");
    }

    #[test]
    fn reveal_math_is_monotonic_single_pass_to_zero() {
        assert_eq!(veil_opacity_permille(0), 550);
        assert_eq!(veil_opacity_permille(500), 68);
        assert_eq!(veil_opacity_permille(1000), 0);
        assert_eq!(veil_opacity_permille(1400), 0);
        assert_eq!(emblem_opacity_permille(0), 1000);
        assert_eq!(emblem_opacity_permille(720), 1000);
        assert!(emblem_opacity_permille(860) < 200);
        assert_eq!(emblem_opacity_permille(1000), 0);
        assert_eq!(emblem_opacity_permille(1400), 0);
    }

    #[test]
    fn sync_theme_bundle_writes_native_vpr_splash_without_plymouth() {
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

        let splash = fs::read_to_string(out_dir.join("vpr-splash.toml")).unwrap();
        assert!(splash.contains("engine = \"vpr-splash\""));
        assert!(splash.contains("background = \"/usr/share/vapour/plates/mosslight.jpg\""));
        assert!(splash.contains("emblem = \"/usr/share/vapour/vpr-phoenix.png\""));
        assert!(splash.contains("plymouth_independent = true"));
        assert!(splash.contains("retain_frame = true"));
        assert!(splash.contains("loop_animation = false"));
        assert!(splash.contains("initial_veil_permille = 550"));
        assert!(splash.contains("emblem_fade_start_permille = 720"));
        assert!(!splash.contains("[Plymouth Theme]"));

        let sync = fs::read_to_string(out_dir.join("vpr-boot-theme.toml")).unwrap();
        assert!(sync.contains("schema = \"vpr-boot-theme/v1\""));
        assert!(sync.contains("vpr-splash reveal"));
        assert!(sync.contains("plymouth_independent = true"));

        let _ = fs::remove_dir_all(&out_dir);
    }

    #[test]
    fn sync_iso_theme_bundle_copies_real_repo_plate() {
        let theme = theme_or_default("dionysus");
        let cfg = VprBootConfig::for_vapouros(theme, "@", &[], None);
        let plates_dir =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/vapour-render/plates");
        let out_dir =
            std::env::temp_dir().join(format!("vapour-vprboot-iso-sync-{}", std::process::id()));
        let _ = fs::remove_dir_all(&out_dir);

        let files = cfg
            .sync_iso_theme_bundle(&out_dir, &plates_dir, theme)
            .expect("sync_iso_theme_bundle should copy real ISO plate");
        assert_eq!(files.len(), 5);
        assert!(fs::metadata(out_dir.join("plates/dionysus.jpg")).unwrap().len() > 0);
        assert!(fs::metadata(out_dir.join("background.jpg")).unwrap().len() > 0);

        let _ = fs::remove_dir_all(&out_dir);
    }
}
