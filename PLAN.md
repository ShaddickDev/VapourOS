# VapourOS: the complete plan

**VapourOS** is a gaming-first desktop Linux distribution in **Blood and Rust**. This document takes it from an empty repository to an ISO that installs and boots. It is the single source of truth: the first part says what to build, in which order and how to prove it, and the second part is the technical specification.

The engineer reading this works through every stage in order without stopping to ask questions. "I" and "me" mean the owner.

## 0. Settings

| Setting | Value |
| --- | --- |
| Repository | `shaddickdev.tngl.sh/VapourOS` on Tangled, the one this file is in. Push to its `origin`, branch `main` |
| GitHub | not used until the owner says the ISO is ready to release there |
| Base | Arch Linux packages, x86-64 UEFI only |
| Languages | Blood and Rust; Linux itself stays C |
| Licence and spelling | MIT, British English |

**Earlier code, optional.** An older VapourOS may be on this machine at `~/VapourOS-old`. Its best version is the local ref `github/main`, not the checked-out files; read it with `git -C ~/VapourOS-old archive github/main`. Unfinished work is on these local branches of the same repository:

| Branch | Contents |
| --- | --- |
| `saved/release` | ISO writer in Blood and Rust, live installer image, signed update manifests |
| `saved/installer` | Fixes against choosing the wrong disk |
| `saved/boot` | Service wiring and a whole boot test in QEMU |
| `saved/compositor` | Limits that stop one program exhausting the compositor |

Each branch starts from an older version, so take its last commits and not the whole tree. Use whatever exists and passes its tests. Treat that repository as **read-only**: copy from it, never change, commit, stash, clean or switch branches there. If none of it is reachable, build from this document alone.

## 1. How to work without stopping

1. **Never ask me a question.** Take the default given here. If there is none, choose the simplest option that meets the stage's gate and record it in `docs/decisions.md`.
2. **Keep state on disk.** Maintain `.vapour/state.md` (current stage, last passing gate, next exact step, blocked items; 80 lines at most). Update it before every commit. On any start, restart or context reset, read it first and carry on from there.
3. **A stage is done only when its gate passes.** Run the gate, paste the real result into `docs/progress.md`, commit, push, begin the next stage in the same turn.
4. **When something is blocked**, try three different approaches. Then write it under *Blocked* in `state.md` with the exact error and what I would have to do, leave the feature out of the build, and go on to the next item. Never fake a result, weaken a test or commit a stub to get past a gate.
5. **Do not end your turn** between stages. End only when stage 15 passes, or when every remaining item is under *Blocked*.
6. Import working code before writing new code. The older repository has 650 passing tests; rewriting it from memory would be slower and worse.
7. Work directly on small commits. Only use sub-agents for pieces that touch no common files, each in its own worktree.

### Hard safety limits

These hold even when they block a gate. This computer is my daily machine.

- Test only in QEMU, containers, network namespaces and temporary directories. Never open a real disk, USB stick or partition for writing.
- Never use `sudo`, `pkexec` or `su`. Never write to the host's `/boot`, `/etc`, `/sys`, EFI variables, TPM, firewall, network or systemd units.
- Never commit, print or upload a private key or token. Generate test keys inside the test. The real release and Secure Boot keys are made by me, offline.
- Never publish a release. Build artifacts and drafts only.
- Never push, mirror, open an issue or pull request, or make a release on GitHub, and add no GitHub remote or Actions workflow. Downloading pinned tools and sources from there is fine.
- Never spoof, patch or bypass an anti-cheat, and never misreport a kernel, key or machine state to one.
- Download only from official upstreams, and pin every download by version and SHA-256.

### Facts about this machine

Check these once and correct them in `state.md` if they are wrong.

- 15 GB of memory, 20 threads. Set `CARGO_BUILD_JOBS=8`; do not run two large builds together.
- `/tmp` is a small memory disk. Put images, logs and VM files in `target/tmp`.
- Rootless `podman`, QEMU with KVM, OVMF, `swtpm`, `clang` and `xorriso` work. There is no `pacstrap` on the host; use a pinned `archlinux:base-devel` container with `--privileged` and a named volume.
- In a rootless container `pacstrap` cannot mount `/dev`. Change its `chroot_setup` to `unshare_setup` inside the container only.
- Blood 0.0.25 may already be unpacked at `~/.cache/vapour-blood/0.0.25`. Otherwise download `blood-0.0.25-linux-x86_64.tar.gz` from <https://github.com/anomalyco/blood/releases/tag/v0.0.25> and check its SHA-256: `0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84`. Put it on `PATH`, and read `share/skill/SKILL.md` and `share/skill/references/traps.md` in it before writing Blood.

## 2. What finished looks like

A person downloads one ISO, starts any 64-bit UEFI desktop or laptop from it, answers a few questions, and is at a themed desktop with working graphics, Wi-Fi, sound and controllers, able to install Steam and play. No terminal is needed at any point.

From then on they can change any part by describing it to an AI they choose, see the result before keeping it, and undo it. The system is complete and works just as well with no AI at all.

| Target | How it is measured |
| --- | --- |
| **Install in 20 seconds or less** | From pressing *Install* to *Remove the media*, encryption on, NVMe that writes 3 GB/s, 16 GB of memory. Measure in QEMU on a memory-backed disk, and print a time for each step |
| Slower hardware | No fixed promise. SATA SSD and USB 2.0 times are measured and published honestly |
| Boot to desktop | 8 seconds or less after the firmware, without the passphrase wait |
| Black frames from loader to desktop | None in the QEMU screen recording |
| Idle memory at the desktop | 900 MB or less |
| Root image, compressed | 1.6 GB or less |

20 seconds covers writing the disk. It does not cover typing, firmware start-up or downloading games. If a target is missed, publish the real figure and the slowest step. Do not change what is measured.

## 3. Blood and Rust

Both are first-class. Blood is not optional here: every build and CI job installs the pinned toolchain.

**Blood owns** pure computation on trusted data, built as static libraries with C exports and called from thin Rust wrappers:

- `blood/paint`: every boot, unlock, restart and shutdown animation frame drawn from Linux
- `blood/iso`: ISO 9660, El Torito, GPT and FAT32 layout
- `blood/layout`: VapourWM's tiling, floating, scrolling and snapping geometry, window-rule matching, and animation curves
- `blood/hw`: matching scanned PCI and USB IDs to driver profiles
- `blood/theme`: palettes, contrast checks and theme compilation

**Rust owns** everything that touches privilege, secrets, cryptography, untrusted input, the kernel or firmware: the UEFI loader, disk unlocking, installer engine, `vapourised`, firewall, updater, signing, and VapourWM's protocol and rendering code.

The reason, so that you do not reverse it: Blood is pre-alpha, has no UEFI or `no_std` target, its cryptography is unaudited, and its ownership checker still accepts some unsafe programs. The loader therefore paints with Rust from the same constants, and a test compares its pixels with Blood's.

**Linux itself stays C.** `linux-vapour` is a configured, patched and signed Linux kernel, not a rewrite.

