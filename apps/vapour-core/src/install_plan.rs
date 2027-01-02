use crate::arch::{BuildingBlockKind, BUILDING_BLOCKS};

/// Parallel download concurrency configured in `pacman.conf` during install and runtime.
pub const PACMAN_PARALLEL_DOWNLOADS: usize = 16;

/// Low-overhead Btrfs mount options optimised for NVMe/SSD bare-metal installs.
pub const BTRFS_FAST_MOUNT_OPTS: &str = "noatime,compress=zstd:1,ssd,space_cache=v2,discard=async";

/// Multi-threaded zstd compression flag passed to `mkinitcpio` (`zstd -T0`).
pub const MKINITCPIO_ZSTD_FLAGS: &str = "-T0";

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

/// Fast-path tuning parameters baked into generated install scripts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FastPathProfile {
    pub parallel_downloads: usize,
    pub no_progress_bar: bool,
    pub btrfs_mount_opts: &'static str,
    pub mkinitcpio_compressor: &'static str,
    pub mkinitcpio_flags: &'static str,
    pub single_chroot_batch: bool,
    pub skip_redundant_sync: bool,
}

impl Default for FastPathProfile {
    fn default() -> Self {
        Self {
            parallel_downloads: PACMAN_PARALLEL_DOWNLOADS,
            no_progress_bar: true,
            btrfs_mount_opts: BTRFS_FAST_MOUNT_OPTS,
            mkinitcpio_compressor: "zstd",
            mkinitcpio_flags: MKINITCPIO_ZSTD_FLAGS,
            single_chroot_batch: true,
            skip_redundant_sync: true,
        }
    }
}

