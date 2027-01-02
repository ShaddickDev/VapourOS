use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingBlockKind {
    BaseKernel,
    GraphicsWayland,
    PortalsSecurity,
    AudioNetBt,
    DesktopRice,
    DevCli,
    GamingOptional,
    CompositorsShellOptional,
}

#[derive(Debug, Clone)]
pub struct BuildingBlock {
    pub kind: BuildingBlockKind,
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub required: bool,
    pub packages: &'static [&'static str],
}

pub const BUILDING_BLOCKS: &[BuildingBlock] = &[
    BuildingBlock {
        kind: BuildingBlockKind::BaseKernel,
        id: "00-base",
        title: "Base, Kernel, Firmware & Btrfs Snapper",
        description: "Arch base, linux, full linux-firmware, ucode, Btrfs, Snapper, zram, LUKS",
        required: true,
        packages: &[
            "base",
            "base-devel",
            "linux",
            "linux-headers",
            "linux-firmware",
            "linux-firmware-qlogic",
            "linux-firmware-liquidio",
            "sof-firmware",
            "alsa-firmware",
            "alsa-ucm-conf",
            "amd-ucode",
            "intel-ucode",
            "btrfs-progs",
            "snapper",
            "snap-pac",
            "zram-generator",
            "mkinitcpio",
            "efibootmgr",
            "limine",
            "dosfstools",
            "cryptsetup",
            "tpm2-tss",
            "pacman-contrib",
            "reflector",
            "sudo",
            "kbd",
            "rsync",
            "zstd",
        ],
    },
    BuildingBlock {
        kind: BuildingBlockKind::GraphicsWayland,
        id: "10-graphics-wayland",
        title: "Graphics, Vulkan, VA-API, Wayland & Greeter",
        description: "Mesa, Intel/AMD/NVIDIA Vulkan ICDs, wlroots0.20, XWayland, greetd, cage",
        required: true,
        packages: &[
            "mesa",
            "vulkan-icd-loader",
            "vulkan-intel",
            "vulkan-radeon",
            "vulkan-nouveau",
            "vulkan-mesa-layers",
            "libva-utils",
            "libva-intel-driver",
            "intel-media-driver",
            "wayland",
            "wayland-protocols",
            "wlroots0.20",
            "xorg-xwayland",
            "libdrm",
            "libglvnd",
            "libinput",
            "libxkbcommon",
            "libxcb",
            "pixman",
            "seatd",
            "greetd",
            "cage",
        ],
    },
    BuildingBlock {
        kind: BuildingBlockKind::PortalsSecurity,
        id: "20-portals-security",
        title: "Portals, Polkit, Firewall & AppArmor",
        description:
            "XDG portals, polkit-gnome, gnome-keyring, dbus-broker, nftables, AppArmor, sbctl",
        required: true,
        packages: &[
            "xdg-desktop-portal",
            "xdg-desktop-portal-wlr",
            "xdg-desktop-portal-gtk",
            "xdg-user-dirs",
            "xdg-utils",
            "polkit",
            "polkit-gnome",
            "gnome-keyring",
            "dbus-broker",
            "dbus-broker-units",
            "nftables",
            "apparmor",
            "sbsigntools",
            "mokutil",
            "sbctl",
            "openssh",
            "gnupg",
            "openssl",
            "ca-certificates",
        ],
    },
    BuildingBlock {
        kind: BuildingBlockKind::AudioNetBt,
        id: "30-audio-net-bt",
        title: "PipeWire Audio, Bluetooth & Networking",
        description: "PipeWire (ALSA/Pulse/JACK), WirePlumber, BlueZ, NetworkManager, iwd, Avahi",
        required: true,
        packages: &[
            "pipewire",
            "pipewire-alsa",
            "pipewire-pulse",
            "pipewire-jack",
            "wireplumber",
            "pavucontrol",
            "playerctl",
            "pamixer",
            "bluez",
            "bluez-utils",
            "networkmanager",
            "iwd",
            "wireless-regdb",
            "avahi",
            "nss-mdns",
        ],
    },
    BuildingBlock {
        kind: BuildingBlockKind::DesktopRice,
        id: "40-desktop-rice",
        title: "Wayland Desktop Utils, Toolkits & Fonts",
        description:
            "foot, fuzzel, mako, cliphist, grim/slurp, swaylock, thunar, yazi, Qt/GTK, Nerd Fonts",
        required: true,
        packages: &[
            "foot",
            "wl-clipboard",
            "cliphist",
            "grim",
            "slurp",
            "swappy",
            "mako",
            "swayidle",
            "swaylock",
            "brightnessctl",
            "ddcutil",
            "kanshi",
            "wlr-randr",
            "udiskie",
            "gvfs",
            "thunar",
            "yazi",
            "fuzzel",
            "qt5-wayland",
            "qt6-wayland",
            "qt5ct",
            "qt6ct",
            "kvantum",
            "nwg-look",
            "papirus-icon-theme",
            "ttf-jetbrains-mono-nerd",
            "ttf-firacode-nerd",
            "ttf-cascadia-code-nerd",
            "ttf-hack-nerd",
            "ttf-iosevka-nerd",
            "ttf-meslo-nerd",
            "ttf-nerd-fonts-symbols",
            "ttf-nerd-fonts-symbols-mono",
            "ttf-jetbrains-mono",
            "inter-font",
            "ttf-liberation",
            "ttf-dejavu",
            "noto-fonts",
            "noto-fonts-emoji",
            "noto-fonts-extra",
            "fontconfig",
            "freetype2",
            "harfbuzz",
        ],
    },
    BuildingBlock {
        kind: BuildingBlockKind::DevCli,
        id: "50-dev-cli",
        title: "CLI, Shell & Developer Essentials",
        description:
            "git, gh, ripgrep, fd, fzf, bat, eza, btop, fastfetch, neovim, starship, zsh, flatpak",
        required: false,
        packages: &[
            "git",
            "github-cli",
            "curl",
            "wget",
            "jq",
            "ripgrep",
            "fd",
            "fzf",
            "bat",
            "eza",
            "btop",
            "fastfetch",
            "tmux",
            "neovim",
            "starship",
            "zsh",
            "unzip",
            "7zip",
            "man-db",
            "man-pages",
            "flatpak",
            "mise",
            "docker",
            "lazydocker",
        ],
    },
    BuildingBlock {
        kind: BuildingBlockKind::GamingOptional,
        id: "60-gaming-optional",
        title: "Gaming, Proton, GameMode & scx-scheds",
        description:
            "Steam, GameMode, MangoHud, Gamescope, scx-scheds, Wine, Lutris (needs multilib)",
        required: false,
        packages: &[
            "steam",
            "gamemode",
            "lib32-gamemode",
            "mangohud",
            "lib32-mangohud",
            "gamescope",
            "scx-scheds",
            "wine-staging",
            "lutris",
        ],
    },
    BuildingBlock {
        kind: BuildingBlockKind::CompositorsShellOptional,
        id: "70-compositors-shell-optional",
        title: "Noctalia Shell & Optional Compositors",
        description: "Noctalia native Wayland shell plus Niri & Hyprland alongside native vapourwc",
        required: false,
        packages: &["noctalia", "niri", "hyprland"],
    },
];

