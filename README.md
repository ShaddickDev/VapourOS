<p align="center">
  <img src="packages/vapour-render/logo-512.png" alt="VapourOS mark: three vapour columns rising from an amber well into a red-edged star" width="96" height="96">
</p>

# VapourOS

**Pure Blood desktop preview for Arch Linux `x86_64`.**

[![Language: Blood](https://img.shields.io/badge/language-Blood-cf1020?style=flat-square)](#languages)
[![Platform: Arch Linux x86_64](https://img.shields.io/badge/platform-Arch%20Linux%20x86__64-1793d1?style=flat-square)](#build)
[![Latest release](https://img.shields.io/github/v/release/ShaddickDev/VapourOS?label=release&style=flat-square)](https://github.com/ShaddickDev/VapourOS/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)

First-party code is `anomalyco/blood`. The live ISO boots stock Arch `linux` into a Wayland session (`vapourwc` + `vapour-desk`). First use sets the language and opens Grok. Other agents stay optional. Try it in a VM first. There is no disk installer and no shipped `linux-vapour`. Session lock uses a PIN. Fortnite has not been run from this tree.

## Languages

- **Blood** (`anomalyco/blood` `v0.0.29`): the language this project is written in. First-party source is Blood, including the `vapourised` daemon (`/usr/bin/vapourised`), the vpr-wc compositor (`vapour-wc`, `/usr/bin/vapourwc`), and the GUI clients (`vapour-desk`).

## Download

<!-- VAPOUR:DOWNLOADS:START -->
Latest published release: [v0.1.2](https://github.com/ShaddickDev/VapourOS/releases/latest).

1. Download [vapouros-0.1.2-x86_64.iso](https://github.com/ShaddickDev/VapourOS/releases/latest/download/vapouros-0.1.2-x86_64.iso) — Arch Linux `x86_64`, BIOS + UEFI, about 903 MiB.
2. Download [SHA256SUMS.txt](https://github.com/ShaddickDev/VapourOS/releases/latest/download/SHA256SUMS.txt) into the same folder and run `sha256sum -c SHA256SUMS.txt --ignore-missing`.
3. Boot the ISO in a VM (UEFI, 2 GiB RAM) or a spare machine. The live image does not install to disk.

```sh
curl -fL -o vapouros-0.1.2-x86_64.iso https://github.com/ShaddickDev/VapourOS/releases/latest/download/vapouros-0.1.2-x86_64.iso
curl -fL -o SHA256SUMS.txt https://github.com/ShaddickDev/VapourOS/releases/latest/download/SHA256SUMS.txt
sha256sum -c SHA256SUMS.txt --ignore-missing
```

Linux and Windows download the same ISO. This tree ships no Windows USB writer. After boot, flash a stick with `vapour usb flash ISO /dev/sdX --confirm`.

Pinned toolchain: [blood-0.0.29-linux-x86_64.tar.gz](https://github.com/anomalyco/blood/releases/download/v0.0.29/blood-0.0.29-linux-x86_64.tar.gz) · SHA-256 `9b79537d6096747979ea1d63d92a14aacd4a041ab8e1b4c6e8e74329ab421083`.

<!-- VAPOUR:DOWNLOADS:END -->

## Activity

<p align="center">
  <img src="docs/commit-heatmap.svg" alt="Commit heatmap for VapourOS main, December 2026" width="400">
</p>

## Look

<p align="center">
  <img src="docs/look/stardust.png" alt="NASA sky session (refresh with a mosslight capture when available)" width="880">
</p>

## Links

- [Latest release](https://github.com/ShaddickDev/VapourOS/releases/latest)
- [Progress](docs/progress.md)
- [Scope](SCOPE.md)
- [Themes](docs/theme-plan.md)
- [Boot and EAC](docs/boot-and-eac.md)
- [Recovery](docs/recovery.md)
- [Security](docs/security-plan.md)
- [GitHub sign-in](docs/github-signin.md)
- [Substrate ledger](docs/substrate-ledger.md)
- [License](LICENSE)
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

## License

VapourOS is released under the [MIT License](LICENSE).

<!-- VAPOUR:DYNAMIC:START -->
> Workspace `v0.1.2` · `anomalyco/blood` `v0.0.29` · **52 packages** · **421 `.blood` files** · **30284 lines** · **0 lines of Rust/C/Python/JS**

<!-- VAPOUR:DYNAMIC:END -->
