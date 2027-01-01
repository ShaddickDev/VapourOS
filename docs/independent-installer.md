# VapourOS Independent Installer, Arch Building Blocks & Control Centre

VapourOS moves away from a live-to-disk squashfs `rsync` copier toward an **independent Omarchy / Ryoku 2 style installer** paired with **full Arch Linux building blocks**, **VapourOS rice**, and an **Omarchy + Noctalia + Ryoku 2 standard Control Centre**.

## Multi-Language Architecture

| Layer | Language | Components |
|---|---|---|
| **Core OS Control Plane & Compositor** | **Blood** (`v0.0.29`) | `vapour` CLI, `vapourwc` (wlroots 0.20 Wayland compositor), `vapour-desk` (wgpu shell), `vapour-render` (OKLCH/WCAG-AA themes), `vapourised` (gaming provisioner), `vapour-boot`, `vapour-sign`, `vapour-github`, pure `caps: []` planners |
| **Independent Installer & Control Centre** | **Rust** (`rust/`) | `vapour-core`, `vapour-installer` (Omarchy/Ryoku 2 `ratatui` TUI), `vapour-cc` (Omarchy + Noctalia + Ryoku 2 Control Centre) |
| **Rice Manifest & Theme Validator** | **Ship** (`ship-lang.dev`, `ship/vapour-rice/`) | Canonical theme palette & compositor manifest validator (`ship check` / `ship test`) |
| **Native Arch Packaging & Bootstrap** | **Arch / Shell / TOML** | `install.sh`, `packaging/arch/building-blocks/*.pkgs`, `packaging/arch/rice/*`, `PKGBUILD` |

## Independent Installation Paths (No Live-to-Disk `rsync`)

1. **Arch Linux / CachyOS Overlay (Omarchy / Ryoku 2 style):**
   ```sh
   curl -fsSL https://raw.githubusercontent.com/ShaddickDev/VapourOS/main/install.sh | bash
   # Dry-run preview first:
   bash install.sh --dry-run --profile gaming --theme moss --compositor vapourwc
   # Restore previous user configs:
   bash install.sh --uninstall
   ```
   Creates a pre-install Snapper snapshot (if Btrfs/Snapper is present), backs up `~/.config` rice targets to `~/.local/state/vapour/backup-<timestamp>`, installs the selected Arch building blocks, deploys VapourOS rice, and enables system services.

2. **Fresh Disk / Dual-Boot (`pacstrap` + Btrfs + optional LUKS2):**
   Run `vapour-installer` (or `vapour installer --plan --mode disk --profile full`) to partition GPT (2 GiB FAT32 ESP + Btrfs `@`, `@home`, `@snapshots`, `@log`, `@pkg` with `zstd:1`), bootstrap Arch directly from mirrors with `pacstrap`, install `limine` (with snapshot rollback) or `systemd-boot`, and deploy VapourOS rice.

## Arch Building Blocks (`packaging/arch/building-blocks/`)

- `00-base.pkgs` — Arch base, `linux`, full `linux-firmware`, SOF/ALSA firmware, ucode, Btrfs, Snapper, `snap-pac`, `zram-generator`, LUKS, TPM2
- `10-graphics-wayland.pkgs` — Mesa, Intel/AMD/NVIDIA Vulkan ICDs, VA-API, Wayland, `wlroots0.20`, `xorg-xwayland`, `seatd`, `greetd`, `cage`
- `20-portals-security.pkgs` — XDG portals (`wlr`/`gtk`), `polkit-gnome`, `gnome-keyring`, `dbus-broker`, `nftables`, `apparmor`, `sbctl`, `sbsigntools`, `mokutil`
- `30-audio-net-bt.pkgs` — Full PipeWire (`alsa`/`pulse`/`jack`), WirePlumber, BlueZ, NetworkManager, `iwd`, `wireless-regdb`, Avahi
- `40-desktop-rice.pkgs` — `foot`, `fuzzel`, `mako`, `cliphist`, `grim`/`slurp`/`swappy`, `swaylock`/`swayidle`, `thunar`, `yazi`, Qt5/6 & GTK theming, Nerd Fonts & Emoji
- `50-dev-cli.pkgs` — `git`, `gh`, `ripgrep`, `fd`, `fzf`, `bat`, `eza`, `btop`, `fastfetch`, `tmux`, `neovim`, `starship`, `zsh`, `flatpak`
- `60-gaming-optional.pkgs` — Steam, GameMode, MangoHud, Gamescope, `scx-scheds`, Wine, Lutris
- `70-compositors-shell-optional.pkgs` — `noctalia`, `niri`, `hyprland` alongside native `vapourwc`

## Control Centre (`vapour-cc` — Omarchy + Noctalia + Ryoku 2 Standard)

Launch with `vapour-cc` (or `vapour cc`, or `Ctrl+Space`):
- **Omarchy standard:** Live inventory across `pacman`, AUR, `flatpak`, and VapourOS modules with reverse-dependency checks, non-cascading removal preview, and exact component name confirmation (`y`/`yes` is rejected).
- **Noctalia standard:** Live-reloading `~/.config/noctalia/settings.toml` controls (floating bar, auto-hide dock, wallpaper-color sync, OSD, blur lock screen, clipboard history, Reboot-to-UEFI).
- **Ryoku 2 standard:** Zero-config-file rice theme switching (`stardust`, `mosslight`, `lilywater`, `moss`, `starlight`, `lily`, `stormglow`) synced across GTK3/4, Qt, `foot`, `fuzzel`, `mako`, `starship`, Noctalia, and compositors, plus Rashin machine dossier, Snapper rollback view, and `vapour-cc doctor`.
