<p align="center">
  <img src="packages/vapour-render/logo-readme-512.png" alt="VapourOS mark: silver-gray layered phoenix wings with blood-red tips" width="120" height="120">
</p>

<h1 align="center">VapourOS</h1>

<p align="center">
  <strong>Opinionated Arch Linux <code>x86_64</code> desktop &amp; independent installer — built with Blood, Rust, and Ship.</strong>
</p>

<p align="center">
  <a href="#architecture"><img src="https://img.shields.io/badge/Blood-v0.0.29-cf1020?style=flat-square" alt="Blood"></a>
  <a href="#architecture"><img src="https://img.shields.io/badge/Rust-TUI%20Installer%20%26%20CC-e46c2a?style=flat-square" alt="Rust"></a>
  <a href="#architecture"><img src="https://img.shields.io/badge/Ship-Rice%20Engine-3b82f6?style=flat-square" alt="Ship"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Arch%20Linux-x86__64-1793d1?style=flat-square" alt="Arch Linux"></a>
  <a href="https://github.com/ShaddickDev/VapourOS/releases/latest"><img src="https://img.shields.io/github/v/release/ShaddickDev/VapourOS?label=release&style=flat-square" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2ea043?style=flat-square" alt="MIT License"></a>
</p>

<p align="center">
  <img src="docs/look/desktop.png" alt="VapourOS Lily Water desktop session with top bar and glass Control Centre" width="880">
</p>

---

## Install

Install directly onto any existing **Arch Linux / CachyOS** machine (Omarchy / Ryoku 2 overlay — no live-to-disk `rsync` required) with automatic Snapper pre-snapshot and config backup:

```sh
curl -fsSL https://raw.githubusercontent.com/ShaddickDev/VapourOS/main/install.sh | bash
```

Preview first, pick a profile/theme, or roll back user configs anytime:

```sh
bash install.sh --dry-run --profile gaming --theme moss --compositor vapourwc
bash install.sh --uninstall
```

Or run the standalone interactive TUI installer (`vapour-installer`) for **Arch Overlay**, **Fresh Disk (`pacstrap` + Btrfs + LUKS2 + Limine)**, or **Dual-Boot Alongside**:

```sh
vapour installer --plan --mode disk --profile full --theme stardust
```

---

## Highlights

- **Independent Installer (`vapour-installer`):** Omarchy / Ryoku 2 style `ratatui` TUI with live VapourOS theme preview, `pacstrap` + Btrfs (`@`, `@home`, `@snapshots`, `@log`, `@pkg`), optional LUKS2, and Limine / `systemd-boot`.
- **150 Verified Arch Building Blocks (`packaging/arch/building-blocks/`):** Live-verified against Arch `core`/`extra`/`multilib` — full firmware, AMD/Intel/NVIDIA Vulkan, PipeWire (ALSA/Pulse/JACK), BlueZ, NetworkManager + `iwd`, XDG portals, `nftables`, AppArmor, Btrfs Snapper, Wayland tools, and optional Gaming + Noctalia/Niri/Hyprland.
- **Control Centre (`vapour-cc` · `Ctrl+Space`):** Built to the **Omarchy + Noctalia + Ryoku 2** standard — live `pacman`/AUR/Flatpak inventory with exact-name removal guardrails, live-saved Noctalia Shell TOML toggles, zero-config-file VapourOS rice syncing, Rashin machine dossier, Snapper rollbacks, and `vapour doctor`.
- **VapourOS Rice & Compositor:** Native Blood Wayland compositor (`vapourwc` on `wlroots-0.20` with on-demand XWayland), `vapour-desk`, four bar faces (`Super+B`), and synced themes (**Stardust, Mosslight, Lily Water, Moss, Starlight, Lily, Stormglow**) across `foot`, GTK3/4, Qt, `fuzzel`, `mako`, `starship`, Noctalia, and Hyprland/Niri.

---

## Architecture

| Layer | Language | Role |
|---|---|---|
| **Core OS & Compositor** | **Blood** (`v0.0.29`) | `vapour` CLI, `vapourwc` compositor, `vapour-desk`, `vapour-render`, `vapourised`, `vapouros-boot`, `vapour-sign`, `vapour-github`, pure `caps: []` planners |
| **Installer & Control Centre** | **Rust** (`rust/`) | `vapour-core`, `vapour-installer` (Omarchy/Ryoku 2 TUI), `vapour-cc` (Omarchy/Noctalia/Ryoku 2 Control Centre) |
| **Rice Manifest Engine** | **Ship** (`ship/vapour-rice/`) | Canonical VapourOS palette & compositor validator |
| **Arch Packaging & Config** | **Arch / Shell / TOML** | `install.sh`, `packaging/arch/building-blocks/*.pkgs`, `packaging/arch/rice/*`, `PKGBUILD`, systemd, `nftables`, AppArmor, polkit |

