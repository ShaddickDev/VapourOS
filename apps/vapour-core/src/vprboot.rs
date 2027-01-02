use crate::theme::ThemePalette;
use serde::{Deserialize, Serialize};

pub const VPRBOOT_MAX_SNAPSHOTS: usize = 5;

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

impl VprBootConfig {
    /// Generates a VapourOS-themed `vprboot` config (limine.conf compatible) with ucode, optional LUKS2, and Btrfs rollback entries.
    pub fn for_vapouros(
        theme: &ThemePalette,
        root_subvol: &str,
        snapshots: &[String],
        dual_boot_efi: Option<&str>,
    ) -> Self {
        Self::for_vapouros_luks(theme, root_subvol, None, None, snapshots, dual_boot_efi)
    }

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
        let crypt_part = luks_uuid
            .map(|u| format!("rd.luks.name={u}=cryptroot "))
            .unwrap_or_default();

        let mut entries = vec![VprBootEntry {
            title: "VapourOS (Linux)".into(),
            protocol: "linux".into(),
            kernel_path: "boot():/vmlinuz-linux".into(),
            ucode_path: ucode_path.map(str::to_string),
            initrd_path: Some("boot():/initramfs-linux.img".into()),
            cmdline: Some(format!(
                "{crypt_part}rootflags=subvol={root_subvol} rw {sec_flags}"
            )),
            comment: Some("Default VapourOS boot entry (vprboot)".into()),
        }];

        for snap in snapshots.iter().take(VPRBOOT_MAX_SNAPSHOTS) {
            entries.push(VprBootEntry {
                title: format!("VapourOS Snapshot · {snap}"),
                protocol: "linux".into(),
                kernel_path: "boot():/vmlinuz-linux".into(),
                ucode_path: ucode_path.map(str::to_string),
                initrd_path: Some("boot():/initramfs-linux.img".into()),
                cmdline: Some(format!(
                    "{crypt_part}rootflags=subvol=@snapshots/{snap}/snapshot ro {sec_flags}"
                )),
                comment: Some("Read-only Btrfs rollback snapshot".into()),
            });
        }

        if let Some(efi) = dual_boot_efi {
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

    pub fn render_conf(&self) -> String {
        let mut out = String::new();
        out.push_str("# VapourOS vprboot Configuration (limine.conf compatible)\n");
        out.push_str(&format!("timeout: {}\n", self.timeout_secs.min(30)));
        out.push_str(&format!("default_entry: {}\n", self.default_entry.max(1)));
        out.push_str(&format!("wallpaper: {}\n", self.wallpaper_path));
        out.push_str("wallpaper_style: stretched\n");
        out.push_str(&format!("term_background: {}\n", self.bg_hex));
        out.push_str(&format!("term_foreground: {}\n", self.fg_hex));
        out.push_str("interface_branding: VapourOS · vprboot\n");
        out.push_str(&format!(
            "interface_branding_color: {}\n\n",
            self.branding_color_index.min(7)
        ));

        for entry in &self.entries {
            out.push_str(&format!("/{}\n", entry.title));
            if let Some(c) = &entry.comment {
                out.push_str(&format!("    comment: {c}\n"));
            }
            out.push_str(&format!("    protocol: {}\n", entry.protocol));
            if entry.protocol == "linux" {
                out.push_str(&format!("    path: {}\n", entry.kernel_path));
                if let Some(ucode) = &entry.ucode_path {
                    out.push_str(&format!("    module_path: {ucode}\n"));
                }
                if let Some(initrd) = &entry.initrd_path {
                    out.push_str(&format!("    module_path: {initrd}\n"));
                }
                if let Some(cmdline) = &entry.cmdline {
                    out.push_str(&format!("    cmdline: {cmdline}\n"));
                }
            } else {
                out.push_str(&format!("    path: {}\n", entry.kernel_path));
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
                if !title.trim().is_empty() {
                    titles.push(title.trim().to_string());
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
