<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="packages/vapour-render/logo-wordmark-512.png">
    <source media="(prefers-color-scheme: light)" srcset="packages/vapour-render/logo-wordmark-light-512.png">
    <img src="packages/vapour-render/logo-wordmark-512.png" alt="VapourOS logo: vpr-phoenix Ship-Rust-Blood mark above the VapourOS wordmark" width="320">
  </picture>
</p>

<h3 align="center">Arch Linux <code>x86_64</code> desktop, native Wayland stack &amp; one-command installer.</h3>

<p align="center">
  <a href="#architecture"><img src="https://img.shields.io/badge/Blood-90.3%25%20(486%20files)-cf1020?style=flat-square" alt="Blood 90.3%"></a>
  &nbsp;
  <a href="apps/"><img src="https://img.shields.io/badge/Rust-8.7%25-dea584?style=flat-square&logo=rust&logoColor=white" alt="Rust"></a>
  &nbsp;
  <a href="ship/vapour-rice/"><img src="https://img.shields.io/badge/Ship-vapour--rice-58a6ff?style=flat-square" alt="Ship"></a>
</p>

<p align="center">
  <a href="#themes"><img src="https://img.shields.io/badge/Themes-8%20Native-61afef?style=flat-square" alt="8 Native Themes"></a>
  &nbsp;
  <a href="#install"><img src="https://img.shields.io/badge/Arch%20Linux-x86__64-1793d1?style=flat-square" alt="Arch Linux"></a>
  &nbsp;
  <a href="https://github.com/ShaddickDev/VapourOS/releases/latest"><img src="https://img.shields.io/github/v/release/ShaddickDev/VapourOS?label=release&style=flat-square" alt="Latest release"></a>
  &nbsp;
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2ea043?style=flat-square" alt="MIT License"></a>
</p>

<br>

<p align="center">
  <img src="docs/look/desktop.png" alt="VapourOS desktop session preview" width="880">
</p>

---

<details id="install" open>
<summary><strong>Install, Media Creator &amp; First Boot</strong> — USB writer, Arch overlay, hero installer, <code>vprboot</code> &amp; welcome tour</summary>

<br>

Create a verified USB stick from **Linux or Windows** with one command (`vpr-media` detects removable drives, downloads & SHA-256 verifies the ISO, and writes safely):

```sh
vpr-media                                 # guided Linux & Windows USB creator
```

Or install directly onto an existing **Arch Linux / CachyOS** machine with automatic Snapper pre-snapshot, config backup, and HTTPS region detection:

```sh
curl -fsSL https://raw.githubusercontent.com/ShaddickDev/VapourOS/main/install.sh | bash
bash install.sh --uninstall               # roll back user configs anytime
```

Launch the **VapourOS Installer** (`vapour-installer`) for **Arch Overlay**, **Fresh Disk**, or **Dual-Boot Alongside**:

```sh
vapour installer --plan --auto-region --mode disk --profile full --theme stardust
```

<p align="center">
  <img src="docs/look/installer.png" alt="VapourOS Hero Installer" width="100%">
</p>

**Vapour-Boot (`vprboot`)** transitions continuously from the theme plate through a single-pass, non-looping Plymouth reveal directly onto the exact desktop background (`plymouth quit --retain-splash`):

<p align="center">
  <img src="docs/look/boot.png" alt="Vapour-Boot continuous cinematic handoff" width="100%">
</p>

Followed by the optional **Welcome to VapourOS** (`vapour-welcome`) hero app covering dual **`run0` + `sudo`** permissions and optional AI setup:

<p align="center">
  <img src="docs/look/welcome.png" alt="Welcome to VapourOS — run0, sudo & AI Setup" width="100%">
</p>

</details>

---

<details id="themes">
<summary><strong>Themes, Wallpaper Flyout &amp; Omarchy AI Import</strong> — 8 native Live &amp; Still themes</summary>

<br>

<p align="center">
  <img src="docs/look/theme-flyout.png" alt="VapourOS Theme & Wallpaper Flyout Picker with vpr-phoenix" width="100%">
</p>