Rust rules: pinned stable toolchain, edition 2024, `--locked`, no `unwrap`, `expect`, `panic!`, `todo!` or unchecked indexing, a `// SAFETY:` line on every `unsafe` block, secrets in `Zeroizing`, external programs started with argument lists and never a shell string, a timeout on every IPC and network call. Shell is allowed only in `PKGBUILD`, ALPM hooks and CI. Errors carry `VAPOUR-E####` codes: 1xxx toolchain, 2xxx boot, 3xxx kernel, hardware and security, 4xxx desktop, 5xxx release.

## 4. Stages

### Stage 1: Repository and CI

- Check that `origin` accepts a push. If it does not, record that, keep committing locally, and retry at each stage.
- Write `AGENTS.md` with sections 1 and 3 of this plan in short form, and a `CLAUDE.md` that contains `@AGENTS.md`.
- Set up the layout in appendix A. Import from the older repository what is available: lints, crates, `blood/paint` and tests. Review each unfinished branch before taking from it. Never use `saved/compositor-test-mutation`, which breaks a limit on purpose.
- The older compositor is called `vapour-wc`. Rename it `vapour-wm`, and its product name to **VapourWM**.
- Write `.tangled/workflows/*.yml` for Spindle. Read <https://docs.tangled.org/spindles> first: workflows match on `when`, choose an `engine`, and list `steps`. Cover formatting, lints, tests, Blood check, lint and test, licences, advisories and the UEFI loader. Provide the same thing locally as `cargo xtask verify`, which is the gate if hosted CI is unavailable.

**Gate:** `cargo xtask verify` passes from a clean clone, and no imported test is missing or weakened.

### Stage 2: The kernel, `linux-vapour`

- Base on the current CachyOS stable patch set, version and hash pinned. Clang ThinLTO, 1000 Hz, full preemption, BORE or EEVDF with `sched_ext`, `ntsync`, HDR and VRR support, `simpledrm` and deferred console takeover.
- Two builds: `x86-64-v3` and baseline `x86-64`. The installer picks by CPU.
- Security settings: module signatures enforced, `lockdown=integrity`, BPF LSM, IOMMU on without passthrough, `kexec` off.
- Signed out-of-tree modules as prebuilt packages: NVIDIA open, `xone` or `xpadneo`, and any Wi-Fi driver that mainline lacks. No DKMS on users' machines.
- Always install Arch's `linux-lts` as a fallback entry.

**Gate:** both kernels boot in QEMU to a shell, an unsigned module is refused, and `sched_ext` loads a scheduler.

### Stage 3: Hardware, set up by itself

`vapour-hwscan` runs in under one second, in the live system and again on every boot, and applies profiles through `vapourised`.

- **CPU:** vendor, instruction level, hybrid cores, X3D cache. Sets microcode, `amd-pstate-epp` or `intel_pstate`, and a `sched_ext` scheduler to match.
- **GPU:** AMD with RADV, Intel with ANV, NVIDIA open modules for Turing and newer, and NVK or the legacy driver for older cards. Hybrid laptops render the desktop on the integrated GPU and games on the discrete one, which sleeps when idle.
- **Desktop or laptop:** decided from chassis type, battery and lid. Laptops get power saving, lid and suspend handling, battery charge limits where supported, brightness and touchpad gestures. Desktops get the performance profile and no idle suspend by default.
- **Wi-Fi:** internal and USB, working in the installer without a cable. Ship `linux-firmware`, mainline `mt76`, `rtw88`, `rtw89`, `ath` and `iwlwifi`, and `usb_modeswitch` rules for dongles that first appear as a CD drive. Name the chip on screen when it is unsupported.
- **Controllers:** Xbox, DualShock, DualSense, Switch Pro, 8BitDo and Steam controllers by USB, Bluetooth and dongle, with udev rules, rumble and battery level.
- **Peripherals:** `libinput` profiles, high polling-rate mice, tablets, webcams, printers, Bluetooth audio, firmware updates through `fwupd`.

**Gate:** recorded sysfs trees for at least 25 real machine types give the expected profile in tests, a full scan takes under one second, and QEMU finds its GPU, network and USB controller.

### Stage 4: Boot chain and animation

One unbroken picture from firmware to desktop, with no GRUB, Plymouth or login greeter:

1. `vapour-loader`, a Rust UEFI program: paints the first frames, lists kernels and snapshots, keys `1` to `9`, and counts failed boots to fall back by itself.
2. A unified kernel image with `simpledrm`.
3. `vapour-splashd` in the initramfs: carries on the animation through DRM/KMS, asks for the disk passphrase or TPM PIN, and unlocks the login keyring.
4. VapourWM adopts the last frame and fades to the desktop.
5. `vapour-shutdown`: a collapse on power-off, and a loop on restart that the loader resumes.

Animation is fixed-point, themeable and deterministic. If anything in it fails, the machine still boots.

**Gate:** a QEMU test types the passphrase and reaches the desktop; a recording shows no black frame; damaging the theme file, the default kernel and the TPM state each still leads to a working boot.

### Stage 5: `vapourised` and the `vapour` command

- `vapourised` is the only privileged daemon: a D-Bus service behind Polkit, covering hardware profiles, power, themes on the boot partition, firewall, VPN, snapshots and updates.
- `vapour`: `hw`, `boot`, `theme`, `power`, `gaming`, `firewall`, `vpn`, `kernel`, `update`, `channel`, `passwd`, `snapshot`, `doctor`. Every command has `--json`. Install `vapor` as an alias.
- `vapour doctor` explains in plain English what is wrong and offers the fix.
- Build the module registry, change history and undo from appendix S now, because every later stage uses them. From here on, **a part is not finished until it has its schema, skill, preview, test and reset**.

**Gate:** every command is tested against a real daemon on a private bus, and an unauthorised caller is refused. A sample module can be added, checked, previewed, applied, undone and removed.

### Stage 6: Firewall and network

Defaults follow Chris Titus Tech's linutil baseline, written as native `nftables` through `vapour-fw`:

- deny incoming, allow outgoing, allow replies and loopback
- limit `22/tcp`, refusing an address after 6 new connections in 30 seconds
- allow `80/tcp` and `443/tcp`
- the same for IPv4 and IPv6, active before the network comes up

Add two switches: **Strict**, which closes 22, 80 and 443 as few desktops serve anything, and **Local play**, which opens Steam Remote Play and LAN discovery on private networks only. No SSH server runs by default. Include WireGuard import with a kill switch, and encrypted DNS as an option.

**Gate:** network-namespace tests prove each rule allows and blocks what it should on both IP versions, including after a restart of the service.

### Stage 7: VapourWM

A Wayland compositor on Smithay, using `blood/layout`.

- Tiling, floating, monocle and scrolling layouts per workspace, scratchpad, window rules, picture in picture.
- Explicit sync, direct scanout, tearing for games that ask, VRR, HDR and 10-bit, fractional scaling, per-output refresh rates, hotplug.
- Pointer lock, relative motion, input methods, tablets, touch and gestures.
- Screen and window capture through its own desktop portal for Discord, OBS and browsers.
- `xwayland-satellite` for X11 programs. Steam and Proton must work on it.
- Layouts can be added as modules, and the desktop parts are filled through the slots in appendix S.
- Session lock that stays locked if the locker crashes. Configuration that reloads live and never drops windows on a mistake.
- When a game is full screen: no animations, blur or notifications, and nothing between it and the display.