/// Rashin-style machine knowledge dossier (Ryoku 2 standard).
#[derive(Debug, Clone)]
pub struct MachineDossier {
    pub hostname: String,
    pub kernel: String,
    pub distro: String,
    pub uefi: bool,
    pub tpm2: bool,
    pub lockdown: String,
    pub gpu_vendors: Vec<String>,
    pub total_mem_mib: u64,
    pub max_map_count: String,
    pub ntsync_present: bool,
    pub is_arch: bool,
}

#[derive(Debug, Clone)]
pub struct DoctorCheck {
    pub name: &'static str,
    pub ok: bool,
    pub detail: String,
}

fn read_trim(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

pub fn detect_gpu_vendors() -> Vec<String> {
    let mut vendors = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/bus/pci/devices") else {
        return vec!["unknown".into()];
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let class = fs::read_to_string(p.join("class")).unwrap_or_default();
        if !class.trim().starts_with("0x03") {
            continue;
        }
        let vendor = fs::read_to_string(p.join("vendor")).unwrap_or_default();
        let label = match vendor.trim() {
            "0x1002" => "AMD (amdgpu / RADV)",
            "0x10de" => "NVIDIA (nvidia-open / nouveau)",
            "0x8086" => "Intel (xe/i915 / ANV)",
            "0x1af4" => "VirtIO GPU (QEMU/KVM)",
            "0x1234" => "Bochs/QEMU VGA",
            other => other,
        };
        if !vendors.iter().any(|v| v == label) {
            vendors.push(label.to_string());
        }
    }
    if vendors.is_empty() {
        vendors.push("No PCI GPU detected (container/headless)".into());
    }
    vendors
}

fn parse_mem_mib() -> u64 {
    let Ok(raw) = fs::read_to_string("/proc/meminfo") else {
        return 0;
    };
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let kb: u64 = rest
                .split_whitespace()
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            return kb / 1024;
        }
    }
    0
}

pub fn probe_machine() -> MachineDossier {
    let distro = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("PRETTY_NAME="))
                .map(|v| v.trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "Linux".into());
    MachineDossier {
        hostname: read_trim("/proc/sys/kernel/hostname").unwrap_or_else(|| "vapouros".into()),
        kernel: read_trim("/proc/sys/kernel/osrelease").unwrap_or_else(|| "unknown".into()),
        distro,
        uefi: Path::new("/sys/firmware/efi").exists(),
        tpm2: Path::new("/dev/tpmrm0").exists(),
        lockdown: read_trim("/sys/kernel/security/lockdown").unwrap_or_else(|| "none".into()),
        gpu_vendors: detect_gpu_vendors(),
        total_mem_mib: parse_mem_mib(),
        max_map_count: read_trim("/proc/sys/vm/max_map_count").unwrap_or_else(|| "0".into()),
        ntsync_present: Path::new("/dev/ntsync").exists(),
        is_arch: Path::new("/etc/arch-release").exists(),
    }
}