All **8 native themes** ship high-contrast palettes, tailored 16-color ANSI sets, and paired **Still** plates + low-overhead **Live** presets (`pause_on_fullscreen = true` drops rendering to `0 Hz` during games and fullscreen video). Applying any theme syncs **11 desktop targets** (`vapour/theme`, `wallpaper.toml`, `foot`, `gtk-3.0`, `gtk-4.0`, `kdeglobals`, `fuzzel`, `mako`, `starship`, `hypr`, `niri`) plus Noctalia `settings.toml` (and `vapour/bar.toml`, `waybar/`, and `cava/` for Dionysus).

| Theme | Mode | Background | Accent | Alt Accent | Still Plate | Live Preset | Rate |
|---|---|---|---|---|---|---|---|
| **Stardust** | Dark | `#0b0d14` | `#e2b46b` | `#8aa6f8` | `stardust.jpg` | `nebula-drift` | 24 Hz |
| **Mosslight** | Dark | `#0c1411` | `#9ad489` | `#d6c57a` | `mosslight.jpg` | `canopy-sway` | 20 Hz |
| **Lily Water** | Dark | `#0a1418` | `#69c9c4` | `#8fb6e8` | `lilywater.jpg` | `pond-ripple` | 24 Hz |
| **Moss** | Dark | `#0d1610` | `#6ed894` | `#b8d87e` | `moss.jpg` | `fern-breathe` | 18 Hz |
| **Starlight** | Dark | `#120f20` | `#b79aff` | `#f0a6d4` | `starlight.jpg` | `star-parallax` | 24 Hz |
| **Lily** | Light | `#f2f6f4` | `#2d7360` | `#4a7c9b` | `lily.jpg` | `petal-shimmer` | 15 Hz |
| **Stormglow** | Dark | `#0f1218` | `#f0a943` | `#6ea8e5` | `stormglow.jpg` | `storm-squall` | 30 Hz |
| **Dionysus** | Dark | `#282c34` | `#61afef` | `#56b6c2` | `dionysus.jpg` | `nord-pulse` | 24 Hz |

```sh
vapour-cc apply-theme lilywater                            # sync all 11 rice targets + Noctalia
vapour-cc apply-theme dionysus                             # apply native Dionysus palette, bar.toml, Waybar & Cava
vapour-cc import-omarchy owner/omarchy-theme --agent auto  # import any Omarchy theme via AI agent
vapour-cc list-themes                                      # list built-in & imported Omarchy themes
vapour-cc wallpaper live                                   # switch to low-overhead live mode (or: still)
```

</details>

---

<details id="control">
<summary><strong>Control Centre (<code>vapour-cc</code>)</strong> — flat searchable settings across 10 sections</summary>

<br>

Launch **VapourOS Settings** with `vapour-cc`, **`Ctrl+Space`**, or the **desktop right-click menu** (press **`/`** to search live across every section):

1. **System** — computer summary, active theme, desktop, bar, AI mode & package count
2. **Appearance** — **8 native themes** (Live/Still), corners (`Sharp`/`Crisp`/`Soft`), **6 Nerd Fonts + Noto Color Emoji**, right-click menu
3. **Bar & Dock** — bar edge (`top|bottom|left|right`), style (`Docked`/`Full width`/`Floating`), auto-hide, bottom dock, 24h clock, OSD, lock blur & clipboard history
4. **Effects** — `vapourwc` layout (`dwindle`/`master`/`scrolling`), blur, shadows, inactive dim, animations, gaps & adaptive sync (VRR)
5. **Display & Sound** — compositor switcher, Night Light, 15 s display rollback, PipeWire, Wi-Fi 5 GHz & BlueZ
6. **Input** — pointer feel (`flat`/`adaptive`), natural scroll, tap-to-click & key repeat rate
7. **Apps** — package inventory with protected-component guardrails
8. **Safety & Backups** — Btrfs snapshots, separate `@home`, boot rollback, `nftables`, AppArmor & separate admin tools (`vapour-installer`, `vprboot`)
9. **Gaming** — Vulkan, `vm.max_map_count`, `/dev/ntsync` & `vapourised` gaming setup
10. **AI Setup** — auto-setup **Local** (`Ollama`, `llama.cpp`, `LM Studio`, **Odysseus** + **Ajax** 9B with `confirm`/`sandbox`/`direct` exec) and **Cloud/Sub** (`Grok`, `OpenAI`, `Anthropic`, `Gemini`, `OpenRouter`)