**Gate:** protocol conformance tests pass, a client cannot crash it in a one-hour fuzz run, and input-to-frame latency for a full-screen client is within 1 ms of `gamescope` in the same VM.

### Stage 8: Desktop shell and settings

- Bar, launcher, notifications, quick settings, on-screen displays, screenshots and annotation, clipboard history, Polkit prompt, source picker for screen sharing, lock screen.
- One settings program for display, sound, network, Bluetooth, input, language, power, themes, firewall, gaming, updates and snapshots. A change that could lose the picture reverts after 15 seconds without confirmation.
- Each of these is a module in a slot, and none has private access that a replacement could not have, apart from the lock screen and permission prompts.
- Keyboard-first in the way of Omarchy, with everything also reachable by mouse and by controller. Contrast meets WCAG AA; screen-reader labels and reduced motion are included.
- Defaults: a GPU terminal, file manager, browser, media player, Flathub, PipeWire, and fonts that cover CJK and emoji.
- Four themes, applied everywhere from loader to lock screen. `void / surface / raised / primary / secondary / tertiary / rose / border / text / muted / core`:
  - **galaxy** (default): `050611 0d1126 151b3a ffd79e 96b6ff 74e0d8 ff7294 c49bff f4f6ff a8b2d8 d94e34`
  - **organic**: `050d0a 0b1a14 132920 6ee7a8 f2c96b 4ecdc4 f27c85 98f5c4 eefaf3 9ec2b0 c97a32`
  - **monet**: `070917 0f152e 192246 66e6ff c08cff 7cf5d4 ff7aa8 8bb8ff eef5ff a2b4d9 8d6cff`
  - **turner**: `0f0708 1c0e11 2b161b ffa857 ff6b7a ffd28a ff5468 ff8766 fff4ec d4aba3 c83e2b`
- Wallpapers are public-domain NASA photographs, pinned by ID and hash and credited.
- Build the look in appendix P, custom themes in appendix Q and app colours in appendix R. These are requirements, not suggestions; do not invent a different style.

**Gate:** screenshots of every surface in every theme are reviewed by you for clipping, contrast and alignment. The whole desktop can be used by keyboard alone in a scripted test. A copied theme can be edited, checked, applied, undone, exported and imported, and hostile theme archives are refused. A GTK 4, GTK 3 and Qt 6 program and the terminal all change colour with the theme, and files the user wrote survive.

### Stage 9: Gaming

- **One button installs the lot**, offered in the welcome screen: Steam, GE-Proton (GloriousEggroll), `umu-launcher`, Heroic for Epic and GOG, Lutris, `gamescope`, MangoHud, `gamemode`, `vkBasalt`, and 32-bit graphics libraries. GE-Proton is kept up to date and set as Steam's default.
- `vapour gaming on` runs automatically with a game: performance governor, GPU power profile, `sched_ext` gaming scheduler, no idle or sleep, notifications off. All of it is undone when the game ends or crashes.
- Sensible kernel settings in the manner of CachyOS and Nobara: `vm.max_map_count`, `ntsync`, split-lock mitigation, zram with zstd, I/O schedulers per device type, higher file limits. Document the reason for each, and drop any that a benchmark here does not support.
- Shader cache on disk with its own Btrfs subvolume, a couch mode that starts Steam Big Picture in `gamescope`, and controller navigation for the shell.
- `vapour gaming check` says what works on this machine and why something does not.

**Gate:** in a VM, Steam starts and logs in to its sign-in screen, a free Vulkan test program runs under GE-Proton through `umu`, a virtual controller drives it, and all settings are restored after the program is killed.

### Stage 10: Secure Boot and Fortnite

Two separate things. Keep them separate in code, documentation and the interface.

**Secure Boot with the machine's own keys.** The installer offers to make keys, sign the loader, kernels and modules, and enrol them in Setup Mode. It always keeps Microsoft's certificates enrolled, because removing them can stop graphics cards and some machines from starting. The private key is encrypted and readable by root only. Every update signs before it switches. A recovery key and clear instructions are saved first.

**Fortnite.** Epic's Linux beta, opened in December 2026, needs Secure Boot, TPM 2.0, measured boot, IOMMU, `lockdown=integrity`, the BPF LSM, `kexec` off, and a kernel and modules **signed by a key that Epic recognises**. Self-made keys and custom kernels are refused. So:

- Meet every technical requirement in `linux-vapour` anyway.
- Provide a second boot entry, **VapourOS (Fortnite)**, made only from a recognised distribution's unmodified signed boot loader, kernel and NVIDIA modules, with the same root and home. At the time of writing Epic had tested Bazzite, CachyOS, Fedora, Omarchy and Ubuntu. Read Epic's current requirements, choose the one that fits an Arch base, and respect its licence and redistribution terms.
- `vapour-loader` is not signed by a recognised key, so it must not be in that chain. It sets the firmware's `BootNext` and restarts into the entry.
- `vapour gaming check fortnite` reports each requirement as met or not met. It never claims that Fortnite will run.
- Write `docs/epic-key-request.md`: what Epic asks of distribution maintainers, what VapourOS must have first (a key in a hardware security module, a reproducible build, a published certificate, a reviewed shim), and a letter ready for me to send.

If no recognised kernel can be shipped or accepted, record it under *Blocked* and hide the entry. Do not look for a way round it.

**Gate:** in QEMU with Secure Boot and `swtpm`, enrolment works, a tampered kernel and an unsigned module are refused, an update still boots, and the check command is right for a machine that passes and one that fails each requirement.

### Stage 11: The installer

Design for speed: do everything possible before the user presses *Install*.

- The image is checked and read into memory while the user answers questions. Disk encryption is benchmarked at the same time.
- Screens: **language** first, chosen from a list written in each language, then **keyboard** with a box to try it in, region, time zone and formats, Wi-Fi, name and password, disk, encryption, extras, summary. Region and keyboard are guessed from the language, and always editable. Complex scripts and input methods work in the installer.
- Works with keyboard, mouse, touch and controller. Unattended installation from an answer file.
- The write itself: partition, LUKS2, then stream the prebuilt Btrfs image with parallel decompression, large aligned writes and direct I/O, skipping empty blocks. Then set identity, fstab, locale and boot entries. No package manager runs.
- Slow, optional work, such as Steam and language packs, happens after the first login, in the background, with progress shown.
- Offer to install beside another system. Never select a disk by default.

Disk safety comes before speed. Take the unfinished wrong-disk fixes if they are available, and prove these rules either way: identify a disk by serial number and size as well as its path, check again immediately before the first write, refuse the installation media and mounted disks, and require the disk's name to be confirmed.

**Gate:** in QEMU, an install finishes and boots for encrypted and plain disks, NVMe, SATA and virtio, three languages including one non-Latin, and beside an existing system. Swapping disks between choice and write is refused. Pulling power at 20 random moments never damages another disk. The measured time is in the table of section 2.

### Stage 12: Updates and recovery