fn cmd_exists(bin: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|dir| dir.join(bin).is_file())
}

pub fn run_doctor(dossier: &MachineDossier) -> Vec<DoctorCheck> {
    let map_ok = dossier.max_map_count.parse::<u64>().unwrap_or(0) >= 1_048_576;
    let has_pipewire = cmd_exists("pipewire");
    let has_snapper = cmd_exists("snapper");
    let has_vapour = cmd_exists("vapour");
    vec![
        DoctorCheck {
            name: "Arch Linux Base",
            ok: dossier.is_arch,
            detail: if dossier.is_arch {
                "/etc/arch-release present".into()
            } else {
                format!("Non-Arch host ({}) — overlay dry-run only", dossier.distro)
            },
        },
        DoctorCheck {
            name: "UEFI Firmware",
            ok: dossier.uefi,
            detail: if dossier.uefi {
                "EFI variables mounted"
            } else {
                "BIOS / container mode"
            }
            .into(),
        },
        DoctorCheck {
            name: "GPU & Vulkan",
            ok: !dossier.gpu_vendors.is_empty(),
            detail: dossier.gpu_vendors.join(", "),
        },
        DoctorCheck {
            name: "Gaming vm.max_map_count",
            ok: map_ok,
            detail: format!("{} (target: 2147483642)", dossier.max_map_count),
        },
        DoctorCheck {
            name: "Kernel /dev/ntsync",
            ok: dossier.ntsync_present,
            detail: if dossier.ntsync_present {
                "available"
            } else {
                "not loaded (modprobe ntsync)"
            }
            .into(),
        },
        DoctorCheck {
            name: "PipeWire Audio",
            ok: has_pipewire,
            detail: if has_pipewire {
                "pipewire installed"
            } else {
                "missing (install 30-audio-net-bt)"
            }
            .into(),
        },
        DoctorCheck {
            name: "Btrfs Snapper",
            ok: has_snapper,
            detail: if has_snapper {
                "snapper ready for rollbacks"
            } else {
                "not installed"
            }
            .into(),
        },
        DoctorCheck {
            name: "VapourOS Blood CLI",
            ok: has_vapour,
            detail: if has_vapour {
                "/usr/bin/vapour present"
            } else {
                "build via PKGBUILD or blood build"
            }
            .into(),
        },
    ]
}

pub fn list_block_disks() -> Vec<String> {
    let out = Command::new("lsblk")
        .args(["-dnpo", "NAME,SIZE,MODEL,TYPE"])
        .output();
    if let Ok(o) = out {
        if o.status.success() {
            let lines: Vec<String> = String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| l.contains("disk"))
                .map(|l| l.trim().to_string())
                .collect();
            if !lines.is_empty() {
                return lines;
            }
        }
    }
    vec!["/dev/nvme0n1 (example — no real block disk visible in sandbox)".into()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn building_blocks_cover_full_arch_stack() {
        let total: usize = BUILDING_BLOCKS.iter().map(|b| b.packages.len()).sum();
        assert!(
            total >= 145,
            "expected >=145 Arch building-block packages, got {total}"
        );
        assert!(BUILDING_BLOCKS
            .iter()
            .any(|b| b.packages.contains(&"pipewire-jack")));
        assert!(BUILDING_BLOCKS
            .iter()
            .any(|b| b.packages.contains(&"snapper")));
        assert!(BUILDING_BLOCKS
            .iter()
            .any(|b| b.packages.contains(&"limine")));
        assert!(BUILDING_BLOCKS
            .iter()
            .any(|b| b.packages.contains(&"noctalia")));
    }

    #[test]
    fn building_blocks_match_pkgs_manifests() {
        let root =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/arch/building-blocks");
        for block in BUILDING_BLOCKS {
            let path = root.join(format!("{}.pkgs", block.id));
            let raw = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("missing manifest {}: {e}", path.display()));
            let disk_pkgs: Vec<&str> = raw
                .lines()
                .map(|l| l.split('#').next().unwrap_or("").trim())
                .filter(|l| !l.is_empty())
                .collect();
            assert_eq!(
                disk_pkgs, block.packages,
                "drift between {}.pkgs and arch.rs BUILDING_BLOCKS",
                block.id
            );
        }
    }

    #[test]
    fn doctor_runs_cleanly() {
        let d = probe_machine();
        let checks = run_doctor(&d);
        assert_eq!(checks.len(), 8);
    }
}