/// Phase metadata consumed by the installer TUI for a live phase rail and ETA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPhase {
    pub label: &'static str,
    pub detail: String,
    pub est_seconds: u32,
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
    pub fn fast_path_profile(&self) -> FastPathProfile {
        FastPathProfile::default()
    }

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

    /// Returns structured phase metadata with realistic non-zero timing estimates.
    pub fn build_phases(&self) -> Vec<InstallPhase> {
        let pkg_count = self.selected_packages().len();
        let pkg_est_secs = match self.profile {
            InstallProfile::Minimal => 32,
            InstallProfile::Full => 48,
            InstallProfile::Gaming => 75,
        };
        let fp = self.fast_path_profile();

        match self.mode {
            InstallMode::ArchOverlay => vec![
                InstallPhase {
                    label: "Preflight",
                    detail: "verify Arch Linux host, network mirrors, and user privileges".into(),
                    est_seconds: 3,
                },
                InstallPhase {
                    label: "Safety",
                    detail: "create pre-vapouros Snapper snapshot (if Btrfs/Snapper present)".into(),
                    est_seconds: 4,
                },
                InstallPhase {
                    label: "Backup",
                    detail: "archive existing ~/.config rice targets to ~/.local/state/vapour/backup-<ts>".into(),
                    est_seconds: 3,
                },
                InstallPhase {
                    label: "Arch Building Blocks",
                    detail: format!(
                        "pacman -Syu --needed (ParallelDownloads = {}, NoProgressBar, {pkg_count} packages, profile={})",
                        fp.parallel_downloads,
                        self.profile.slug()
                    ),
                    est_seconds: pkg_est_secs,
                },
                InstallPhase {
                    label: "VapourOS Rice",
                    detail: format!(
                        "apply theme `{}` to foot, GTK3/4, Qt, fuzzel, mako, starship, Noctalia, {}",
                        self.theme, self.compositor
                    ),
                    est_seconds: 4,
                },
                InstallPhase {
                    label: "Services",
                    detail: "enable NetworkManager, bluetooth, nftables, apparmor, seatd in one pass".into(),
                    est_seconds: 3,
                },
            ],
            InstallMode::FreshDiskPacstrap => {
                let mut phases = vec![
                    InstallPhase {
                        label: "Preflight",
                        detail: format!(
                            "verify target disk {} is unmounted and not live media",
                            self.target_disk
                        ),
                        est_seconds: 3,
                    },
                    InstallPhase {
                        label: "Partition",
                        detail: format!(
                            "GPT 2 GiB FAT32 ESP + Btrfs root on {} (no live-to-disk rsync)",
                            self.target_disk
                        ),
                        est_seconds: 4,
                    },
                ];
                if self.luks_encrypt {
                    phases.push(InstallPhase {
                        label: "Encryption",
                        detail: "format LUKS2 container on root partition with Argon2id".into(),
                        est_seconds: 6,
                    });
                }
                phases.extend([
                    InstallPhase {
                        label: "Subvolumes",
                        detail: format!(
                            "create @, @home, @snapshots, @log, @pkg (mount {})",
                            fp.btrfs_mount_opts
                        ),
                        est_seconds: 3,
                    },
                    InstallPhase {
                        label: "Pacstrap",
                        detail: format!(
                            "bootstrap Arch Linux + {pkg_count} building-block packages (ParallelDownloads = {}, NoProgressBar)",
                            fp.parallel_downloads
                        ),
                        est_seconds: pkg_est_secs,
                    },
                    InstallPhase {
                        label: "Config",
                        detail: format!(
                            "write fstab, hostname={}, hosts, locale={}, vconsole={}, pacman.conf, mkinitcpio.conf (zstd -T0)",
                            self.hostname, self.locale, self.keymap
                        ),
                        est_seconds: 2,
                    },
                    InstallPhase {
                        label: "Chroot",
                        detail: format!(
                            "single batched arch-chroot: tz={}, user={}, services, {}, single mkinitcpio -P (zstd -T0)",
                            self.timezone,
                            self.username,
                            self.bootloader.name()
                        ),
                        est_seconds: 14,
                    },
                    InstallPhase {
                        label: "VapourOS Rice",
                        detail: format!(
                            "deploy `{}` theme, Noctalia shell, and `{}` compositor",
                            self.theme, self.compositor
                        ),
                        est_seconds: 4,
                    },
                ]);
                phases
            }
            InstallMode::AlongsideDualBoot => vec![
                InstallPhase {
                    label: "Preflight",
                    detail: format!(
                        "probe contiguous free space on {} (>= 24 GiB required)",
                        self.target_disk
                    ),
                    est_seconds: 3,
                },
                InstallPhase {
                    label: "Dual-Boot ESP",
                    detail: "detect existing ESP headroom (>= 8 MiB -> XBOOTLDR hop; else dedicated ESP)".into(),
                    est_seconds: 4,
                },
                InstallPhase {
                    label: "Subvolumes",
                    detail: format!(
                        "create Btrfs @, @home, @snapshots, @log, @pkg in free region (mount {})",
                        fp.btrfs_mount_opts
                    ),
                    est_seconds: 3,
                },
                InstallPhase {
                    label: "Pacstrap",
                    detail: format!(
                        "install Arch Linux + {pkg_count} building-block packages (ParallelDownloads = {}, NoProgressBar)",
                        fp.parallel_downloads
                    ),
                    est_seconds: pkg_est_secs,
                },
                InstallPhase {
                    label: "Config",
                    detail: format!(
                        "write fstab, hostname={}, hosts, locale={}, vconsole={}, pacman.conf, mkinitcpio.conf (zstd -T0)",
                        self.hostname, self.locale, self.keymap
                    ),
                    est_seconds: 2,
                },
                InstallPhase {
                    label: "Chroot",
                    detail: format!(
                        "single batched arch-chroot: {}, preserve neighbour OS entries, single mkinitcpio -P (zstd -T0)",
                        self.bootloader.name()
                    ),
                    est_seconds: 14,
                },
                InstallPhase {
                    label: "VapourOS Rice",
                    detail: format!(
                        "deploy `{}` theme, Noctalia shell, and `{}` compositor",
                        self.theme, self.compositor
                    ),
                    est_seconds: 4,
                },
            ],
        }
    }

    /// Total estimated install duration in seconds across all planned phases.
    pub fn estimated_total_seconds(&self) -> u32 {
        self.build_phases().iter().map(|p| p.est_seconds).sum()
    }

    pub fn build_steps(&self) -> Vec<String> {
        self.build_phases()
            .into_iter()
            .map(|phase| format!("{}: {}", phase.label, phase.detail))
            .collect()
    }

    /// Renders a clean, fail-closed bash install script tuned for maximum bare-metal speed.
    ///
    /// Design choices vs traditional Arch installers:
    /// - `ParallelDownloads = 16` and `NoProgressBar` eliminate mirror stalls and TTY churn.
    /// - Btrfs mounted with `noatime,compress=zstd:1,ssd,space_cache=v2,discard=async`.
    /// - Host-side config file writes avoid redundant chroot spawns and `sync` barriers.
    /// - Single batched `arch-chroot` finalization runs one consolidated `mkinitcpio -P` (`zstd -T0`).
    pub fn render_install_script(&self) -> String {
        let fp = self.fast_path_profile();
        let pkgs = self.selected_packages().join(" ");
        let target_disk = sh_quote(&self.target_disk);
        let hostname = sh_quote(&self.hostname);
        let username = sh_quote(&self.username);
        let locale = sh_quote(&self.locale);
        let keymap = sh_quote(&self.keymap);
        let timezone = sh_quote(&self.timezone);
        let theme = sh_quote(&self.theme);
        let compositor = sh_quote(&self.compositor);

        let mut out = String::with_capacity(4096);
        out.push_str("#!/usr/bin/env bash\n");
        out.push_str("set -euo pipefail\n");
        out.push_str("# VapourOS fast-path installer (fail-closed, zero redundant sync/chroot)\n");
        out.push_str(&format!(
            "# Estimated total duration: {}s (profile={})\n\n",
            self.estimated_total_seconds(),
            self.profile.slug()
        ));

        match self.mode {
            InstallMode::ArchOverlay => {
                out.push_str("[[ -f /etc/arch-release ]] || { echo 'ERROR: Arch Linux host required' >&2; exit 1; }\n");
                out.push_str("command -v pacman >/dev/null || { echo 'ERROR: pacman not found' >&2; exit 1; }\n\n");

                out.push_str("# Safety snapshot if Snapper is configured\n");
                out.push_str("if command -v snapper >/dev/null; then\n");
                out.push_str("  snapper create --description 'pre-vapouros' || true\n");
                out.push_str("fi\n\n");

                out.push_str("# Backup existing rice targets\n");
                out.push_str("BACKUP_DIR=\"${XDG_STATE_HOME:-$HOME/.local/state}/vapour/backup-$(date +%Y%m%d-%H%M%S)\"\n");
                out.push_str("mkdir -p \"$BACKUP_DIR\"\n");
                out.push_str("for cfg in foot fuzzel mako gtk-3.0 gtk-4.0 starship.toml; do\n");
                out.push_str("  [[ -e \"$HOME/.config/$cfg\" ]] && cp -a \"$HOME/.config/$cfg\" \"$BACKUP_DIR/\" || true\n");
                out.push_str("done\n\n");

                out.push_str("# Fast pacman tuning (ParallelDownloads = 16, NoProgressBar)\n");
                out.push_str(
                    "sudo tee /etc/pacman.d/99-vapour-fast.conf >/dev/null <<'PACMAN_FAST'\n",
                );
                out.push_str("[options]\n");
                out.push_str(&format!("ParallelDownloads = {}\n", fp.parallel_downloads));
                if fp.no_progress_bar {
                    out.push_str("NoProgressBar\n");
                }
                out.push_str("PACMAN_FAST\n");
                out.push_str("sudo sed -i 's/^#\\?ParallelDownloads.*/ParallelDownloads = 16/' /etc/pacman.conf\n");
                out.push_str("sudo grep -q '^NoProgressBar' /etc/pacman.conf || sudo sed -i '/^\\[options\\]/a NoProgressBar' /etc/pacman.conf\n\n");

                out.push_str("# Fast multi-threaded initramfs compression: zstd -T0\n");
                out.push_str("sudo install -d -m 0755 /etc/mkinitcpio.conf.d\n");
                out.push_str("sudo tee /etc/mkinitcpio.conf.d/99-vapour-fast.conf >/dev/null <<'MKINIT_FAST'\n");
                out.push_str("COMPRESSION=\"zstd\"\n");
                out.push_str(&format!("COMPRESSION_OPTIONS=({})\n", fp.mkinitcpio_flags));
                out.push_str("MKINIT_FAST\n\n");

                out.push_str(&format!("sudo pacman -Syu --needed --noconfirm {pkgs}\n\n"));
                out.push_str(&format!("THEME={theme}\nCOMPOSITOR={compositor}\n"));
                out.push_str("echo \"Applying VapourOS theme=$THEME compositor=$COMPOSITOR\"\n");
                out.push_str("sudo systemctl enable --now NetworkManager bluetooth nftables apparmor seatd\n");
            }
            InstallMode::FreshDiskPacstrap | InstallMode::AlongsideDualBoot => {
                let is_fresh = self.mode == InstallMode::FreshDiskPacstrap;
                let use_luks = is_fresh && self.luks_encrypt;
                let btrfs_root_dev = if use_luks {
                    "/dev/mapper/cryptroot"
                } else {
                    "\"$ROOT_PART\""
                };
                let mkinitcpio_hooks = if use_luks {
                    "base systemd autodetect microcode modconf kms keyboard sd-vconsole block sd-encrypt filesystems fsck"
                } else {
                    "base systemd autodetect microcode modconf kms keyboard sd-vconsole block filesystems fsck"
                };

                // Strict fail-closed preflight checks
                out.push_str(
                    "[[ $EUID -eq 0 ]] || { echo 'ERROR: must run as root' >&2; exit 1; }\n",
                );
                out.push_str(&format!("TARGET_DISK={target_disk}\n"));
                out.push_str("[[ -b \"$TARGET_DISK\" ]] || { echo \"ERROR: target disk not found: $TARGET_DISK\" >&2; exit 1; }\n");
                out.push_str("if findmnt -rn -o SOURCE / | grep -q \"^${TARGET_DISK}\"; then\n");
                out.push_str(
                    "  echo 'ERROR: refusing to install onto live root device' >&2; exit 1\n",
                );
                out.push_str("fi\n\n");

                // Host pacman tuning for pacstrap speed
                out.push_str("# Tune live host pacman for maximum pacstrap throughput\n");
                out.push_str(&format!(
                    "sed -i 's/^#\\?ParallelDownloads.*/ParallelDownloads = {}/' /etc/pacman.conf\n",
                    fp.parallel_downloads
                ));
                if fp.no_progress_bar {
                    out.push_str("grep -q '^NoProgressBar' /etc/pacman.conf || sed -i '/^\\[options\\]/a NoProgressBar' /etc/pacman.conf\n");
                }
                out.push('\n');

                if is_fresh {
                    out.push_str(
                        "# Partition GPT: 2 GiB FAT32 ESP + Btrfs root (no live-to-disk rsync)\n",
                    );
                    out.push_str("sgdisk --zap-all \"$TARGET_DISK\"\n");
                    out.push_str("sgdisk -n 1:0:+2G -t 1:ef00 -c 1:EFI -n 2:0:0 -t 2:8300 -c 2:VAPOUROS \"$TARGET_DISK\"\n");
                    out.push_str("udevadm settle\n");
                    out.push_str("if [[ \"$TARGET_DISK\" == *nvme* || \"$TARGET_DISK\" == *mmcblk* ]]; then\n");
                    out.push_str(
                        "  EFI_PART=\"${TARGET_DISK}p1\"; ROOT_PART=\"${TARGET_DISK}p2\"\n",
                    );
                    out.push_str("else\n");
                    out.push_str("  EFI_PART=\"${TARGET_DISK}1\"; ROOT_PART=\"${TARGET_DISK}2\"\n");
                    out.push_str("fi\n");
                    out.push_str("mkfs.fat -F 32 -n EFI \"$EFI_PART\"\n");
                    if use_luks {
                        out.push_str(
                            "cryptsetup luksFormat --type luks2 --pbkdf argon2id \"$ROOT_PART\"\n",
                        );
                        out.push_str("cryptsetup open \"$ROOT_PART\" cryptroot\n");
                    }
                    out.push_str(&format!("mkfs.btrfs -f -L VapourOS {btrfs_root_dev}\n\n"));
                } else {
                    out.push_str("# Dual-boot alongside: expects caller-validated EFI_PART and ROOT_PART in free space\n");
                    out.push_str(
                        ": \"${EFI_PART:?EFI_PART must be set for dual-boot alongside}\"\n",
                    );
                    out.push_str(
                        ": \"${ROOT_PART:?ROOT_PART must be set for dual-boot alongside}\"\n",
                    );
                    out.push_str("mkfs.btrfs -f -L VapourOS \"$ROOT_PART\"\n\n");
                }

                // Btrfs subvolume creation + fast mount options
                out.push_str("# Create Btrfs subvolumes and mount with fast options\n");
                out.push_str(&format!("BTRFS_OPTS={}\n", sh_quote(fp.btrfs_mount_opts)));
                out.push_str(&format!("mount -o \"$BTRFS_OPTS\" {btrfs_root_dev} /mnt\n"));
                out.push_str("for sub in @ @home @snapshots @log @pkg; do btrfs subvolume create \"/mnt/$sub\"; done\n");
                out.push_str("umount /mnt\n");
                out.push_str(&format!(
                    "mount -o \"subvol=@,$BTRFS_OPTS\" {btrfs_root_dev} /mnt\n"
                ));
                out.push_str("mkdir -p /mnt/{boot,home,.snapshots,var/log,var/cache/pacman/pkg}\n");
                out.push_str(&format!(
                    "mount -o \"subvol=@home,$BTRFS_OPTS\" {btrfs_root_dev} /mnt/home\n"
                ));
                out.push_str(&format!(
                    "mount -o \"subvol=@snapshots,$BTRFS_OPTS\" {btrfs_root_dev} /mnt/.snapshots\n"
                ));
                out.push_str(&format!(
                    "mount -o \"subvol=@log,$BTRFS_OPTS\" {btrfs_root_dev} /mnt/var/log\n"
                ));
                out.push_str(&format!(
                    "mount -o \"subvol=@pkg,$BTRFS_OPTS\" {btrfs_root_dev} /mnt/var/cache/pacman/pkg\n"
                ));
                out.push_str("mount -o fmask=0077,dmask=0077 \"$EFI_PART\" /mnt/boot\n\n");

                // Pacstrap in a single shot
                out.push_str(&format!("pacstrap -K /mnt {pkgs}\n\n"));

                // Host-side independent config writes (minimal I/O, no redundant sync or chroot)
                out.push_str("# Write independent config files directly from host (no extra chroot spawns)\n");
                out.push_str("genfstab -U /mnt > /mnt/etc/fstab\n");
                out.push_str(&format!("HOSTNAME={hostname}\nUSERNAME={username}\nLOCALE={locale}\nKEYMAP={keymap}\nTIMEZONE={timezone}\nTHEME={theme}\nCOMPOSITOR={compositor}\n"));
                out.push_str("printf '%s\\n' \"$HOSTNAME\" > /mnt/etc/hostname\n");
                out.push_str("cat > /mnt/etc/hosts <<HOSTS\n");
                out.push_str("127.0.0.1 localhost\n");
                out.push_str("::1       localhost\n");
                out.push_str("127.0.1.1 ${HOSTNAME}.localdomain ${HOSTNAME}\n");
                out.push_str("HOSTS\n");
                out.push_str("printf 'LANG=%s\\n' \"$LOCALE\" > /mnt/etc/locale.conf\n");
                out.push_str("printf 'KEYMAP=%s\\n' \"$KEYMAP\" > /mnt/etc/vconsole.conf\n");

                out.push_str("cat > /mnt/etc/pacman.conf <<'PACMAN_CONF'\n");
                out.push_str("[options]\n");
                out.push_str(&format!("ParallelDownloads = {}\n", fp.parallel_downloads));
                if fp.no_progress_bar {
                    out.push_str("NoProgressBar\n");
                }
                out.push_str("HoldPkg = pacman glibc\nArchitecture = auto\nCheckSpace\nSigLevel = Required DatabaseOptional\nLocalFileSigLevel = Optional\n\n");
                out.push_str("[core]\nInclude = /etc/pacman.d/mirrorlist\n\n");
                out.push_str("[extra]\nInclude = /etc/pacman.d/mirrorlist\n");
                out.push_str("PACMAN_CONF\n");

                out.push_str("# Multi-threaded initramfs compression: zstd -T0\n");
                out.push_str("cat > /mnt/etc/mkinitcpio.conf <<'MKINIT_CONF'\n");
                out.push_str("MODULES=(btrfs)\nBINARIES=()\nFILES=()\n");
                out.push_str(&format!("HOOKS=({mkinitcpio_hooks})\n"));
                out.push_str("COMPRESSION=\"zstd\"\n");
                out.push_str(&format!("COMPRESSION_OPTIONS=({})\n", fp.mkinitcpio_flags));
                out.push_str("MKINIT_CONF\n\n");

                // Single batched arch-chroot finalization block
                out.push_str("# Single batched chroot finalization (one mount/teardown, one initramfs pass)\n");
                out.push_str("arch-chroot /mnt /bin/bash -euo pipefail <<VAPOUR_CHROOT\n");
                out.push_str("ln -sf \"/usr/share/zoneinfo/${TIMEZONE}\" /etc/localtime\n");
                out.push_str("hwclock --systohc\n");
                out.push_str("sed -i \"s/^#${LOCALE}/${LOCALE}/\" /etc/locale.gen\n");
                out.push_str("locale-gen\n");
                out.push_str("id -u \"${USERNAME}\" >/dev/null 2>&1 || useradd -m -G wheel,video,audio,input,seat -s /bin/bash \"${USERNAME}\"\n");
                out.push_str("systemctl enable NetworkManager bluetooth nftables apparmor seatd\n");
                match self.bootloader {
                    BootloaderKind::SystemdBoot => {
                        out.push_str("bootctl install\n");
                    }
                    BootloaderKind::VprBoot => {
                        out.push_str("limine-install || echo 'WARN: install limine EFI binary onto /boot' >&2\n");
                    }
                }
                out.push_str("mkinitcpio -P\n");
                out.push_str("VAPOUR_CHROOT\n\n");

                out.push_str("# Clean unmount flushes page cache without redundant sync calls\n");
                out.push_str("umount -R /mnt\n");
                if use_luks {
                    out.push_str("cryptsetup close cryptroot\n");
                }
            }
        }

        out
    }

    pub fn verify_confirmation(&self, typed: &str) -> bool {
        typed.trim() == self.mode.confirmation_word()
    }
}