---

## Release ISO

<!-- VAPOUR:DOWNLOADS:START -->
Latest published release: [v2.0.0](https://github.com/ShaddickDev/VapourOS/releases/tag/v2.0.0).

This tree is workspace `v2.0.0`. The download below is the published `v2.0.0` ISO.

1. Download [vapouros-2.0.0-x86_64.iso](https://github.com/ShaddickDev/VapourOS/releases/download/v2.0.0/vapouros-2.0.0-x86_64.iso) — Arch Linux `x86_64`, BIOS + UEFI, 1036025856 bytes (about 988 MiB).
2. Download [SHA256SUMS.txt](https://github.com/ShaddickDev/VapourOS/releases/download/v2.0.0/SHA256SUMS.txt) into the same folder and run `sha256sum -c SHA256SUMS.txt --ignore-missing`.
3. Confirm SHA-256 `3d23b947236d993a833d5dde1f1107b3c00b341c5fdc47f67e71d6e46583cbcf`.
4. Boot the ISO in a VM (UEFI, 2 GiB RAM, 32 GiB disk) or a spare machine. Boot opens the installer. Choose Install VapourOS to disk, or Open the live environment. The installer asks keyboard, locale, timezone, network when needed, user, and password, then shows a summary. A whole-disk wipe happens only after you confirm the disk and type WIPE. A free-space install keeps existing partitions and needs INSTALL. After install, tty1 starts the desktop and online setup finishes there.

```sh
curl -fL -o vapouros-2.0.0-x86_64.iso https://github.com/ShaddickDev/VapourOS/releases/download/v2.0.0/vapouros-2.0.0-x86_64.iso
curl -fL -o SHA256SUMS.txt https://github.com/ShaddickDev/VapourOS/releases/download/v2.0.0/SHA256SUMS.txt
sha256sum -c SHA256SUMS.txt --ignore-missing
```

SHA-256: `3d23b947236d993a833d5dde1f1107b3c00b341c5fdc47f67e71d6e46583cbcf`

Linux and Windows download the same ISO. This tree ships no Windows USB writer. After boot, flash a stick with `vapour usb flash ISO /dev/sdX --confirm`.

Pinned toolchain: [blood-0.0.29-linux-x86_64.tar.gz](https://github.com/anomalyco/blood/releases/download/v0.0.29/blood-0.0.29-linux-x86_64.tar.gz) · SHA-256 `9b79537d6096747979ea1d63d92a14aacd4a041ab8e1b4c6e8e74329ab421083`.

<!-- VAPOUR:DOWNLOADS:END -->

---

## Build & Verify

```sh
# Blood workspace (Arch Linux x86_64)
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood check && blood lint && blood test && blood test --guard
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood run vapour_index.main

# Rust installer & Control Centre
cargo test --manifest-path rust/Cargo.toml --workspace
cargo build --manifest-path rust/Cargo.toml --release

# Ship rice engine (Arch Linux / glibc 2.44+)
cd ship/vapour-rice && ship check apps/vapour-rice -t @live && ship test apps/vapour-rice -t @live --mode=interpreted
```

## Docs & Activity

[Independent Installer](docs/independent-installer.md) · [Progress](docs/progress.md) · [Scope](SCOPE.md) · [Themes](docs/theme-plan.md) · [Control](docs/control-plan.md) · [Boot & EAC](docs/boot-and-eac.md) · [Recovery](docs/recovery.md) · [Security](docs/security-plan.md) · [MIT License](LICENSE)

<p align="center">
  <img src="docs/commit-heatmap.svg" alt="Commit heatmap for VapourOS main" width="380">
</p>

<!-- VAPOUR:DYNAMIC:START -->
> Workspace `v2.0.0` · `anomalyco/blood` `v0.0.29` · **54 packages** · **482 `.blood` files** · **34631 lines** · **Blood is the main language of the VapourOS programs; other languages are used where the component uses them**

<!-- VAPOUR:DYNAMIC:END -->