```sh
vapour-cc                                                        # open VapourOS Settings
vapour-cc geometry --radius 0 --edge top --bar-style flush       # sharp corners & full-width bar
vapour-cc wc-sync                                                # sync vapourwc + geometry + Noctalia
vapour-cc ai --mode local --odysseus --ajax --exec confirm       # wire Odysseus + Ajax + code exec
vapour-cc auto-region                                            # HTTPS locale, timezone & keymap
```

</details>

---

<details id="native-tools">
<summary><strong>Native Tools, <code>vpr</code> &amp; Chrome Extension</strong> — dual <code>run0</code> + <code>sudo</code>, LUKS keyrings &amp; MV3 ad blocker</summary>

<br>

- **`vpr` (native `yay` replacement + universal shell):**
  - `vpr -S <pkg>`, `vpr -Syu` / `vpr update`, `vpr -R <pkg>`, `vpr -Ss <query>`, `vpr -Qi <pkg>`
  - Dual **`run0` + `sudo`** support (`VPR_PRIVILEGE=run0|sudo|auto`; both installed and active side-by-side via `packaging/arch/sudoers.d/10-vapour-wheel` + `50-vpr-luks.rules`)
  - `vpr menu` (universal `Super+Space` palette), `vpr keys` (universal `Super+K` cheat sheet), `vpr keyring`
- **`vpr-utils` (multi-call native stack, no `greetd`):**
  - `vpr-shot` (`grim`/`slurp`), `vpr-clip` (`wl-clipboard` + bounded `0600` history), `vpr-notify` (theme-synced notifications), `vpr-polkit` (hooked to LUKS session + new keyrings), `vpr-portal` (`wlr;gtk`), and `vpr-lock` (replaces `greetd`)
- **`vapourwc` Wayland protocols (`packages/vapour-wc/protocols.blood`):**
  - `ext-session-lock-v1`, `ext-idle-notify-v1`, `wlr-screencopy-manager-v1`, `wlr-data-control-manager-v1`, and `BTN_RIGHT` desktop context menu
- **Google Chrome MV3 extension (`extensions/vapour-chrome/`):**
  - Built-in `declarativeNetRequest` ad/tracker blocker (28 rules), safe `http`/`https` media & file downloader, and live 8-theme sync

</details>

---

<details id="architecture">
<summary><strong>Architecture</strong> — Blood, Rust, Ship &amp; Arch packaging</summary>

<br>

| Component | Path | Role |
|---|---|---|
| **Core OS & Compositor** | `packages/vapour-*` | `vapour` CLI, `vapourwc` compositor + `protocols.blood`, `vapour-desk`, `vapour-render` (`vpr-phoenix`, `feather_anatomy.blood`), `vapourised`, `vapouros-boot`, `vapour-sign`, `vapour-github` |
| **Apps & Native Stack** | `apps/` | `vpr`, `vpr-utils`, `vpr-media`, `vapour-installer` (`--execute`), `vapour-welcome`, `vapour-control` (`vapour-cc`), `vapour-walld`, `vapour-core` (`feather_anatomy.rs`, `omarchy_theme.rs`, `vprboot.rs`) |
| **Chrome Integration** | `extensions/vapour-chrome/` | Built-in MV3 ad blocker, media/file downloader & 8-theme live sync |
| **Rice & Anatomy Engine** | `ship/vapour-rice/` | Canonical VapourOS palette validator & `feather-anatomy.sexp` |
| **Arch Packaging & Security** | `packaging/arch/` | `vpr-lock` PAM + LUKS keyring unlock (no `greetd`), `sudoers.d/10-vapour-wheel`, `50-vpr-luks.rules`, `95-vprboot-sbctl.hook`, `plymouth/vapour-cinematic/`, `chrome/vapouros-policy.json`, `building-blocks/*.pkgs`, `rice/*` |

