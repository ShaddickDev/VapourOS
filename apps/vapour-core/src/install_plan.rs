use crate::arch::{BuildingBlockKind, BUILDING_BLOCKS};

/// Independent installer modes — moves away from live-to-disk squashfs `rsync`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallMode {
    /// Omarchy / Ryoku 2 style overlay on an existing Arch Linux / CachyOS system.
    ArchOverlay,
    /// Independent fresh-disk install using `pacstrap` + Btrfs subvolumes + optional LUKS2.
    FreshDiskPacstrap,
    /// Dual-boot alongside Windows / Linux using free space + XBOOTLDR / dedicated ESP.
    AlongsideDualBoot,
}

impl InstallMode {
    pub fn title(self) -> &'static str {
        match self {
            Self::ArchOverlay => "Arch Overlay (Omarchy / Ryoku 2 style)",
            Self::FreshDiskPacstrap => "Fresh Disk Install (pacstrap + Btrfs)",
            Self::AlongsideDualBoot => "Dual-Boot Alongside (Auto ESP / XBOOTLDR)",
        }
    }

    pub fn confirmation_word(self) -> &'static str {
        match self {
            Self::ArchOverlay => "APPLY",
            Self::FreshDiskPacstrap => "WIPE",
            Self::AlongsideDualBoot => "INSTALL",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallProfile {
    Minimal,
    Full,
    Gaming,
}

impl InstallProfile {
    pub fn slug(self) -> &'static str {
        match self {
            Self::Minimal => "minimal",
            Self::Full => "full",
            Self::Gaming => "gaming",
        }
    }

    pub fn from_slug(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "minimal" => Self::Minimal,
            "gaming" => Self::Gaming,
            _ => Self::Full,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootloaderKind {
    SystemdBoot,
    VprBoot,
}

impl BootloaderKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::SystemdBoot => "systemd-boot",
            Self::VprBoot => "vprboot (limine-backed, Btrfs snapshots)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct InstallConfig {
    pub mode: InstallMode,
    pub profile: InstallProfile,
    pub theme: String,
    pub compositor: String,
    pub include_noctalia: bool,
    pub target_disk: String,
    pub hostname: String,
    pub username: String,
    pub locale: String,
    pub keymap: String,
    pub timezone: String,
    pub luks_encrypt: bool,
    pub bootloader: BootloaderKind,
    pub dry_run: bool,
}

impl Default for InstallConfig {
    fn default() -> Self {
        Self {
            mode: InstallMode::ArchOverlay,
            profile: InstallProfile::Full,
            theme: "stardust".into(),
            compositor: "vapourwc".into(),
            include_noctalia: true,
            target_disk: "/dev/nvme0n1".into(),
            hostname: "vapouros".into(),
            username: "vapour".into(),
            locale: "en_US.UTF-8".into(),
            keymap: "us".into(),
            timezone: "UTC".into(),
            luks_encrypt: true,
            bootloader: BootloaderKind::VprBoot,
            dry_run: true,
        }
    }
}

impl InstallConfig {
    pub fn selected_packages(&self) -> Vec<&'static str> {
        let mut pkgs = Vec::new();
        for block in BUILDING_BLOCKS {
            let include = match block.kind {
                BuildingBlockKind::BaseKernel
                | BuildingBlockKind::GraphicsWayland
                | BuildingBlockKind::PortalsSecurity
                | BuildingBlockKind::AudioNetBt
                | BuildingBlockKind::DesktopRice => true,
                BuildingBlockKind::DevCli => {
                    matches!(self.profile, InstallProfile::Full | InstallProfile::Gaming)
                }
                BuildingBlockKind::GamingOptional => self.profile == InstallProfile::Gaming,
                BuildingBlockKind::CompositorsShellOptional => {
                    self.include_noctalia || self.compositor != "vapourwc"
                }
            };
            if include {
                pkgs.extend_from_slice(block.packages);
            }
        }
        pkgs
    }

    pub fn build_steps(&self) -> Vec<String> {
        let pkg_count = self.selected_packages().len();
        let mut steps = Vec::new();
        match self.mode {
            InstallMode::ArchOverlay => {
                steps.push(
                    "Preflight: verify Arch Linux host, network mirrors, and user privileges"
                        .into(),
                );
                steps.push(
                    "Safety: create pre-vapouros Snapper snapshot (if Btrfs/Snapper present)"
                        .into(),
                );
                steps.push("Backup: archive existing ~/.config rice targets to ~/.local/state/vapour/backup-<ts>".into());
                steps.push(format!(
                    "Arch Building Blocks: pacman -Syu --needed ({pkg_count} packages, profile={})",
                    self.profile.slug()
                ));
                steps.push(format!("VapourOS Rice: apply theme `{}` to foot, GTK3/4, Qt, fuzzel, mako, starship, Noctalia, {}", self.theme, self.compositor));
                steps.push(
                    "Services: enable NetworkManager, bluetooth, nftables, apparmor, seatd".into(),
                );
            }
            InstallMode::FreshDiskPacstrap => {
                steps.push(format!(
                    "Preflight: verify target disk {} is unmounted and not live media",
                    self.target_disk
                ));
                steps.push(format!(
                    "Partition: GPT 2 GiB FAT32 ESP + Btrfs root on {} (no live-to-disk rsync)",
                    self.target_disk
                ));
                if self.luks_encrypt {
                    steps.push(
                        "Encryption: format LUKS2 container on root partition with Argon2id".into(),
                    );
                }
                steps.push(
                    "Subvolumes: create @, @home, @snapshots, @log, @pkg (mount zstd:1,noatime)"
                        .into(),
                );
                steps.push(format!("Pacstrap: bootstrap Arch Linux + {pkg_count} building-block packages from mirrors"));
                steps.push(format!(
                    "System: hostname={}, user={}, locale={}, keymap={}, tz={}",
                    self.hostname, self.username, self.locale, self.keymap, self.timezone
                ));
                steps.push(format!(
                    "Bootloader: install {} with Snapper rollback entries",
                    self.bootloader.name()
                ));
                steps.push(format!(
                    "VapourOS Rice: deploy `{}` theme, Noctalia shell, and `{}` compositor",
                    self.theme, self.compositor
                ));
            }
            InstallMode::AlongsideDualBoot => {
                steps.push(format!(
                    "Preflight: probe contiguous free space on {} (>= 24 GiB required)",
                    self.target_disk
                ));
                steps.push("Dual-Boot ESP: detect existing ESP headroom (>= 8 MiB -> XBOOTLDR hop; else dedicated ESP)".into());
                steps.push(
                    "Subvolumes: create Btrfs @, @home, @snapshots, @log, @pkg in free region"
                        .into(),
                );
                steps.push(format!(
                    "Pacstrap: install Arch Linux + {pkg_count} building-block packages"
                ));
                steps.push(format!(
                    "Bootloader: install {} preserving Windows / neighbour OS entries",
                    self.bootloader.name()
                ));
                steps.push(format!(
                    "VapourOS Rice: deploy `{}` theme, Noctalia shell, and `{}` compositor",
                    self.theme, self.compositor
                ));
            }
        }
        steps
    }

    pub fn verify_confirmation(&self, typed: &str) -> bool {
        typed.trim() == self.mode.confirmation_word()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirmation_words_are_strict() {
        let mut cfg = InstallConfig::default();
        assert!(cfg.verify_confirmation("APPLY"));
        assert!(!cfg.verify_confirmation("yes"));
        cfg.mode = InstallMode::FreshDiskPacstrap;
        assert!(cfg.verify_confirmation("WIPE"));
        assert!(!cfg.verify_confirmation("y"));
        cfg.mode = InstallMode::AlongsideDualBoot;
        assert!(cfg.verify_confirmation("INSTALL"));
    }

    #[test]
    fn pacstrap_plan_avoids_live_rsync() {
        let cfg = InstallConfig {
            mode: InstallMode::FreshDiskPacstrap,
            profile: InstallProfile::Gaming,
            ..Default::default()
        };
        let steps = cfg.build_steps();
        assert!(steps.iter().any(|s| s.contains("Pacstrap")));
        assert!(steps.iter().any(|s| s.contains("@snapshots")));
        assert!(cfg.selected_packages().contains(&"steam"));
    }
}