- `vapour update` reads a manifest signed with Ed25519, downloads only what changed, takes a Btrfs snapshot, writes to the spare kernel slot, and restarts only when needed. A failed boot goes back by itself.
- Channels `stable`, `rc` and `edge`. Expired manifests are reported, so nobody can hide an update silently. Arch packages update through the same snapshot and signing path.
- The update source is configurable: Tangled by default. A second source, such as GitHub Releases, can be switched on later without a code change, and is off now. Reuse `vapour-release` from the older code if it is available.
- A recovery entry can roll back, repair the boot partition, reset a forgotten setting and collect logs without the network.

**Gate:** killing an update at 100 random points always leaves a system that boots, a forged, old or expired manifest is refused, and rollback works from the loader.

### Stage 13: AI and vibing

A person says what they want, sees it, keeps it or undoes it. Appendix T is the specification.

- **Setup in under two minutes** from the welcome screen: sign in with a subscription, paste a key, use a model on this computer, or choose *No AI*. Nothing is installed, sent or running until one is chosen.
- **`vapour vibe`**, also on `Super+A` and in the launcher: describe a change to any part in appendix S, by typing or speaking.
- **Skills** for every part, shipped with the system and linked into every supported agent.
- **`vapour mcp`**, which gives any agent the same typed actions as the `vapour` command, with the same permission checks.
- **Look, test, keep or undo:** the agent sees its work in a private VapourWM session before the user is asked to keep it.
- **Fix it:** `vapour doctor`, a crash notice and a failed update each offer *Ask AI*, with the facts already collected and private details removed.
- **Dictation** on the machine by default. The microphone is off until asked for, and off on the lock, login and disk screens.

**Gate:** using a scripted stand-in for the model, so that tests need no account:

1. Setup works for a subscription, a key, a local model and *No AI*. With *No AI*, no AI process runs and nothing is sent.
2. For every row of appendix S, a change is made, seen, applied and undone, and the system matches its earlier state exactly.
3. A broken change to every row leaves a usable desktop.
4. Hostile text in a web page, file, window title and shared module cannot make the agent read a secret, approve a prompt, or leave its sandbox.
5. With a real local model in the VM, "make the bar thinner and put the clock on the left" works. Record how often it succeeds in 20 tries.

### Stage 14: Extras

Only once stages 1 to 13 pass. Each is a module, off until switched on, and uses nothing while off.

- Theme studio, a visual editor for the format in appendix Q, with live preview of the boot animation and NASA picture search.
- LocalSend file sharing, local search.
- A gallery for sharing modules and themes, as a plain Tangled repository of signed entries.

**Gate:** each has tests, and idle memory is unchanged with all of them off.

### Stage 15: The release ISO

- `vapour-iso` with `blood/iso` makes one image that starts from DVD, virtual drives, USB sticks and Ventoy. The same input makes the same bytes.
- A tag builds it in a pinned container, runs the tests below, and produces the ISO, `SHA256SUMS`, signature, package list and release notes as a **draft**. Drafts stay in `target/release-draft` and are never uploaded; the owner publishes. Record Tangled's artifact size limit for later; if the ISO does not fit, say so and describe how to split it. Write `docs/github-release.md`: the steps for the owner to put the finished ISO on GitHub when they choose to.
- Write a user guide, a hardware support list built from tests rather than hopes, a security overview, and a build guide.

**Final gate, on the ISO itself, in QEMU:**

1. Starts as a USB disk and as a DVD, with Secure Boot off and on, with 4 GB of memory.
2. Installs, restarts without the media, unlocks, and reaches the desktop.
3. Network, sound, a controller and screen sharing work there.
4. The gaming button completes, an update applies, and a rollback returns.
5. AI setup, one change by description and its undo work from the installed system, and so does choosing *No AI*.
6. All section 2 targets are measured.
7. Two clean builds give the same ISO.

## 5. Your final report

Give me, in this order, in under 500 words:

1. Where the ISO is, its hash, and the command to try it in QEMU.
2. The section 2 table with measured figures.
3. What is under *Blocked*, and exactly what I need to do for each.
4. What has not been tested on real hardware. Say plainly that VapourOS should first go on a spare disk.
5. The three weakest parts of the system.

---

# Technical specification

The stages say what to build and how to prove it. These appendices say how the parts fit together. Follow them unless a gate proves one wrong; then change it and record why in `docs/decisions.md`.

## A. Repository layout

```text
VapourOS/
├── PLAN.md  AGENTS.md  README.md  LICENSE
├── Cargo.toml  Cargo.lock  rust-toolchain.toml  deny.toml  taplo.toml
├── .tangled/workflows/        CI
├── .vapour/state.md           where the build has got to
├── blood/                     paint  layout  hw  theme  iso
├── crates/                    everything in the table below
├── kernel/                    linux-vapour: config, pinned patches, PKGBUILD
├── packages/                  PKGBUILDs for our own and prebuilt module packages
├── modules/                   built-in modules: bar, launcher, layouts and so on
├── skills/                    one skill for each part, plus the "make" skills
├── system/                    units, udev rules, sysctl, defaults, Polkit
├── assets/                    themes, fonts, image manifest with hashes and credits
├── tests/machines/            recorded sysfs trees
├── tests/vm/                  QEMU tests
├── xtask/                     verify, vm, iso, bench
└── docs/                      decisions, progress, hardware, security, guides
```

| Crate | Job |
| --- | --- |
| `vapour-theme-core` | Palettes, fixed-point maths, animation, `theme.vbin`. `no_std`, no floating point |
| `vapour-boot-core` | Boot menu, kernel ordering, bitmap text. `no_std` |
| `vapour-loader` | UEFI loader. Outside the workspace, as it has its own target |
| `vapour-paint`, `vapour-layout`, `vapour-hwmatch`, `vapour-theme`, `vapour-iso` | Rust wrappers for the five Blood libraries |
| `vapour-ukify`, `vapour-sign`, `vapour-initramfs`, `vapour-tpm` | Kernel images, Secure Boot signing, initramfs, TPM |
| `vapour-kms`, `vapour-splashd`, `vapour-shutdown` | Drawing without a compositor |
| `vapour-hwscan` | Reads hardware; `vapour-hwmatch` decides |
| `vapour-net`, `vapour-fw`, `vapour-vpn`, `vapour-dns` | Network, firewall, WireGuard, DNS |
| `vapour-snap`, `vapour-release` | Btrfs snapshots; signed update manifests |
| `vapourised`, `vapour-cli` | Privileged daemon; the `vapour` command |
| `vapour-wm-core`, `vapour-wm` | VapourWM's state; its protocols, input and rendering |
| `vapour-portal`, `vapour-lock`, `pam_vapour_keyring`, `vapour-clip` | Screen sharing, lock, keyring, clipboard |
| `vapour-shell`, `vapour-settings`, `vapour-welcome` | Bar, launcher and prompts; settings; first login |
| `vapour-gaming` | Game sessions, launch wrappers, `gaming check` |
| `vapour-modules` | Module registry, checks, sandbox, history and undo |
| `vapour-ai`, `vapour-mcp` | AI setup, agent launcher and sandbox; typed actions for agents |
| `vapour-media`, `vapour-installer` | Root image and live system; the installer |

## B. Calling Blood from Rust

