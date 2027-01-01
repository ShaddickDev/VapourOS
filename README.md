<p align="center">
  <img src="packages/vapour-render/logo-readme-512.png" alt="VapourOS mark: silver-gray layered phoenix wings with blood-red tips" width="128" height="128">
</p>

# VapourOS

**Desktop preview for Arch Linux `x86_64`. Blood is the main language.**

[![Language: Blood](https://img.shields.io/badge/language-Blood-cf1020?style=flat-square)](#languages)
[![Platform: Arch Linux x86_64](https://img.shields.io/badge/platform-Arch%20Linux%20x86__64-1793d1?style=flat-square)](#build)
[![Latest release](https://img.shields.io/github/v/release/ShaddickDev/VapourOS?label=release&style=flat-square)](https://github.com/ShaddickDev/VapourOS/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)

This tree is workspace `2.0.0`. The published download is `2.0.0`. Blood is the main language of the VapourOS programs. Other languages are used where the component uses them. The session compositor is vpr-wc (`/usr/bin/vapourwc`), with `vapour-desk` on top. First use sets the language and opens Grok. Other agents stay optional. Try a VM first. Boot opens the installer. Choose Install VapourOS to disk, or Open the live environment. The installer asks keyboard, locale, timezone, network when needed, user, and password, shows a summary, then asks disk, layout, and optional encryption, and installs after you confirm. After install, tty1 starts the desktop and online setup finishes there. From a live shell, `sudo vapour-install` starts the same installer. There is no shipped `linux-vapour`. Session lock uses Super+L and a PIN. Fortnite has not been run from this tree.

The bar has four faces: Glyphs, Clock, Spaces, and Status. Super+B cycles them. Marks on the strip are shapes. Super+T opens the theme flyout for Cliffs, Tadpole, Ultra deep, Mosslight, Stardust, and Lily Water. Ctrl+Space opens the control center. vpr-wc can start XWayland when an X11 client connects and maps those surfaces. A live X11 session has not been booted from this tree.

## Languages

Blood is the main language of VapourOS programs. Other languages are used where the component uses them. This tree currently ships:

- **Blood** (`anomalyco/blood` `v0.0.29`): VapourOS programs, including the `vapourised` daemon (`/usr/bin/vapourised`), the vpr-wc compositor (`vapour-wc`, `/usr/bin/vapourwc`), and the GUI clients (`vapour-desk`).
- **bash**: live login profiles in `packaging/arch/iso/airootfs/etc/skel/.bash_profile` and `packaging/arch/iso/airootfs/root/.bash_profile`.
- **systemd units**: live services and drop-ins under `packaging/arch/iso/airootfs/`.
- **nftables**: host firewall rules in `packaging/arch/iso/airootfs/etc/nftables.conf`.
- **AppArmor**: the live image enables `apparmor.service`. Kernel command lines include `apparmor` in `lsm=`.
- **polkit XML**: `packaging/arch/polkit/org.vapouros.usb.policy` and `org.vapouros.sign.policy`.
- **boot loader config**: systemd-boot entries under `packaging/arch/iso/efiboot/loader/` and BIOS `packaging/arch/iso/syslinux/syslinux.cfg`.
- **PKGBUILD text**: the Arch package recipe written to `packaging/arch/PKGBUILD` by `blood run vapour_index.main`.

## Download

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

## Activity

<p align="center">
  <img src="docs/commit-heatmap.svg" alt="Commit heatmap for VapourOS main, December 2026" width="400">
</p>

## Look

<p align="center">
  <img src="docs/look/desktop.png" alt="Current session: Clock bar with workspaces 1–5 over the Lily Water plate, glass Control centre open on Home with search and the current rooms" width="880">
</p>

## Links

- [Latest release](https://github.com/ShaddickDev/VapourOS/releases/latest)
- [Progress](docs/progress.md)
- [Scope](SCOPE.md)
- [Desktop design](docs/desktop-design.md)
- [Themes](docs/theme-plan.md)
- [Control](docs/control-plan.md)
- [Boot and EAC](docs/boot-and-eac.md)
- [Install](docs/install.md)
- [Recovery](docs/recovery.md)
- [Security](docs/security-plan.md)
- [GitHub sign-in](docs/github-signin.md)
- [Substrate ledger](docs/substrate-ledger.md)
- [License](LICENSE)
- Source: `git clone https://github.com/ShaddickDev/VapourOS.git`

## Build

Arch Linux `x86_64` only. Tangled CI runs `blood check`, `lint`, `test`, `test --guard`, and README sync.

```sh
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood run vapour_index.main
cd packaging/arch && makepkg -si

vapour media build-local

BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood check
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood lint
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test --guard
```

## License

VapourOS is released under the [MIT License](LICENSE).

<!-- VAPOUR:DYNAMIC:START -->
> Workspace `v2.0.0` · `anomalyco/blood` `v0.0.29` · **54 packages** · **481 `.blood` files** · **34534 lines** · **Blood is the main language of the VapourOS programs; other languages are used where the component uses them**

<!-- VAPOUR:DYNAMIC:END -->