</details>

---

<details id="release-iso">
<summary><strong>Release ISO (<code>v2.0.0</code>)</strong> — downloads, SHA-256 &amp; pinned toolchain</summary>

<br>

<!-- VAPOUR:DOWNLOADS:START -->
Latest published release: [v2.0.0](https://github.com/ShaddickDev/VapourOS/releases/tag/v2.0.0).

This tree is workspace `v2.0.0`. The download below is the published `v2.0.0` ISO.

1. Download [vapouros-2.0.0-x86_64.iso](https://github.com/ShaddickDev/VapourOS/releases/download/v2.0.0/vapouros-2.0.0-x86_64.iso) — Arch Linux `x86_64`, BIOS + UEFI, 1036025856 bytes (about 988 MiB).
2. Download [SHA256SUMS.txt](https://github.com/ShaddickDev/VapourOS/releases/download/v2.0.0/SHA256SUMS.txt) into the same folder and run `sha256sum -c SHA256SUMS.txt --ignore-missing`.
3. Confirm SHA-256 `3d23b947236d993a833d5dde1f1107b3c00b341c5fdc47f67e71d6e46583cbcf`.
4. Boot the ISO in a VM (UEFI, 2 GiB RAM, 32 GiB disk) or a spare machine. Use `vpr-media` to create a verified USB stick from Linux or Windows.

```sh
curl -fL -o vapouros-2.0.0-x86_64.iso https://github.com/ShaddickDev/VapourOS/releases/download/v2.0.0/vapouros-2.0.0-x86_64.iso
curl -fL -o SHA256SUMS.txt https://github.com/ShaddickDev/VapourOS/releases/download/v2.0.0/SHA256SUMS.txt
sha256sum -c SHA256SUMS.txt --ignore-missing
```

SHA-256: `3d23b947236d993a833d5dde1f1107b3c00b341c5fdc47f67e71d6e46583cbcf`

Pinned toolchain: [blood-0.0.29-linux-x86_64.tar.gz](https://github.com/anomalyco/blood/releases/download/v0.0.29/blood-0.0.29-linux-x86_64.tar.gz) · SHA-256 `9b79537d6096747979ea1d63d92a14aacd4a041ab8e1b4c6e8e74329ab421083`.

<!-- VAPOUR:DOWNLOADS:END -->

</details>

---

<details id="build">
<summary><strong>Build, Verify &amp; Docs</strong> — toolchain checks, documentation &amp; commit heatmap</summary>

<br>

```sh
# VapourOS core workspace (Arch Linux x86_64)
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood check && blood lint && blood test && blood test --guard
BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood run vapour_index.main

# VapourOS Rust apps (all 8 crates)
cargo test --manifest-path apps/Cargo.toml --workspace
cargo build --manifest-path apps/Cargo.toml --release --workspace

# VapourOS rice engine (Arch Linux / glibc 2.44+)
cd ship/vapour-rice && ship check apps/vapour-rice -t @live && ship test apps/vapour-rice -t @live --mode=interpreted
```

[Independent Installer](docs/independent-installer.md) · [Distro Gap Audit](docs/distro-gap-audit.md) · [Progress](docs/progress.md) · [Scope](SCOPE.md) · [Themes](docs/theme-plan.md) · [Control](docs/control-plan.md) · [Boot & EAC](docs/boot-and-eac.md) · [Recovery](docs/recovery.md) · [Security](docs/security-plan.md) · [MIT License](LICENSE)

<p align="center">
  <img src="docs/commit-heatmap.svg" alt="Commit heatmap for VapourOS main" width="380">
</p>

</details>

<!-- VAPOUR:DYNAMIC:START -->
> Workspace `v2.0.0` · `anomalyco/blood` `v0.0.29` · **54 packages** · **486 `.blood` files** · **34916 lines** · **Blood is the main language of the VapourOS programs; other languages are used where the component uses them**

<!-- VAPOUR:DYNAMIC:END -->