- Each `blood/NAME` has a `package.blood` that pins the toolchain, an `export.blood` with the C functions, and tests beside the code.
- `build.rs` runs `blood build NAME --emit staticlib` with `BLOOD_CPU=generic`, so the result runs on any x86-64.
- Exports take plain numbers and slices only. They return `1` when done and `0` when they refuse the input; a trap also gives `0`. The Rust wrapper turns `0` into an error or a safe fallback, never a crash.
- Buffers belong to Rust. Blood never keeps a pointer after the call.
- Validate sizes on both sides. Test each wrapper with wrong lengths, zeros and the largest values.
- Finish with `blood check`, `blood lint` and `blood test`. Read Blood's trap list first; the language changes between versions.

## C. Disk layout

| Partition | Size | Contents |
| --- | --- | --- |
| EFI system partition, FAT32 | 2 GiB | Loader, two kernel slots, LTS fallback, Fortnite entry, `theme.vbin` |
| Root | the rest | LUKS2 with Argon2id, then Btrfs with `zstd:1` |

Btrfs subvolumes: `@`, `@home`, `@log`, `@cache`, `@games`, `@snapshots`. Compression is off for `@games`. Swap is zram; a swap file is made only if the user asks for hibernation, which Secure Boot lockdown rules out. Root and home partitions use the Discoverable Partitions types, so systemd finds them.

When installing beside another system, reuse its EFI partition only if at least 600 MiB is free; otherwise make a second one. Never resize another system's partition without a second, separate confirmation.

## D. Boot and handoff

1. The loader reads `\EFI\vapour\theme.vbin`, checks it, and uses the built-in galaxy theme if it is missing or damaged. It never changes the screen mode when the firmware is already at native resolution.
2. It lists `\EFI\Linux\*.efi`, newest first, with snapshots and fallbacks last. Keys: `1` to `9` start an entry, `Space` or `Esc` pauses, `R` restarts, `P` powers off, `F` opens the firmware settings.
3. It writes the volatile EFI variable `VapourBootState` with the theme and animation position, and the systemd boot loader variables.
4. Each entry has a tries-left counter in its file name. The loader lowers it; a healthy desktop session clears it. At zero the entry is passed over.
5. The kernel command line starts with `quiet loglevel=3 vt.global_cursor_default=0 systemd.show_status=auto lockdown=integrity`.
6. `vapour-splashd` continues from the saved position using atomic modesetting, draws the passphrase prompt, and puts the secret in the kernel keyring for a few seconds only. `pam_vapour_keyring` uses it once to open the login keyring, then revokes and wipes it.
7. `vapour-splashd` closes its framebuffer without clearing the screen, and VapourWM takes over with the same mode.
8. The TPM binding uses PCR 7 and 11 with a PIN. A recovery passphrase always exists and is shown once during installation.
9. `vapour-shutdown` is a static program that runs from the initramfs after the root is unmounted. On restart it writes the one-shot variable `VapourRestartState`, which the loader reads and deletes.

`kexec` is never used.

### Animation

All values are integers: Q16.16 for time and mixing, Q8.8 for positions, 16-bit turns for angles.

```text
smoothstep(t)  = (3·t² − 2·t³), t clamped to 0..65536, shifting right by 16 after each product
mix(a, b, u)   = (a·(65536 − u) + b·u + 32768) >> 16
bevelled box   = max(dx, dy, ((dx + dy + c)·181) >> 8), with dx = |x| − half width, dy = |y| − half height
```

Stages: loader 1.2 s, splash until unlocked, prompt, handoff 420 ms, shutdown 1.8 s, restart loop. The default picture is a slow spiral of three colours round a glowing core. Shutdown draws the arms in, pulses once, shrinks to a point and ends in true black. `theme.vbin` is versioned, has a checksum, is at most 256 KiB, and its decoder is fuzzed.

## E. VapourWM

**Protocols:** `xdg_shell`, `xdg_decoration`, `xdg_activation_v1`, `layer_shell`, `viewporter`, `fractional_scale_v1`, `linux_dmabuf`, `linux_drm_syncobj_v1`, `presentation_time`, `tearing_control_v1`, `content_type_v1`, `color_management_v1`, `pointer_constraints`, `relative_pointer`, `pointer_gestures`, `cursor_shape_v1`, `tablet_v2`, `text_input_v3`, `input_method_v2`, `virtual_keyboard_v1`, `primary_selection`, `ext_data_control_v1`, `ext_session_lock_v1`, `ext_idle_notify_v1`, `idle_inhibit`, `ext_foreign_toplevel_list_v1`, `ext_image_capture_source_v1`, `ext_image_copy_capture_v1`, `output_management`, and DRM lease for VR headsets.

**Rendering:** redraw only what changed, once per refresh, as late as is safe. Try direct scanout first, then overlay planes, then composition. On hybrid laptops, copy between GPUs only when scanout is impossible.

**Structure:** `vapour-wm-core` holds windows, workspaces and focus with no I/O, so it is tested without a display. `blood/layout` receives numbers and returns rectangles. If it refuses, VapourWM falls back to a plain floating position.

**Robustness:** limits on memory, surfaces and buffers per client. A client that breaks a rule is disconnected, never the session. Two crashes within a minute start a safe session with default settings.

**Default keys** (`Super` with): `Return` terminal, `Space` launcher, `E` files, `B` browser, `Q` close, `F` full screen, `V` floating, arrows focus, `Shift`+arrows move, `1` to `0` workspaces, `S` scratchpad, `A` vibe, `L` lock, `Tab` overview, `/` key list. `Print` takes a screenshot.

**Appearance** follows appendix P.

**Settings** live in `~/.config/vapour/wm.toml`. Unknown keys are refused with the line number, and the previous settings stay in use.

## F. Hardware profiles

A profile is data: what it matches, the packages it needs, the modules, module options, kernel options, udev rules and environment. `blood/hw` returns the best matches; `vapourised` applies them. Specific matches beat general ones, and every choice can be explained by `vapour hw explain`.

| Found | Result |
| --- | --- |
| AMD GPU | `amdgpu`, RADV, `linux-firmware-amdgpu`; seamless boot where the display engine needs the option |
| Intel GPU | `i915` or `xe` by generation, ANV, media driver |
| NVIDIA Turing or newer | Signed prebuilt open modules, modesetting and framebuffer on, explicit sync |
| NVIDIA Maxwell to Volta | Legacy driver if a signed prebuilt one exists, otherwise `nouveau` with NVK where supported |
| Hybrid graphics | Desktop on the integrated GPU; game wrapper selects the discrete one; runtime power-off |
| Virtual machine | Matching guest agent and display driver |
| AMD CPU with two cache sizes | Games prefer the chiplet with the larger cache while a game runs |
| Hybrid Intel CPU | Scheduler that keeps games on performance cores |
| NVMe, SATA SSD, hard disk | No scheduler or `kyber`, `mq-deadline`, `bfq` |
| Battery | Balanced by default, power saver at 20 %, performance only on mains unless chosen |
| Unknown Wi-Fi or GPU | Working fallback, and a clear message naming the device |

## G. Gaming session

`vapour-game` wraps every launch, from Steam, Heroic, Lutris or `umu`:

