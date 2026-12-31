<div align="center">

# 🩸 VapourOS

**A 100% Pure `anomalyco/blood` Desktop OS for Arch Linux (`x86_64`)**

*Zero Rust · Zero C/C++ · Zero Python · Zero JS/TS · Zero Nix.*

[![Blood v0.0.28](https://img.shields.io/badge/Blood-v0.0.28%20pinned-8b0000?style=for-the-badge)](https://github.com/anomalyco/blood/releases/tag/v0.0.28)
[![Arch Linux x86_64](https://img.shields.io/badge/Arch%20Linux-x86__64%20Only-1793d1?style=for-the-badge)](#downloads)
[![check lint test guard](https://img.shields.io/badge/Verified-check%20%7C%20lint%20%7C%20test%20%7C%20guard-2ea043?style=for-the-badge)](#build--verify)
[![Blood Lint: 0](https://img.shields.io/badge/Blood%20Lint-0%20Findings-6f42c1?style=for-the-badge)](#build--verify)

</div>

---

## ⬇️ Downloads

<!-- VAPOUR:DOWNLOADS:START -->
| Artifact | Target | Link / Build | Checksum / Notes |
| :--- | :--- | :--- | :--- |
| **VapourOS ISO media tool** (`vapour-media-installer-x86_64`) | Any Linux `x86_64` | [vapour-media-installer-x86_64](https://github.com/ShaddickDev/VapourOS/releases/latest/download/vapour-media-installer-x86_64) (`chmod +x` · `./vapour-media-installer-x86_64 media download`) | Standalone ELF (`libc.so.6` only) · downloads or builds the live ISO. Does not install to disk |
| **VapourOS Live ISO** (`vapouros-0.1.0-x86_64.iso`) | Arch Linux `x86_64` (BIOS + UEFI) | [vapouros-0.1.0-x86_64.iso](https://github.com/ShaddickDev/VapourOS/releases/latest/download/vapouros-0.1.0-x86_64.iso) | SHA-256 in [SHA256SUMS.txt](https://github.com/ShaddickDev/VapourOS/releases/latest/download/SHA256SUMS.txt). Published `v0.1.0` is still the `main` image |
| **Toolchain** (`v0.0.28`) | Linux `x86_64` | [blood-0.0.28-linux-x86_64.tar.gz](https://github.com/anomalyco/blood/releases/download/v0.0.28/blood-0.0.28-linux-x86_64.tar.gz) · `vapour toolchain update` | SHA-256 `6722f48ec0407017595c0539682077132385607710f1657e3766884a6483365b` |
| **Source Repository** | Git | `git clone https://tangled.org/shaddickdev.tngl.sh/VapourOS` | workspace |
<!-- VAPOUR:DOWNLOADS:END -->

---

## ✨ Highlights

- **Spine:** Wayland `1.26.0` compositor, flat-arena tiling, EDID/DDC-CI Display Manager, multi-monitor video wall, OKLCH/AgX renderer, AI semantic bus, WASM sandbox, `vapouros-boot`, and `/usr/bin/vapour` CLI (`vapour toolchain update` verifies the chosen `anomalyco/blood` tarball with SHA-256; the workspace pin stays `v0.0.28` until that command is run). Linux DRM/KMS, Vulkan, PipeWire, systemd, and pacman stay on Arch.
- **Legibility First:** 4 living themes (**Stardust**, **Mosslight**, **Lilywater**, **Stormglow**) + **Heartbeat**, enforced by WCAG 2.2 AA contrast ($\ge 4.5:1$ text, $\ge 3.0:1$ UI), $\ge 35\%$ scrims, and a 5-state OLED governor (`0 Hz` in fullscreen games).
- **Zero-Trust AI:** Structured scene graph + MCP `2026-07-28` with capability-typed tools (`needs`/`fails`/`provide`), protected-surface redaction, and hard bans on `luks`, `keys`, `polkit`, and `history`.
- **Arch Native:** `pacman`, `makepkg`, `mkinitcpio` UKIs, `systemd-boot`, and `polkit`. Unaudited crypto is quarantined in the [Substrate Ledger](docs/substrate-ledger.md).

---

## 🖼️ Status & Previews

The live BIOS + UEFI ISO (`syslinux` + `systemd-boot`) boots stock Arch `linux` with the native Pure Blood Wayland compositor **`/usr/bin/vapourwc`** (`wlroots-0.20` + `vapour-layout` tiling), `/usr/bin/vapour-desk` (`wgpu-native v29.0.1.1`), and `/usr/bin/vapour`. The live image does not ship `linux-lts`, `linux-vapour`, or `linux-cachyos-eac`, and it does not claim Fortnite/EAC readiness. Session lock, the disk installer, and an own-signed gaming UKI remain unfinished. Published `v0.1.0` downloads still come from `main`. See [`docs/progress.md`](docs/progress.md).

<p align="center">
  <img src="docs/look/tracker.png" alt="VapourOS phase tracker" width="880">
</p>

<details>
<summary>Session & Boot Previews (Stardust · Lilywater · Boot Scene)</summary>

<img src="docs/look/stardust.png" alt="Stardust session with control sheet open on Keys" width="880">
<img src="docs/look/lilywater.png" alt="Lilywater session with eight-room control sheet" width="880">
<img src="docs/look/boot.png" alt="Stardust four-stage boot scene" width="880">

</details>

---

## 🎨 Living Themes ([Theme Plan](docs/theme-plan.md))

| Theme | Archetype | Voice Reaction |
| :--- | :--- | :---: |
| **Stardust** | Galaxy (Webb Cosmic Cliffs) | **Flare** |
| **Mosslight** | Organic (Moss forest) | **Canopy** |
| **Lilywater** | Monet (*Water Lilies*, 1906) | **Ripple** |
| **Stormglow** | Turner (Storm horizon) | **Squall** |

*Heartbeat stays out of the picker and answers with a pulse. Nothing opens a microphone.*

---

## 📦 Workspace Packages *(Auto-Synced by Blood)*

<!-- VAPOUR:DYNAMIC:START -->
> **Live Workspace Snapshot** — Release `v0.1.0` · `anomalyco/blood` `v0.0.28` · **43 packages** · **259 `.blood` files** · **17597 lines** · **0 lines of Rust/C/Python/JS**

<details>
<summary>View all 43 packages</summary>

| Package | Files | Lines | Sandbox | Responsibility |
| :--- | :---: | :---: | :---: | :--- |
| [`vapour-boot`](packages/vapour-boot/package.blood) | 12 | 1354 | `caps: []` | `vapouros-boot` commands: entry order, LUKS2 PIN policy, 60B handoff v2, and an EAC gate for keys, measured boot, IOMMU, and BPF. Plans an installed system; the live ISO does not install it |
| [`vapour-cli`](packages/vapour-cli/package.blood) | 8 | 1103 | `caps: [Env, Fs, Process, Stdio]` | Compiled native `/usr/bin/vapour` CLI: live Linux EFI/TPM/lockdown probe, themes, `media build-local`, `toolchain update`, and `vapouros-boot` commands |
| [`vapour-kernel`](packages/vapour-kernel/package.blood) | 3 | 219 | `caps: []` | Kernel image contract: `linux-vapour` keeps lockdown, BPF, and IOMMU passthrough off; `linux-cachyos-eac` is recognised. Names the six UKI sections and joins none |
| [`vapour-policy`](packages/vapour-policy/package.blood) | 9 | 504 | `caps: []` | Typed invariants: layout, gaps, bar, border, radius, OLED, power, lid, idle, USB, and scale |
| [`vapour-ipc`](packages/vapour-ipc/package.blood) | 3 | 107 | `caps: []` | Canonical 4-byte LE framed Unix-socket JSON `Envelope`/`Response` + stream peeking |
| [`vapour-layout`](packages/vapour-layout/package.blood) | 4 | 236 | `caps: []` | Flat-arena tiling solver, exclusive zones, tiled edges, mullion snap, Direct Scanout |
| [`vapour-display`](packages/vapour-display/package.blood) | 6 | 380 | `caps: []` | EDID, scale, matrix, seat arrangement, shared clock; boot scene and display-arrangement planner on every output |
| [`vapour-wall`](packages/vapour-wall/package.blood) | 4 | 124 | `caps: []` | Caliper bezel math, mullion zones, multi-CRTC fan-out, diagonal calibration line, FFV1 plates |
| [`vapour-input`](packages/vapour-input/package.blood) | 6 | 330 | `caps: []` | Linux 24-byte `evdev` decoder, XKB modifiers, and a 16-row session bind table |
| [`vapour-comp`](packages/vapour-comp/package.blood) | 6 | 366 | `caps: []` | Wayland `1.26.0` wire codec, atomic KMS, explicit sync, tiled border inset, and `wp_color_manager_v1` version 3. Names `vapourwc` |
| [`vapour-wc`](packages/vapour-wc/package.blood) | 6 | 1400 | `caps: [Env, Process, Stdio] + FFI` | Native Pure Blood Wayland compositor & tiling WM (`/usr/bin/vapourwc`): `wlroots-0.20`, pointer/cursor, popups, clipboard, `vapour-layout` tiling |
| [`vapour-lang`](packages/vapour-lang/package.blood) | 5 | 437 | `caps: []` | Session card for `vapourwc` and `vapourwm`: Look chrome, one niceness, one `%command%`, Proton plan; starts nothing |
| [`vapour-hdr-io`](packages/vapour-hdr-io/package.blood) | 4 | 175 | `caps: []` | Native FITS 4.0 (JWST `*i2d.fits`) `NAXIS` parser, OpenEXR header, `.cube` 3D LUT validator |
| [`vapour-render`](packages/vapour-render/package.blood) | 17 | 970 | `caps: []` | Four plates and themes, a flare, canopy, ripple, or squall for the voice, cover fit, optional HDR grade, contrast gate |
| [`vapour-stage`](packages/vapour-stage/package.blood) | 11 | 709 | `caps: []` | Boot scene that continues into the desktop, idle screensaver of the plate or a word, loader letter sizes; no Plymouth |
| [`vapour-shell`](packages/vapour-shell/package.blood) | 4 | 172 | `caps: []` | Control Centre, Display Manager telemetry & magnetic canvas, rollback tick, Settings search |
| [`vapour-desk`](packages/vapour-desk/package.blood) | 18 | 1970 | `caps: []` | Session window and control sheet: gaps, bar styles, border, keys, motion, HDR, boot scene, and the image row |
| [`vapour-control`](packages/vapour-control/package.blood) | 9 | 669 | `caps: []` | Eight-room sheet, word-prefix search, and one-origin package plan; stages wishes and applies nothing |
| [`vapour-session`](packages/vapour-session/package.blood) | 4 | 258 | `caps: []` | Session manager: kernel, theme, tile, Wayland configure, and one unexecuted host tick; does not own the DRM seat |
| [`vapour-wasm`](packages/vapour-wasm/package.blood) | 8 | 246 | `caps: []` | Zero-host-import wasm check, 16 MiB module room, crash breaker, and the bar clock text |
| [`vapour-ai`](packages/vapour-ai/package.blood) | 7 | 338 | `caps: []` | Scene graph, MCP `2026-07-28`, nine model kinds, optional Odysseus helper with theme sync off |
| [`vapour-games`](packages/vapour-games/package.blood) | 5 | 139 | `caps: []` | Fastest stable game profile: 0 Hz background, explicit-sync tearing, lockdown kept, no sysctl write |
| [`vapour-flatpak`](packages/vapour-flatpak/package.blood) | 3 | 73 | `caps: []` | Flathub-only policy: Wayland and portals, no host or home filesystem; does not call flatpak |
| [`vapour-apps`](packages/vapour-apps/package.blood) | 6 | 384 | `caps: []` | Install planner for Official, AUR, Flathub, and AppImage snapshots; one origin per plan; never executes them |
| [`vapour-agent-tools`](packages/vapour-agent-tools/package.blood) | 5 | 178 | `caps: []` | Tool dispatch plus five session skills that stay inert when no AI is installed |
| [`vapour-index`](packages/vapour-index/package.blood) | 6 | 438 | `caps: [Fs, Stdio]` | Fuzzy matcher, README sync, and the Arch recipe text written for makepkg |
| [`vapour-usb`](packages/vapour-usb/package.blood) | 8 | 437 | `caps: []` | USB creator: Linux and Windows both fetch the Arch ISO, optional local build plan, three UKI names, GPT header, Polkit |
| [`vapour-hwmatch`](packages/vapour-hwmatch/package.blood) | 5 | 169 | `caps: []` | Hardware profile choice, x86-64 level, microcode package name, and amd_pstate families; writes nothing |
| [`vapour-install`](packages/vapour-install/package.blood) | 14 | 957 | `caps: []` | Installer questions and answers, an Omarchy carry that keeps home, display arrangement, 32 GiB floor, early paths, and a live image that names mkinitcpio-archiso; writes no disk and does not run mkarchiso |
| [`vapour-fw`](packages/vapour-fw/package.blood) | 3 | 128 | `caps: []` | Firewall open-set: strict, local play, allow and deny; port 22 is limited; does not call nft |
| [`vapour-net`](packages/vapour-net/package.blood) | 3 | 249 | `caps: []` | Encrypted DNS, device names, and a fixed cable; does not call networkd, iwd, or resolved |
| [`vapour-vpn`](packages/vapour-vpn/package.blood) | 3 | 105 | `caps: []` | WireGuard kill switch and hook refusal; file commands never run; stores no keys |
| [`vapour-clip`](packages/vapour-clip/package.blood) | 3 | 156 | `caps: []` | In-memory clipboard gate: secrets refused before they are read; bounds from the shipped settings |
| [`vapour-snap`](packages/vapour-snap/package.blood) | 3 | 148 | `caps: []` | Btrfs steps: keep newest 5, skip the running and the kept, switch and go-back leave a whole @ |
| [`vapour-update`](packages/vapour-update/package.blood) | 5 | 233 | `caps: []` | Update verdict, channel, 10 GiB spare, and a .new boot entry; fetches and signs nothing |
| [`vapour-lock`](packages/vapour-lock/package.blood) | 5 | 208 | `caps: []` | Lockout waits, and a chosen PIN of 4 to 64 beside the six-digit boot prompt |
| [`vapour-shutdown`](packages/vapour-shutdown/package.blood) | 3 | 98 | `caps: []` | Shutdown order: unmount last-first, detach virtual mounts, handoff only on reboot, never kexec |
| [`vapour-daemon`](packages/vapour-daemon/package.blood) | 7 | 129 | `caps: []` | Named parts, vapour verbs, and host unit names; runs no command and starts no unit |
| [`vapourised`](packages/vapourised/package.blood) | 4 | 492 | `caps: [Env, Fs, Process, Stdio]` | Compiled native `/usr/bin/vapourised` online provisioning & system update daemon: waits for internet, enables `[multilib]`, auto-detects GPUs, installs Steam/Proton/Wine gaming packages and desktop extras. Does not install linux-vapour or linux-cachyos-eac. Fortnite has not been run |
| [`vapour-usb-helper`](packages/vapour-usb-helper/package.blood) | 3 | 190 | `caps: [Env, Fs, Process, Stdio]` | Polkit USB flash helper (`/usr/bin/vapour-usb-helper`): validates a removable target, then asks Arch `dd` to write the ISO |
| [`vapour-sign`](packages/vapour-sign/package.blood) | 3 | 169 | `caps: []` | Owner shim/MOK plan for a linux-vapour UKI the operator must build: key paths, EAC refusals, and the signing steps; generates no key and computes no signature. This tree does not compile linux-vapour |
| [`vapour-sign-helper`](packages/vapour-sign-helper/package.blood) | 5 | 402 | `caps: [Env, Fs, Process, Stdio]` | Polkit owner-key helper (`/usr/bin/vapour-sign-helper`): generates the MOK with OpenSSL, signs with sbsign/sign-file, and queues enrollment with mokutil |
| [`applets-wasm`](packages/applets-wasm/package.blood) | 3 | 48 | `allow_ffi: false` | Sandboxed reference ultrawide layout & battery widget (`allow_ffi: false`) |

</details>

<!-- VAPOUR:DYNAMIC:END -->

---

## 🚀 Install, Build & Verify

> **Preview status:** Test in a VM (UEFI + 2 GiB RAM) or spare machine first. The live ISO boots Arch `linux`. This tree does not write a `linux-lts` fallback UKI. Online provisioning can install the `linux-lts` package. There is no disk installer on the live image. The tracker image is a preview drawing.

```sh
# 1. Install on an existing Arch Linux system (adds /usr/bin/vapour, /usr/bin/vapour-desk & Wayland session)
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood run vapour_index.main
cd packaging/arch && makepkg -si

# 2. Or build a complete bootable Arch UEFI ISO locally (auto-uses Docker/Podman if no mkarchiso)
vapour media build-local

# 3. Check the pinned anomalyco/blood toolchain, or update it only through the SHA-256 path
vapour toolchain status
vapour toolchain update

# 4. Verify workspace (Tangled CI runs check, lint, test, test --guard, and README sync)
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood check
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood lint
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test --guard
```

---

## 📚 Docs

[`SCOPE.md`](SCOPE.md) · [`recovery.md`](docs/recovery.md) · [`security-plan.md`](docs/security-plan.md) · [`boot-and-eac.md`](docs/boot-and-eac.md) · [`own-key-signing.md`](docs/own-key-signing.md) · [`substrate-ledger.md`](docs/substrate-ledger.md) · [`theme-plan.md`](docs/theme-plan.md) · [`decisions.md`](docs/decisions.md) · [`progress.md`](docs/progress.md)
