use crate::theme::ThemePalette;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

/// Maximum number of read-only Btrfs rollback snapshot entries emitted in `vprboot`.
pub const VPRBOOT_MAX_SNAPSHOTS: usize = 5;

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
        let sec_flags =
            "quiet splash lockdown=integrity lsm=landlock,lockdown,yama,integrity,bpf,apparmor";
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
}