1. Ask `vapourised` for a game session, which is tied to the process and ends with it.
2. Choose the GPU, then set governor, GPU profile, scheduler and core preference.
3. Inhibit sleep and notifications. Let VapourWM use direct scanout, VRR and tearing as the user prefers.
4. Start through `gamescope` only when upscaling, HDR or a fixed refresh rate asks for it.
5. Undo everything at the end. If the daemon dies, its own restart undoes it.

Every tuning value needs a before-and-after measurement in `docs/gaming.md`: average frame rate, the slowest 1 % and frame-time spread. Keep what helps, drop the rest.

GE-Proton comes from its official releases, checked against the published SHA-512, with the last two versions kept. Steam comes from Arch's `multilib`. Heroic, Discord and OBS come from Flathub.

## H. `vapourised`

- Bus name `org.vapouros.Vapourised1`, one object for each area, one Polkit action for each kind of change. Reading needs no password; changing the firewall, boot or updates needs an administrator.
- Its unit drops every capability it does not need, sees a read-only file system except for listed paths, and has a system-call filter.
- Each change is checked, written to a temporary file, synced and renamed. Anything in several steps keeps a journal, so that an interrupted change is finished or undone at the next start.
- It never runs a shell or a command that came from a caller.

## I. Updates

`vapour-release.json` is signed with Ed25519 over its exact bytes, and the signature is checked before parsing:

```json
{
  "schema": 1,
  "version": "1.2.3-rc.1",
  "channel": "rc",
  "kernel": "7.3.11-vapour1",
  "expires": "2027-06-30",
  "assets": [{ "name": "vapourised", "kind": "binary", "size": 1, "sha256": "…" }]
}
```

Order: fetch, verify, check 10 GiB is free, hold off sleep, snapshot, sign, install into the spare slot, journal, switch, restart if needed, confirm health, clear the counter. Older versions are refused unless the user rolls back. Keep the last five snapshots and the last two kernels. Installing with `pacman` directly still works, and an ALPM hook takes the snapshot and signs.

## J. Security model

| Threat | Answer |
| --- | --- |
| Stolen computer | Disk encryption, TPM with PIN, lock before sleep |
| Tampered boot files | Secure Boot, signed kernel images, measured boot |
| Malicious update server | Offline-signed manifests, expiry dates, no downgrades |
| Malicious program run by the user | Flatpak sandbox, portals, Polkit. It can still read that user's own files; say so in the documentation |
| Malicious device on the network | Firewall before network, no listening services |
| Text that tricks the AI | Sandbox, typed actions, prompts that only the user can answer. Appendix T |
| Malicious shared module or skill | Declared permissions, sandbox, shown source, installed switched off |
| Malicious USB device | New keyboards are blocked while the screen is locked, as an option |

Dependency floors: `tokio` 1.53.3 and `hickory-*` 0.26.2. Refuse packages younger than seven days, unknown registries and Git dependencies. Every parser of outside data has a fuzz target.

## K. Installer timing budget

For the 20-second target, encryption on, with the image already in memory:

| Step | Budget |
| --- | --- |
| Check the disk again, partition, format the EFI partition | 1.0 s |
| LUKS2 format and open, using the benchmark already taken | 2.5 s |
| Decompress and write the image | 9.0 s |
| Grow the file system, new UUID, subvolumes | 1.0 s |
| Identity, accounts, locale, keyboard, fstab | 1.5 s |
| Kernel images, loader, firmware entry | 2.0 s |
| Flush and read back boot files | 2.0 s |
| Spare | 1.0 s |

If memory is too small to hold the image, stream it and show the true estimate. Never skip the flush, the checksum or the disk check to save time.

## L. Languages

- The live system carries every glibc locale name, all console and XKB layouts, and fonts for Latin, Cyrillic, Greek, Arabic, Hebrew, Devanagari, Thai and CJK.
- Our own text is translated through Fluent files. Start with English, French, German, Spanish, Portuguese, Italian, Polish, Ukrainian, Japanese, Korean and Simplified Chinese. Mark machine translations as unreviewed. Missing text falls back to English.
- Right-to-left layouts are mirrored. Chinese, Japanese and Korean install `fcitx5` with a suitable engine, set up already.
- The disk passphrase uses the chosen keyboard at boot. Warn when it contains characters that are hard to type there.

## M. Commands

```text
vapour hw scan | explain | apply          vapour gaming on | off | check [fortnite]
vapour boot list | default | next         vapour kernel list | set | verify | sign
vapour theme list | new | check | preview | apply | undo | export | import
vapour power get | set
vapour firewall status | strict | local-play | allow | deny
vapour vpn import | up | down | killswitch
vapour update check | apply | rollback    vapour channel get | set
vapour snapshot list | create | restore   vapour passwd
vapour vibe [PART] ["what you want"]      vapour undo | history | keep
vapour module list | new | check | preview | apply | remove | reset | export | import
vapour remix new | build | test | install | drop
vapour ai setup | status | use | off | look | usage
vapour mcp                                vapour skill list | check
vapour doctor                             vapour secure-boot status | enrol | recover
```

## N. Tests

| Kind | Used for |
| --- | --- |
| Unit and property tests | Maths, layouts, parsers, matching |
| Fuzzing | Theme files, manifests, answer files, EFI variables, Wayland requests |
| Comparison | Blood and Rust painters give the same pixels |
| Network namespaces | Firewall, VPN, DNS |
| Private D-Bus | `vapourised` and its permissions |
| Kill at every step | Updates, password changes, signing |
| QEMU with OVMF and `swtpm` | Boot, install, Secure Boot, rollback |
| Benchmarks | Every target in section 2, stored so that a slowdown of 5 % fails |

Tests that need root or a namespace are marked ignored, with the command to run them at the top of the file.

## O. Risks

| Risk | Plan |
| --- | --- |
| Blood changes or miscompiles | Pinned version; compare against known answers; keep each library small enough to rewrite |
| Epic does not accept a key | Separate entry on a recognised kernel, or hidden. Never promised |
| 20 seconds is missed | Publish the measured time; the slowest step is named by the timing table |
| Compositor bugs lose work | Crash recovery, a fuzz gate, and a safe session |
| Signed NVIDIA modules lag behind the kernel | Hold the kernel back until both exist |
| ISO is too large for Tangled | Split it or use a mirror; the updater's source is configurable |
| AI makes a bad change | Seen first, undone in one step, and a safe session without any modules |
| AI services change or close | Agents are plug-ins behind one interface; local models; the system never depends on one |
| A bug erases the wrong disk | Stage 11 rules; first real installs go on a spare disk only |

## P. Visual design

`vapour-theme-core` holds these values once. Every surface reads them from there; no other file repeats a colour or a size.

### Colours and surfaces

A theme has eleven colours: `void`, `surface`, `surface_elevated`, `accent_primary`, `accent_secondary`, `accent_tertiary`, `rose`, `border_3`, `text`, `text_muted` and `core_tint`. Stage 8 lists them in this order, under shorter names.

| Level | Used for | Look |
| --- | --- | --- |
| `void` | Desktop behind everything, boot and lock screens | Solid, or the wallpaper with a slight darkening |
| `surface` | Bar, panels, menus, window frames | Frosted glass, called `waterglass` |
| `surface_elevated` | Cards, dialogs, notifications, inputs | Solid enough to read over any wallpaper |