/// POSIX single-quote escaping for safe embedding in generated bash scripts.
fn sh_quote(value: &str) -> String {
    if value.is_empty() {
        return "''".into();
    }
    let escaped = value.replace('\'', "'\"'\"'");
    format!("'{escaped}'")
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

    #[test]
    fn fast_path_script_uses_parallel_pacman_zstd_and_fast_btrfs() {
        let cfg = InstallConfig {
            mode: InstallMode::FreshDiskPacstrap,
            profile: InstallProfile::Full,
            ..Default::default()
        };
        let script = cfg.render_install_script();

        // Fail-closed shell options & no live rsync command
        assert!(script.contains("set -euo pipefail"));
        assert!(!script.lines().any(|l| l.trim_start().starts_with("rsync ")));

        // Pacman fast-path tuning
        assert!(script.contains("ParallelDownloads = 16"));
        assert!(script.contains("NoProgressBar"));

        // Multi-threaded initramfs compression (zstd -T0)
        assert!(script.contains("COMPRESSION=\"zstd\""));
        assert!(script.contains("COMPRESSION_OPTIONS=(-T0)"));
        assert!(script.contains("zstd -T0"));

        // Fast Btrfs mount options
        assert!(script.contains("noatime,compress=zstd:1,ssd,space_cache=v2,discard=async"));

        // Config files written directly from host
        for path in [
            "/mnt/etc/fstab",
            "/mnt/etc/hostname",
            "/mnt/etc/hosts",
            "/mnt/etc/locale.conf",
            "/mnt/etc/vconsole.conf",
            "/mnt/etc/pacman.conf",
            "/mnt/etc/mkinitcpio.conf",
        ] {
            assert!(script.contains(path), "missing config write for {path}");
        }

        // Single consolidated arch-chroot & single mkinitcpio -P pass
        assert_eq!(script.matches("arch-chroot /mnt").count(), 1);
        assert_eq!(script.matches("mkinitcpio -P").count(), 1);

        // No redundant standalone sync calls
        assert!(!script.lines().any(|l| l.trim() == "sync"));
    }

    #[test]
    fn phase_timings_are_nonzero_and_scale_with_profile() {
        let minimal = InstallConfig {
            mode: InstallMode::FreshDiskPacstrap,
            profile: InstallProfile::Minimal,
            ..Default::default()
        };
        let gaming = InstallConfig {
            mode: InstallMode::FreshDiskPacstrap,
            profile: InstallProfile::Gaming,
            ..Default::default()
        };

        for cfg in [&minimal, &gaming] {
            let phases = cfg.build_phases();
            assert!(!phases.is_empty());
            assert!(phases.iter().all(|p| p.est_seconds > 0));
            assert_eq!(
                cfg.estimated_total_seconds(),
                phases.iter().map(|p| p.est_seconds).sum::<u32>()
            );
        }

        assert!(gaming.estimated_total_seconds() > minimal.estimated_total_seconds());
    }
}
