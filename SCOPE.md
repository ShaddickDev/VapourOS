# Scope & Architectural Boundary

Blood is the main language of the VapourOS programs in `packages/`. Host and packaging files use the language of the component: bash login profiles, systemd units, nftables, AppArmor, polkit XML, boot loader config, and PKGBUILD text. Arch Linux `x86_64` is the only target.

VapourOS splits cleanly into two trust domains:

## 1. Core Compositor, Policy & Shell Spine (`packages/vapour-*`)

Owned and verified as native `anomalyco/blood` `v0.0.29` packages:
- **Pure policy & geometry** (`vapour-policy`, `vapour-layout`, `vapour-display`, `vapour-wall`, `vapour-input`): zero heap allocations on hot paths, explicit `requires`/`ensures` contracts. Tangled verify runs `check`, `lint`, `test`, and `--guard`. `--asan` and `--ubsan` are local gates and are not run by Tangled verify.
- **Boot manager** (`vapour-boot`): entry order, LUKS2 PIN policy, handoff records, the EAC gate, and the pure `vapouros-boot` command dispatcher (`caps: []`). Counter, EAC and PIN-step helpers stay allocation-free.
- **Compositor, HDR & shell** (`vapour-comp`, `vapour-hdr-io`, `vapour-render`, `vapour-shell`, `vapour-ipc`): deterministic frame/commit planning, OKLCH/AgX colour pipeline, 5-state OLED governor, telemetry-first Display Manager popover, and canonical JSON-framed IPC.
- **Compiled compositor** (`vapour-wc`): `/usr/bin/vapourwc` talks to Arch `wlroots-0.20`, `wayland-server`, and `xkbcommon` through C ABI FFI. Blood `v0.0.29` ships no first-party bindgen, DRM/KMS driver, or Wayland server.
- **Session window** (`vapour-desk`): Blood `ui.app` session, control centre, and system menu on `vapourwc`. First use sets language and opens Grok. Assistant stays on the bar and in the Session menu. Menu install and update clicks call `/usr/bin/vapour`. Terminal launches foot through `/usr/bin/vapour-session`. Layout and workspaces go to the compositor. Lock, Stop, and Control wishes call that helper. Control Sign in starts `foot` running `vapour github login`. It does not take the DRM seat or write EFI. Package `caps: [.Env, .Fs, .Process, .Stdio]` so the window can read the theme plates, own the session tray, and probe Bluetooth, Wi-Fi, and Ethernet; the `ui` dependency sets `allow_ffi: true`. Opening Control lists wireless interfaces from sysfs without a scan. A missing radio tool stays unavailable.
- **Locale strings** (`vapour-locale`): desk and menu catalogs for the locale prefixes install answers already accept. English is the fallback. CLI aliases map local verbs onto the English commands. Package `caps: []`.
- **Session host** (`vapour-session-host`): compiled `/usr/bin/vapour-session`. It launches foot, writes compositor commands, stores a session PIN with host `crypt`, checks the account with `unix_chkpwd`, and calls `systemctl` for poweroff, halt, and reboot. Blood crypto is not used.
- **Host tools** (`vapour-cli`, `vapourised`, `vapour-usb-helper`, `vapour-sign-helper`, `vapour-net-host`, `vapour-display-host`, `vapour-session-host`, `vapour-notifyd`, `vapour-radio-host`): compiled CLIs with host caps. Live ISO autologin is the unprivileged `vapour` user. `/usr/bin/vapour-install` installs that live system onto a confirmed disk after keyboard, locale, timezone, layout, and optional LUKS answers. `vapourised` does not run unattended on the live image. USB writes go through Polkit and `vapour-usb-helper`, which calls Arch `dd`. Owner shim/MOK signing goes through Polkit and `vapour-sign-helper`, which calls Arch OpenSSL, `sbsign`, and `mokutil`. That owner-key path is not Fortnite/EAC ready. `vapour github login` starts host `gh auth login`. Upload runs only when the person asks, and only as the signed-in account they confirmed. The ISO ships no GitHub token. `/usr/bin/vapour-net` detects radios at boot. `/usr/bin/vapour-display` applies the display boot wish. `/usr/bin/vapour-notify serve` is the session notification daemon. `/usr/bin/vapour-radio` detects wireless interfaces and calls `bluetoothctl`, `iwctl`, or `networkctl`. Wi-Fi passwords are not stored.
- **GitHub plan** (`vapour-github`): names the host `gh` / `git` commands and the refusals. `caps: []`. It stores no token and implements no TLS.
- **Session modules** (`vapour-kernel`, `vapour-stage`, `vapour-session`, `vapour-games`, `vapour-flatpak`, `vapour-apps`): kernel image contract, Blood-drawn theme stages, the do-it-all frame planner, the stable game profile, Flathub policy, and the native install planner. Each keeps `caps: []`. None builds a kernel, takes the DRM seat, or executes pacman or flatpak.
- **AI, indexing & USB media planner** (`vapour-ai`, `vapour-agent-tools`, `vapour-index`, `vapour-usb`): capability-typed agent tools, protected-surface firewall, MCP 2026-07-28 framing, Grok as the default assistant, nine optional model kinds, an optional Odysseus helper with theme sync off, Ajax run policy, and strict USB target safety invariants. No API key is stored and no weights are downloaded. A confirmed user request can run a command through `/usr/bin/vapour` or the host runner `vapour-ajax`. `vapour-usb` keeps `WRITES_DISK` false. Flash is `vapour-usb-helper`.

## 2. Sandboxed WASM Applets & Custom Layouts (`packages/vapour-wasm`, `packages/applets-wasm`)

- Compiled for `wasm32-unknown-unknown` with **zero host imports**, **`caps: []`**, and **`allow_ffi: false`**.
- May compute geometry rectangles or draw commands purely from serialised inputs; may never read files, open sockets, inspect protected surfaces, or invoke privileged actions.
- Circuit-broken on trap or budget overrun; core compositor and shell state remain untouched.

## 3. External OS/Hardware Substrates

Linux kernel, DRM/KMS/Wayland C ABIs, Polkit, LUKS2/`cryptsetup`, and audited TLS/signing primitives are external substrates — never re-implemented in unaudited Blood crypto. See [docs/substrate-ledger.md](docs/substrate-ledger.md).
