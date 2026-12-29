# VapourOS

A **100% first-party `anomalyco/blood` `v0.0.25`** desktop OS workspace targeting **Arch Linux (`x86_64`) only**: tiling compositor, native display manager, multi-monitor video wall, HDR/OKLCH renderer, AI semantic scene graph, sandboxed WASM applets, and self-installing Arch bootable USB creator.

## Non-Negotiable Mandate

- **Language:** `anomalyco/blood` `v0.0.25` only (`blood-0.0.25-linux-x86_64.tar.gz` SHA-256 `0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84`).
- **Target OS:** **Arch Linux (`x86_64`) only** (`pacman`, `packaging/arch/PKGBUILD`, `mkinitcpio` UKI, `systemd-boot`). Zero Nix, Debian/Ubuntu, Fedora, macOS, or Windows scaffolding.
- **Zero legacy source:** no `.rs`, `Cargo.toml`, `.c`, `.cpp`, `.h`, `.py`, `.js`, `.ts`, `.qml`, `.glsl`, or `.hlsl` files in first-party source directories.
- **Security:** `allow_ffi: false` on `packages/applets-wasm/`, zero committed `.blood/` caches, and strict quarantine of unaudited Blood crypto (see [docs/substrate-ledger.md](docs/substrate-ledger.md)).

## Quickstart (Arch Linux `x86_64`)

```sh
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood check
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood lint
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test --guard
```

Build the Arch package:

```sh
cd packaging/arch && makepkg -s
```

## Workspace Layout

| Package | Responsibility |
| --- | --- |
| `vapour-policy` | Pure invariants (`tiling`, `display`, `power`, `usb`) |
| `vapour-ipc` | Canonical framed Unix-socket IPC schema (`std.json`) |
| `vapour-layout` | Flat-arena tiling solver (Dwindle, MasterStack, Scrolling, Monocle, Float) |
| `vapour-display` | EDID 1.4 / DisplayID 2.0 auto-res, PPI scaling (`1x`–`4x`), DDC/CI, $M \times N$ matrix, 15s rollback |
| `vapour-wall` | Caliper bezel math $g = \mathrm{round}(b_{\mathrm{mm}} / p_{\mathrm{mm}})$, mullion zones, plate frames |
| `vapour-input` | Native XKB keymap/compose and touch bezel translation |
| `vapour-comp` | Wayland 1.26.0 compositor state, atomic DRM/KMS commit plan, explicit sync, Blackbox headless |
| `vapour-hdr-io` | Native FITS 4.0 (JWST `*i2d.fits`) and OpenEXR header reader |
| `vapour-render` | OKLCH/AgX tone mapping, 4 visual archetypes, motion/SFX cues, 5-state OLED/power governor |
| `vapour-shell` | Bar, dock, `Ctrl+Space` Control Centre, Display Manager popover, lock, Settings |
| `vapour-wasm` | Zero-host-import `wasm32-unknown-unknown` applet and custom-layout host |
| `vapour-ai` | Semantic scene graph, AT-SPI2 projection, MCP 2026-07-28 schema, portal gate |
| `vapour-agent-tools` | Capability-typed tool handlers and deterministic clock tests |
| `vapour-index` | Fuzzy matcher and dynamic README release-table generator |
| `vapour-usb` | Arch `x86_64` bootable USB planner (sysfs, GPT/FAT32 ESP, `BOOTX64.EFI` UKI, Polkit boundary) |
| `applets-wasm` | Sandboxed `wasm32-unknown-unknown` reference widget and custom layout (`allow_ffi: false`) |
