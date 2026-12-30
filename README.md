<div align="center">

# 🩸 VapourOS

**A 100% Pure `anomalyco/blood` Desktop Operating System for Arch Linux (`x86_64`)**

*Zero Rust · Zero C/C++ · Zero Python · Zero JS/TS · Zero Nix — Pure Blood from Compositor to Bootable USB.*

[![Language: Blood v0.0.25](https://img.shields.io/badge/Blood-v0.0.25-8b0000?style=for-the-badge)](https://github.com/anomalyco/blood)
[![Target: Arch Linux x86_64](https://img.shields.io/badge/Arch%20Linux-x86__64%20Only-1793d1?style=for-the-badge)](#arch-linux-packaging)
[![Sanitizers: Guard + ASan + UBSan](https://img.shields.io/badge/Verified-Guard%20%7C%20ASan%20%7C%20UBSan-2ea043?style=for-the-badge)](#quickstart)
[![Lint: 0 Findings](https://img.shields.io/badge/Blood%20Lint-0%20Findings-6f42c1?style=for-the-badge)](#quickstart)

</div>

---

## ✨ Why VapourOS?

- **Pure Blood Spine (`v0.0.25`):** Every first-party line—Wayland `1.26.0` wire compositor, flat-arena tiling solver, EDID/DDC-CI Display Manager, multi-monitor video wall, OKLCH/AgX renderer, AI semantic bus, WASM sandbox, and UEFI GPT USB creator—is written in checked, capability-typed **`anomalyco/blood` `v0.0.25`**.
- **Legibility Before Spectacle:** Four living visual archetypes (**Stardust**, **Mosslight**, **Lilywater**, **Stormglow**) plus the Blood credit theme **Heartbeat**, enforced by compile-time/runtime OKLCH guardrails, WCAG 2.2 AA contrast ($\ge 4.5:1$ text, $\ge 3.0:1$ UI), $\ge 35\%$ clear-glass dark scrims, and a 5-state OLED governor (`0 Hz` Direct Scanout in fullscreen games).
- **AI-Native, Zero-Trust Containment:** Structured semantic scene graph, AT-SPI2 projection, and MCP `2026-07-28` schema with capability-typed tools (`needs`/`fails`/`provide`), protected-surface redaction, and hard bans on security areas (`encryption`, `luks`, `keys`, `polkit`, `history`).
- **Arch Linux (`x86_64`) Native:** Built exclusively for Arch Linux (`pacman`, `makepkg`, `mkinitcpio` UKI, `systemd-boot`, `polkit`), with an honest [Substrate Ledger](docs/substrate-ledger.md) quarantining unaudited crypto.

---

## 🏗️ Architecture

```text
┌─────────────────────────────────────────────────────────────────────────┐
│  Session              vapour-desk · vapour-session (tile + Wayland plan)│
│  Modules              vapour-stage · vapour-games · vapour-flatpak      │
│                       vapour-apps · vapour-kernel                       │
│  Shell & AI Layer     vapour-shell · vapour-ai · vapour-agent-tools     │
│                       vapour-index · vapour-usb · applets-wasm (WASM)   │
├─────────────────────────────────────────────────────────────────────────┤
│  Visual & HDR Engine  vapour-render (OKLCH/AgX/OLED) · vapour-hdr-io    │
├─────────────────────────────────────────────────────────────────────────┤
│  Compositor Spine     vapour-comp (Wayland 1.26.0) · vapour-layout      │
│                       vapour-display (EDID/DDC-CI) · vapour-wall · ipc  │
├─────────────────────────────────────────────────────────────────────────┤
│  Pure Policy Core     vapour-policy · vapour-boot (commands, LUKS PIN)  │
├─────────────────────────────────────────────────────────────────────────┤
│  Arch Linux x86_64    linux · DRM/KMS · Mesa/Vulkan · PipeWire · Polkit │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Now

Eleven phases are in the tree. The sheet plans. Arch performs. The full list is [`docs/progress.md`](docs/progress.md).

<p align="center">
  <img src="docs/look/tracker.png" alt="11 of 11 phases: Spine, Look, Shell, Contain, Index, Boot, Session, Modules, Install, Sheet, Wish" width="920">
</p>

<details>
<summary>Stardust · Keys</summary>

<img src="docs/look/stardust.png" alt="Stardust session. The control sheet is open on Keys." width="920">

</details>

<details>
<summary>Lilywater · rooms</summary>

<img src="docs/look/lilywater.png" alt="Lilywater session. The sheet lists the eight rooms." width="920">

</details>

<details>
<summary>Boot scene</summary>

<img src="docs/look/boot.png" alt="Stardust boot scene across Firmware, Unlock, Services, and Desktop." width="920">

</details>

These frames use the session colours in `packages/vapour-desk/paint.blood` and the shipped boot scene. The live window still exits 2 until Blood `ui` is built with wgpu-native v29.

---

## 📦 Live Workspace Packages *(Auto-Updated by Pure Blood)*

<!-- VAPOUR:DYNAMIC:START -->
> **Live Workspace Snapshot** — Release `v0.1.0` · `anomalyco/blood` `v0.0.25` · **38 packages** · **227 `.blood` files** · **13245 lines of Pure Blood** · **0 lines of Rust/C/Python/JS**

| Package | Files | Lines | Sandbox | Responsibility |
| :--- | :---: | :---: | :---: | :--- |
| [`vapour-boot`](packages/vapour-boot/package.blood) | 12 | 1346 | `caps: []` | Pure Blood `vapouros-boot` commands: entry order, LUKS2 PIN direct-session, 60B handoff v2, and an EAC gate for keys, measured boot, IOMMU, and BPF |
| [`vapour-cli`](packages/vapour-cli/package.blood) | 3 | 155 | `caps: [Env, Fs, Stdio]` | Compiled native `/usr/bin/vapour` Pure Blood CLI: live Linux EFI/TPM/lockdown probe, themes, and `vapouros-boot` commands |
| [`vapour-kernel`](packages/vapour-kernel/package.blood) | 3 | 194 | `caps: []` | Kernel image contract: `linux-vapour` keeps lockdown, BPF, and IOMMU passthrough off; `linux-cachyos-eac` is recognised. Names the six UKI sections and joins none |
| [`vapour-policy`](packages/vapour-policy/package.blood) | 9 | 500 | `caps: []` | Typed invariants: layout, gaps, bar, border, radius, OLED, power, lid, idle, USB, and scale |
| [`vapour-ipc`](packages/vapour-ipc/package.blood) | 3 | 107 | `caps: []` | Canonical 4-byte LE framed Unix-socket JSON `Envelope`/`Response` + stream peeking |
| [`vapour-layout`](packages/vapour-layout/package.blood) | 4 | 236 | `caps: []` | Flat-arena tiling solver, exclusive zones, tiled edges, mullion snap, Direct Scanout |
| [`vapour-display`](packages/vapour-display/package.blood) | 6 | 356 | `caps: []` | EDID, scale, matrix, seat arrangement, shared clock; boot and installer on every output |
| [`vapour-wall`](packages/vapour-wall/package.blood) | 4 | 124 | `caps: []` | Caliper bezel math, mullion zones, multi-CRTC fan-out, diagonal calibration line, FFV1 plates |
| [`vapour-input`](packages/vapour-input/package.blood) | 6 | 329 | `caps: []` | Linux 24-byte `evdev` decoder, XKB modifiers, and a 16-row session bind table |
| [`vapour-comp`](packages/vapour-comp/package.blood) | 6 | 365 | `caps: []` | Wayland `1.26.0` wire codec, atomic KMS, explicit sync, tiled border inset, and `wp_color_manager_v1` version 3. Names `vapourwc` |
| [`vapour-lang`](packages/vapour-lang/package.blood) | 5 | 436 | `caps: []` | Session card for `vapourwc` and `vapourwm`: Look chrome, one niceness, one `%command%`, Proton plan; starts nothing |
| [`vapour-hdr-io`](packages/vapour-hdr-io/package.blood) | 4 | 146 | `caps: []` | Native FITS 4.0 (JWST `*i2d.fits`) `NAXIS` parser, OpenEXR header, `.cube` 3D LUT validator |
| [`vapour-render`](packages/vapour-render/package.blood) | 15 | 877 | `caps: []` | Four plates and themes, a flare, canopy, ripple, or squall for the voice, cover fit, optional HDR grade, contrast gate |
| [`vapour-stage`](packages/vapour-stage/package.blood) | 11 | 707 | `caps: []` | Boot scene that continues into the desktop, idle screensaver of the plate or a word, loader letter sizes; no Plymouth |
| [`vapour-shell`](packages/vapour-shell/package.blood) | 4 | 152 | `caps: [Fs, Stdio]` | Control Centre, Display Manager telemetry & magnetic canvas, rollback tick, Settings search |
| [`vapour-desk`](packages/vapour-desk/package.blood) | 18 | 1934 | `caps: []` | Session window and control sheet: gaps, bar styles, border, keys, motion, HDR, boot scene, and the image row |
| [`vapour-control`](packages/vapour-control/package.blood) | 7 | 579 | `caps: []` | Eight-room sheet, word-prefix search, and one-origin installer; stages wishes and applies nothing |
| [`vapour-session`](packages/vapour-session/package.blood) | 4 | 258 | `caps: []` | Session manager: kernel, theme, tile, Wayland configure, and one unexecuted host tick; does not own the DRM seat |
| [`vapour-wasm`](packages/vapour-wasm/package.blood) | 8 | 234 | `caps: []` | Zero-host-import wasm check, 16 MiB module room, crash breaker, and the bar clock text |
| [`vapour-ai`](packages/vapour-ai/package.blood) | 7 | 322 | `caps: []` | Scene graph, MCP `2026-07-28`, nine model kinds, optional Odysseus helper with theme sync off |
| [`vapour-games`](packages/vapour-games/package.blood) | 3 | 51 | `caps: []` | Fastest stable game profile: 0 Hz background, explicit-sync tearing, lockdown kept, no sysctl write |
| [`vapour-flatpak`](packages/vapour-flatpak/package.blood) | 3 | 73 | `caps: []` | Flathub-only policy: Wayland and portals, no host or home filesystem; does not call flatpak |
| [`vapour-apps`](packages/vapour-apps/package.blood) | 6 | 371 | `caps: []` | Install planner for Official, AUR, Flathub, and AppImage snapshots; one origin per plan; never executes them |
| [`vapour-agent-tools`](packages/vapour-agent-tools/package.blood) | 5 | 175 | `caps: []` | Tool dispatch plus five session skills that stay inert when no AI is installed |
| [`vapour-index`](packages/vapour-index/package.blood) | 6 | 308 | `caps: [Fs, Stdio]` | Fuzzy matcher, README sync, and the Arch recipe text written for makepkg |
| [`vapour-usb`](packages/vapour-usb/package.blood) | 8 | 369 | `caps: []` | USB creator: Linux and Windows both fetch the Arch ISO, three UKI names, GPT header, Polkit; writes nothing and ships no Windows writer |
| [`vapour-hwmatch`](packages/vapour-hwmatch/package.blood) | 5 | 165 | `caps: []` | Hardware profile choice, x86-64 level, microcode package name, and amd_pstate families; writes nothing |
| [`vapour-install`](packages/vapour-install/package.blood) | 14 | 909 | `caps: []` | Installer questions and answers, an Omarchy carry that keeps home, display arrangement, 32 GiB floor, early paths, and a live image that names mkinitcpio-archiso; writes no disk and does not run mkarchiso |
| [`vapour-fw`](packages/vapour-fw/package.blood) | 3 | 128 | `caps: []` | Firewall open-set: strict, local play, allow and deny; port 22 is limited; does not call nft |
| [`vapour-net`](packages/vapour-net/package.blood) | 3 | 245 | `caps: []` | Encrypted DNS, device names, and a fixed cable; does not call networkd, iwd, or resolved |
| [`vapour-vpn`](packages/vapour-vpn/package.blood) | 3 | 98 | `caps: []` | WireGuard kill switch and hook refusal; file commands never run; stores no keys |
| [`vapour-clip`](packages/vapour-clip/package.blood) | 3 | 151 | `caps: []` | In-memory clipboard gate: secrets refused before they are read; bounds from the shipped settings |
| [`vapour-snap`](packages/vapour-snap/package.blood) | 3 | 148 | `caps: []` | Btrfs steps: keep newest 5, skip the running and the kept, switch and go-back leave a whole @ |
| [`vapour-update`](packages/vapour-update/package.blood) | 5 | 216 | `caps: []` | Update verdict, channel, 10 GiB spare, and a .new boot entry; fetches and signs nothing |
| [`vapour-lock`](packages/vapour-lock/package.blood) | 5 | 208 | `caps: []` | Lockout waits, and a chosen PIN of 4 to 64 beside the six-digit boot prompt |
| [`vapour-shutdown`](packages/vapour-shutdown/package.blood) | 3 | 98 | `caps: []` | Shutdown order: unmount last-first, detach virtual mounts, handoff only on reboot, never kexec |
| [`vapour-daemon`](packages/vapour-daemon/package.blood) | 7 | 129 | `caps: []` | Named parts, vapour verbs, and host unit names; runs no command and starts no unit |
| [`applets-wasm`](packages/applets-wasm/package.blood) | 3 | 46 | `allow_ffi: false` | Sandboxed reference ultrawide layout & battery widget (`allow_ffi: false`) |

<!-- VAPOUR:DYNAMIC:END -->

> Regenerate this table at any time straight from the live Blood source tree:
> ```sh
> BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood run vapour_index.main
> ```

---

## 🎨 Living Themes ([Theme Plan](docs/theme-plan.md))

| Theme | Archetype | Character | Voice-Reactive |
| :--- | :--- | :--- | :---: |
| **Stardust** | Galaxy | Webb Cosmic Cliffs. Speech flares the starlight. | **Flare** |
| **Mosslight** | Organic | A moss forest. Speech lifts the canopy. | **Canopy** |
| **Lilywater** | Monet | Water Lilies, 1906. Speech is a pale ripple. | **Ripple** |
| **Stormglow** | Turner | A real storm. Speech drives the amber horizon. | **Squall** |

*Heartbeat stays out of the picker. It answers with a pulse. Nothing opens a microphone.*

---

## 🚀 Quickstart (Arch Linux `x86_64`)

**Pinned Toolchain:** `blood-0.0.25-linux-x86_64.tar.gz`  
**SHA-256:** `0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84`

```sh
# Typecheck, lint (must be 0 findings), and run all sanitised test suites
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood check
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood lint
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test --guard
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test --asan
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test --ubsan

Tangled runs `check`, `lint`, `test`, `test --guard`, and the README sync. `--asan` and `--ubsan` stay local.

# Dynamically sync README.md from the live release packages
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood run vapour_index.main

# Open the session on the host Wayland display.
# It plans Wayland configures. It does not take the DRM seat.
# Exit 2 means the Blood ui renderer was built without wgpu-native v29.
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood run vapour_desk.main
```

### Arch Linux Packaging

`blood run vapour_index.main` writes `packaging/arch/PKGBUILD` and `packaging/arch/iso/profiledef.sh`. Those names are not in git, so the language bar stays Blood. The live loader boots `linux` and `linux-lts`. The installed preset keeps the three UKIs. The command does not run `makepkg` or `mkarchiso`.

```sh
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood run vapour_index.main
cd packaging/arch && makepkg -s
```

---

## 📚 Authoritative Docs

- [`SCOPE.md`](SCOPE.md) — Core compositor/shell vs. sandboxed `wasm32` applet boundary (`allow_ffi: false`)
- [`docs/security-plan.md`](docs/security-plan.md) — Zero-Trust AI containment, crypto quarantine, USB safety & CI gates
- [`docs/boot-and-eac.md`](docs/boot-and-eac.md) — Pure Blood `vapouros-boot` manager and the 7-fact Easy Anti-Cheat check
- [`docs/substrate-ledger.md`](docs/substrate-ledger.md) — External Arch Linux substrates & crypto quarantine
- [`docs/theme-plan.md`](docs/theme-plan.md) — four themes plus Heartbeat, OKLCH/WCAG 2.2 AA contrast & 5-state OLED governor
- [`docs/decisions.md`](docs/decisions.md) — Architectural Decision Records (ADRs)
- [`docs/progress.md`](docs/progress.md) — Phase 1–11 roadmap & status
- Branch `vapour-build` holds the installable system, `linux-vapour`, and the 15-stage plan. This branch builds neither kernel.
