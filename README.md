# VapourOS

Pure Blood desktop preview for Arch Linux `x86_64`. First-party code is `anomalyco/blood`. The live ISO boots stock Arch `linux` into a Wayland session (`vapourwc` + `vapour-desk`). Try it in a VM first. There is no disk installer, no session lock, and no shipped `linux-vapour`. Fortnite has not been run from this tree.

## Download

<!-- VAPOUR:DOWNLOADS:START -->
Latest published release: [v0.1.1](https://github.com/ShaddickDev/VapourOS/releases/latest).

1. Download [vapouros-0.1.0-x86_64.iso](https://github.com/ShaddickDev/VapourOS/releases/latest/download/vapouros-0.1.0-x86_64.iso) from `v0.1.1` — Arch Linux `x86_64`, BIOS + UEFI, about 903 MiB. The published filename still uses `0.1.0`.
2. Download [SHA256SUMS.txt](https://github.com/ShaddickDev/VapourOS/releases/latest/download/SHA256SUMS.txt) into the same folder and run `sha256sum -c SHA256SUMS.txt --ignore-missing`.
3. Boot the ISO in a VM (UEFI, 2 GiB RAM) or a spare machine. The live image does not install to disk.

```sh
curl -fL -o vapouros-0.1.0-x86_64.iso https://github.com/ShaddickDev/VapourOS/releases/latest/download/vapouros-0.1.0-x86_64.iso
curl -fL -o SHA256SUMS.txt https://github.com/ShaddickDev/VapourOS/releases/latest/download/SHA256SUMS.txt
sha256sum -c SHA256SUMS.txt --ignore-missing
```

Or fetch the ISO with the media tool on any Linux `x86_64` host. It does not install to disk.

```sh
curl -fL -o vapour-media-installer-x86_64 https://github.com/ShaddickDev/VapourOS/releases/latest/download/vapour-media-installer-x86_64
chmod +x vapour-media-installer-x86_64
./vapour-media-installer-x86_64 media download
```

Linux and Windows download the same ISO. This tree ships no Windows USB writer. After boot, flash a stick with `vapour usb flash ISO /dev/sdX --confirm`.

Pinned toolchain: [blood-0.0.28-linux-x86_64.tar.gz](https://github.com/anomalyco/blood/releases/download/v0.0.28/blood-0.0.28-linux-x86_64.tar.gz) · SHA-256 `6722f48ec0407017595c0539682077132385607710f1657e3766884a6483365b`.

<!-- VAPOUR:DOWNLOADS:END -->

## Activity

<p align="center">
  <img src="docs/commit-heatmap.svg" alt="Commit heatmap for VapourOS main, December 2026" width="400">
</p>

## Look

<p align="center">
  <img src="docs/look/stardust.png" alt="Stardust session" width="880">
</p>

## Links

- [Latest release](https://github.com/ShaddickDev/VapourOS/releases/latest)
- [Progress](docs/progress.md)
- [Scope](SCOPE.md)
- [Themes](docs/theme-plan.md)
- [Boot and EAC](docs/boot-and-eac.md)
- [Recovery](docs/recovery.md)
- [Security](docs/security-plan.md)
- [Substrate ledger](docs/substrate-ledger.md)
- Source: `git clone https://github.com/ShaddickDev/VapourOS.git` · [Tangled](https://tangled.org/shaddickdev.tngl.sh/VapourOS)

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

<!-- VAPOUR:DYNAMIC:START -->
> Workspace `v0.1.0` · `anomalyco/blood` `v0.0.28` · **43 packages** · **267 `.blood` files** · **18015 lines** · **0 lines of Rust/C/Python/JS**

<!-- VAPOUR:DYNAMIC:END -->
