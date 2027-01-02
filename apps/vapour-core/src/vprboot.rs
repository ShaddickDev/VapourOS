use crate::theme::ThemePalette;
use serde::{Deserialize, Serialize};

pub const VPRBOOT_MAX_SNAPSHOTS: usize = 5;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VprBootEntry {
    pub title: String,
    pub protocol: String,
    pub kernel_path: String,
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
    pub accent_hex: String,
    pub entries: Vec<VprBootEntry>,
}

impl VprBootConfig {
    /// Generates a VapourOS-themed `vprboot` config (limine.conf compatible) with Btrfs rollback entries.
    pub fn for_vapouros(
        theme: &ThemePalette,
        root_subvol: &str,
        snapshots: &[String],
        dual_boot_efi: Option<&str>,
    ) -> Self {
        let mut entries = vec![VprBootEntry {
            title: "VapourOS (Linux)".into(),
            protocol: "linux".into(),
            kernel_path: "boot():/vmlinuz-linux".into(),
            initrd_path: Some("boot():/initramfs-linux.img".into()),
            cmdline: Some(format!(
                "rootflags=subvol={root_subvol} rw quiet splash lockdown=integrity lsm=landlock,lockdown,yama,integrity,bpf,apparmor"
            )),
            comment: Some("Default VapourOS boot entry (vprboot)".into()),
        }];

        for snap in snapshots.iter().take(VPRBOOT_MAX_SNAPSHOTS) {
            entries.push(VprBootEntry {
                title: format!("VapourOS Snapshot · {snap}"),
                protocol: "linux".into(),
                kernel_path: "boot():/vmlinuz-linux".into(),
                initrd_path: Some("boot():/initramfs-linux.img".into()),
                cmdline: Some(format!(
                    "rootflags=subvol=@snapshots/{snap}/snapshot ro quiet splash"
                )),
                comment: Some("Read-only Btrfs rollback snapshot".into()),
            });
        }

        if let Some(efi) = dual_boot_efi {
            entries.push(VprBootEntry {
                title: "Other OS (EFI Chainload)".into(),
                protocol: "efi_chainload".into(),
                kernel_path: efi.into(),
                initrd_path: None,
                cmdline: None,
                comment: Some("Dual-boot entry".into()),
            });
        }

        Self {
            timeout_secs: 3,
            default_entry: 1,
            wallpaper_path: format!("boot():{}", theme.plate),
            bg_hex: theme.bg.trim_start_matches('#').into(),
            fg_hex: theme.fg.trim_start_matches('#').into(),
            accent_hex: theme.accent.trim_start_matches('#').into(),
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
            self.accent_hex
        ));

        for entry in &self.entries {
            out.push_str(&format!("/{}\n", entry.title));
            if let Some(c) = &entry.comment {
                out.push_str(&format!("    comment: {c}\n"));
            }
            out.push_str(&format!("    protocol: {}\n", entry.protocol));
            if entry.protocol == "linux" {
                out.push_str(&format!("    path: {}\n", entry.kernel_path));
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
        let cfg = VprBootConfig::for_vapouros(
            theme_or_default("mosslight"),
            "@",
            &snaps,
            Some("boot():/EFI/Microsoft/Boot/bootmgfw.efi"),
        );
        let conf = cfg.render_conf();
        assert!(conf.contains("vprboot"));
        assert!(conf.contains("timeout: 3"));
        assert!(conf.contains("lockdown=integrity"));
        assert!(conf.contains("efi_chainload"));
        let (timeout, titles) = VprBootConfig::parse_summary(&conf);
        assert_eq!(timeout, Some(3));
        assert_eq!(titles.len(), 5);
    }
}