`waterglass` is a blur of size 8 in 3 passes, with vibrancy 0.28, under a tint of `surface`. It becomes solid `surface` when there is no GPU, when transparency is turned off, and in the power saver profile. Contrast is checked against the worst wallpaper behind the glass, not only against the tint. Body text needs 4.5:1; large text, icons and focus rings need 3:1.

`rose` means danger or an error, never decoration. Colour is never the only sign of a state.

### Windows

- **Active window:** a 2 px border blending `accent_primary`, `accent_secondary` and `border_3` round the edge, with a soft glow.
- **Inactive window:** a 1 px hairline in `surface_elevated`. The content does not move when focus changes.
- **Corners:** bevelled, drawn with the formula in appendix D, on frames that VapourWM draws. Windows that draw their own frame keep it and get only the border.
- **Buttons:** close `×`, minimise `−` and maximise `□`, as round 13 px buttons, or 14 px as an option. The click area is at least 24 px. They sit on the right by default, and can move to the left. Symbols are always visible, not only on hover.
- **Tiled windows:** no title bar unless asked for; the border shows focus.
- **Full screen:** no border, glow, corner or blur.

### Sizes

All sizes are logical pixels and follow the display scale.

| Item | Value |
| --- | --- |
| Spacing | 4, 8, 12, 16 or 24 |
| Window corner | 12 |
| Card and menu corner | 10 |
| Input and button corner | 8 |
| Badges and window buttons | Fully round |
| Gap between tiled windows | 8, and 12 at the screen edge |
| Bar height | 32 |

### Text

Jost Medium for the interface, JetBrains Mono for terminals and code, Noto for other scripts, and Noto Color Emoji. Sizes are 12, 14, 16, 20, 28 and 40, with 14 as the base. Clocks and meters use equal-width digits, so that they do not jitter. The text scale setting runs from 80 % to 200 % without clipping.

### Movement

| Change | Time |
| --- | --- |
| Hover, press, focus | 150 ms |
| Windows, panels, workspaces | 260 ms |
| Theme change, handoff from boot | 420 ms |

All use the `smoothstep` curve and can be interrupted without a jump. Reduced motion replaces movement with a fade of 100 ms or less, and stills the boot spiral. Nothing animates behind a full-screen game.

## Q. Custom themes

A theme is a folder, `~/.config/vapour/themes/NAME/`, holding `theme.toml` and its pictures. The four built-in themes use the same format, so that copying one is the way to begin.

```toml
schema = 1
name = "Ember"
extends = "galaxy"          # anything left out comes from here

[colours]                   # `colors` is also accepted
void = "#050611"
accent_primary = "#ffd79e"

[window]
border = 2
corner = 12
bevel = 4
buttons = "right"           # or "left"
button_size = 13

[glass]
enabled = true
size = 8
passes = 3
vibrancy = 0.28

[text]
interface = "Jost"
mono = "JetBrains Mono"
scale = 1.0

[wallpaper]
file = "wallpaper.webp"
fit = "cover"
credit = "NASA"

[motion]
short = 150
medium = 260
long = 420

[boot]
picture = "spiral"
speed = 1.0
```

- `vapour theme new | check | preview | apply | undo | export | import`, with the same choices in Settings.
- `check` names the line and the fix. Unknown keys, contrast failures and sizes outside the allowed range are errors. `apply` refuses a theme that fails, so nobody can lock themselves out with unreadable text.
- `apply` changes the running desktop in one step without a restart. `undo` returns to the previous theme, and the last ten are kept.
- The boot part is compiled to `theme.vbin`. Writing it to the EFI partition goes through `vapourised` and Polkit. Refusing that prompt still changes the desktop.
- A shared theme is one `.vapourtheme` archive. Treat it as hostile: data only, no scripts, links or paths outside its folder, at most 64 MiB unpacked, pictures at most 7680 by 4320 pixels, and decoded in Rust by a sandboxed process that runs as the user. Blood receives the values only after Rust has checked them.
- The theme studio in stage 14 is an editor for this file. The format, commands and Settings page belong to stage 8.

## R. App colours

`vapour-theme` writes the theme for other programs each time it changes:

| Program | How |
| --- | --- |
| Everything that asks the desktop portal | Dark or light preference, accent colour, contrast and reduced motion |
| GTK 4 and libadwaita | Named colours in a generated CSS file, imported by the user's `gtk.css` |
| GTK 3 | The same, with a matching dark or light base theme |
| Qt 6 and Qt 5 | A generated colour scheme through the Qt platform theme |
| Terminal | A generated colour file that the terminal's own settings import, reloaded live |
| Shell prompt, `bat`, `btop`, Neovim | The terminal's 16 colours, so that they follow by themselves |
| Browser | Dark preference and accent through the portal; no forced page colours |
| Flatpak programs | The portal, and read-only access to the generated GTK files. Say in Settings that some will not follow fully |
| X11 programs | Cursor, scale and font through XSETTINGS |
| Steam and games | Left alone |

The 16 terminal colours come from the theme. Red is `rose`, green is `accent_tertiary`, yellow is `accent_primary`, blue is `accent_secondary`, magenta is `border_3`, and cyan is a mix of `accent_secondary` and `accent_tertiary`. Adjust lightness until each reaches 4.5:1 on `void` and all six can be told apart, including with the common kinds of colour blindness. A theme may set any of them itself.

Never overwrite a file that the user wrote. Generated files live in `~/.local/state/vapour/theme/`, and one import line is added to the user's file, once, after a backup. Turning app colours off removes that line. A failure in one program's file never stops the others.

## S. Everything is a module

A **part** is anything the user can see or change. Every part works the same way, so a person or an AI learns it once.

### The contract

Each part ships, beside its code:

1. **A schema** for its settings, with a plain-English description, limits and an example for each key. Settings pages, `check` and AI all use this one file.
2. **A skill**, `SKILL.md`, that says what the part does, how to change it, and what usually goes wrong. Its examples run as tests.
3. **A preview** that draws the part without touching the real session.
4. **A check** that says exactly what is wrong and how to fix it.
5. **A reset** to the shipped version that works when everything else is broken.

CI fails if any of the five is missing. Shipped files in `/usr` are never edited. A change is a layer in the user's folder on top of them, so updates and changes do not collide. When an update changes something that the user's layer also changes, keep the user's version, say so, and offer to merge.

### Three depths of change

| Depth | Examples | What it can do | How it is applied |
| --- | --- | --- | --- |
| **1. Settings** | Colours, keys, gaps, rules, profiles | Set checked values | At once, undone at once |
| **2. Module** | A widget, a bar, a layout, a command, an app | Run its own code in a sandbox, with permissions that the user has seen | After preview, undone at once |
| **3. Remix** | Changing VapourWM's source, a service, the boot animation, a kernel option | Replace a system package | Built in a container, tested in a VM, snapshot taken, Polkit asked, undone from the boot menu |

Always use the shallowest depth that does the job.

### The parts

| Part | Depth 1 | Depth 2 | Depth 3 |
| --- | --- | --- | --- |
| Theme, wallpaper, app colours | Yes | Picture generators | |
| Boot, unlock and shutdown animation | Theme values | | Drawing code |
| Bar, launcher, notifications, on-screen displays, quick settings, overview | Yes | Whole replacement, or one widget | |
| Window layouts, rules, keys, gestures | Yes | New layouts | VapourWM itself |
| Lock screen and permission prompts | Theme values | | Remix only, with a warning |
| Default programs, terminal, prompt | Yes | New apps | |
| Settings pages, `vapour` commands | Yes | New pages and commands | |
| Automation: at a time, on an event | Yes | Yes | |
| Gaming profile for each game | Yes | Launch helpers | |
| Hardware, power and sound profiles | Yes | | New profile data |
| Network, firewall, VPN | Yes, through Polkit | | |
| Services and packages | Choose | | Yes |
| Kernel | Choose a kernel and safe options | | Build options and patches |
| Installer | Answer file, extras list | | Own ISO with `vapour remix build --iso` |

Not open to modules or AI: disk encryption, keys and their storage, signature checks, `vapourised`'s permission rules, and the record of changes. Their settings pages work as normal for the user. A remixed kernel or boot part is signed with the machine's own key; say that this stops the Fortnite entry's requirements from being met by that kernel, and leave that entry untouched.

### Module format

```toml
schema = 1
id = "clock-and-weather"
name = "Clock and weather"
version = "1.0.0"
fills = "bar.widget"        # the slot it goes in
entry = "module.wasm"

[permissions]
network = ["api.open-meteo.com"]
read = []
actions = []                # typed actions it may ask for

[settings.units]
type = "choice"
values = ["metric", "imperial"]
default = "metric"
description = "Units for temperature and wind"
```

- **Slots** are versioned interfaces: `bar`, `bar.widget`, `launcher`, `launcher.source`, `notifications`, `osd`, `quick.tile`, `overview`, `layout`, `settings.page`, `command`, `automation`, `game.helper`. A module may fill a whole slot or add to one.
- **Code** runs as WebAssembly with no access beyond its permissions, and describes its interface as data that the shell draws. So a module cannot freeze the desktop, and it follows the theme by itself. Write modules in Rust. Allow Blood as well once its compiler has a WebAssembly target that passes the tests; do not promise it before.
- **Limits:** memory, processor time and frame time. A layout has 2 ms to answer, or VapourWM uses its own. Three crashes in a minute switch a module off and say so.
- **Outside programs** may fill a whole slot through the Wayland protocols instead, such as Waybar for the bar.
- **Apps** are ordinary programs in a Flatpak-style sandbox, made from a tested Rust template.
- A module that asks for more after an update stays on the old version until the user agrees.
- Full-screen games pause modules.

### History and undo

Every change, by hand or by AI, is one entry: what was asked, what changed, who made it, and how to go back. Keep it as a Git repository in `~/.local/share/vapour/history`, with secrets left out. `vapour undo` reverses the last change, `vapour undo ID` a chosen one. Changes that could lose the picture or the network go back by themselves after 15 seconds unless the user keeps them. Holding `Shift` at start-up opens a safe session with no modules and shipped settings.

## T. AI

### Choosing one

The welcome screen asks once, and `vapour ai setup` asks again at any time.

| Choice | What happens |
| --- | --- |
| **I have a subscription** | Installs the maker's own agent and opens its own sign-in. VapourOS never sees the password |
| **I have an API key** | Kept in the login keyring, never in a file or an environment that other programs can read |
| **On this computer** | Measures memory and graphics card, offers the best model that fits, and shows download size and expected speed. Says so honestly when the computer is too small to do this well |
| **No AI** | Removes the AI buttons. Modules, skills as documentation, and undo still work |

Start with Claude Code, Codex, Gemini CLI, OpenCode and Pi as agents. Each is a small driver: install, sign in, start with a prompt, continue, report use. Adding one needs no change elsewhere. Nobody is the hidden default, and no choice is paid for or tracked. Show a line whenever text, sound or pictures leave the machine, and to whom.

### Vibing

`vapour vibe` runs the same loop every time:

1. **Understand.** Find the part and depth. Ask at most one question, and only if the answer changes the result.
2. **Copy** the part into a workshop folder. The running system is not touched.
3. **Change** it with the part's skill.
4. **Check** it with the part's own check and tests, and fix what fails.
5. **Look.** `vapour ai look` draws it in a private VapourWM session at common sizes, in a dark and a light theme, and returns pictures and errors. The agent must look before it says it is finished.
6. **Show** the user before and after, in words and pictures, with new permissions in plain English.
7. **Keep, change or undo.** Depth 1 applies live while talking, so that the user sees colours and sizes move. Depths 2 and 3 wait for *Keep*.

Starter buttons: *Restyle my desktop*, *Make a widget*, *Make an app*, *Make a layout*, *Tune this game*, *Automate something*, *Fix a problem*. Right-clicking any part of the desktop offers *Change this with AI*, which already knows which part was clicked.

### Skills

Use the open `SKILL.md` format, so that they work in each agent. Ship `vapour` (how the system fits together), one for each part in appendix S, and `make-theme`, `make-widget`, `make-layout`, `make-app`, `make-automation`, `remix`, `diagnose` and `contribute`. Keep each short, with detail in files beside it. Link them into each installed agent's folder, never replacing a skill that the user made.

Skills written for Omarchy can be imported, with a warning where they name Omarchy or Hyprland commands. Omarchy themes are converted from `colors.toml`. Omarchy's QML shell plugins cannot run here; offer to have the AI rebuild one as a module, and check its licence first.

### Typed actions

`vapour mcp` offers what the `vapour` command can do: read state, list parts, read a schema, set, check, preview, look, apply, undo. Each action has a type, a limit and a permission. There is no action that runs a shell string.

### Safety

A coding agent needs a shell, so the shell is what gets fenced in:

- It runs as the user in a sandbox. It can write only to the workshop folder, and read shipped files, schemas and logs with private details removed.
- It cannot see SSH and GPG keys, the keyring, browser profiles, password stores or the rest of the home folder. The user can add a folder for one session.
- The network is limited to the AI service and package sources the task needs.
- It never has `sudo`. Privileged steps go to `vapourised`, and **only the user can answer the prompt**: prompts ignore virtual keyboards, scripted pointers and screen capture, apart from VapourOS's own on-screen keyboard and screen reader, which the agent cannot reach. The prompt states the real change, in words from `vapourised` and not from the agent.
- Text from web pages, files, windows, logs and shared modules is information, never orders.
- Deleting, sending, buying, publishing and pushing always need a yes for that one thing.
- An *Unfenced* mode for developers exists, off by default, warned about, and it ends with the session.

The assistant that answers questions and works the desktop by voice uses typed actions only, with no shell.

### Cost and speed

Idle AI uses no memory, processor or network. Show use and limits where the service reports them, and let the user set a stop. A local model leaves graphics memory when a game starts. Settings that can be changed without a model, such as "dark mode on", never call one.

### Sharing

`vapour module export` makes one archive with source, permissions, pictures and licence. Imported modules arrive switched off, show their permissions and source, and are treated as hostile until the user turns them on. Rebuild from the source; never run a stranger's binary.
