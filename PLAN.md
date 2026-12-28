# VapourOS: the complete plan

**VapourOS** is a gaming-first desktop Linux distribution in **Blood and Rust**. This document takes it from an empty repository to an ISO that installs and boots. It is the single source of truth: the first part says what to build, in which order and how to prove it, and the second part is the technical specification.

The engineer reading this works through every stage in order without stopping to ask questions. "I" and "me" mean the owner.

## 0. Settings

| Setting | Value |
| --- | --- |
| Repository | `shaddickdev.tngl.sh/VapourOS` on Tangled, the one this file is in. Push to its `origin`, branch `main` |
| GitHub | not used until the owner says the ISO is ready to release there |
| Base | Arch Linux packages, x86-64 UEFI only |
| Languages | Rust for the system; Rust and Blood for the desktop environment; Linux itself stays C |
| Licence and spelling | MIT, British English |

**Earlier code is not used.** Build everything from this document alone. Do not look for, copy from or change any older VapourOS code that may be on this machine.

## 1. How to work without stopping

1. **Never ask me a question.** Take the default given here. If there is none, choose the simplest option that meets the stage's gate and record it in `docs/decisions.md`.
2. **Keep state on disk.** Maintain `.vapour/state.md` (current stage, last passing gate, next exact step, blocked items; 80 lines at most). Update it before every commit. On any start, restart or context reset, read it first and carry on from there.
3. **A stage is done only when its gate passes.** Run the gate, paste the real result into `docs/progress.md`, commit, push, begin the next stage in the same turn.
4. **When something is blocked**, try three different approaches. Then write it under *Blocked* in `state.md` with the exact error and what I would have to do, leave the feature out of the build, and go on to the next item. Never fake a result, weaken a test or commit a stub to get past a gate.
5. **Do not end your turn** between stages. End only when stage 15 passes, or when every remaining item is under *Blocked*.
6. Write the code new, from this document. Prefer a well-kept library that meets appendix W to writing the same thing again.
7. **A gate never waits for a later stage.** Where it needs a part that does not exist yet, use the small stand-in that the stage names, and run that check again with the real part when it is built. The table in appendix N lists these second runs. A stage is not reopened for anything else.
8. Where a stage says that earlier ones must pass, an item under *Blocked* counts as finished.
9. Work directly on small commits. Only use sub-agents for pieces that touch no common files, each in its own worktree.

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

- 15 GB of memory, 12 threads. Set `CARGO_BUILD_JOBS=8`; do not run two large builds together.
- `/tmp` is a small memory disk. Put images, logs and VM files in `target/tmp`.
- Rootless `podman`, QEMU with KVM, OVMF, `swtpm`, `clang` and `xorriso` work. There is no `pacstrap` on the host; use a pinned `archlinux:base-devel` container with `--privileged` and a named volume.
- In a rootless container `pacstrap` cannot mount `/dev`. Change its `chroot_setup` to `unshare_setup` inside the container only.
- Blood 0.0.25 may already be unpacked at `~/.cache/vapour-blood/0.0.25`. Otherwise download `blood-0.0.25-linux-x86_64.tar.gz` from <https://github.com/anomalyco/blood/releases/tag/v0.0.25> and check its SHA-256: `0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84`. Put it on `PATH`, and read `share/skill/SKILL.md` and `share/skill/references/traps.md` in it before writing Blood.
- `wasm2c`, needed in stage 4, is part of WABT and is not installed. Download `wabt-1.0.42-linux-x64.tar.gz` from <https://github.com/WebAssembly/wabt/releases/tag/1.0.42>, check its SHA-256: `84895407a6bbb80e918f33b16b2fb2206021c150b6bc9ff6f761263a745ab131`, and unpack it under `~/.cache/vapour-wabt/1.0.42`. The trial in appendix U did not record its version, so repeat the pixel comparison with this one.

## 2. What finished looks like

A person downloads one ISO, starts any 64-bit UEFI desktop or laptop from it, answers a few questions, and is at a themed desktop with working graphics, Wi-Fi, sound and controllers, able to install Steam and play. No terminal is needed at any point.

**The look is one living painting** that runs from the first moment of starting, through unlocking, the desktop and the lock screen, to shutdown and back through a restart. Appendix Y is the design.

From then on they can change any part by describing it to an AI they choose, see the result before keeping it, and undo it. **AI runs through the whole desktop** for those who want it: in text boxes, search, files, sound, pictures and settings, and not only as an agent in a window. Appendix X is the design. The system is complete and works just as well with no AI at all.

| Target | How it is measured |
| --- | --- |
| **Install in 20 seconds or less** | From pressing *Install* to *Remove the media*, encryption on, NVMe that writes 3 GB/s, 16 GB of memory. Measure in QEMU on a memory-backed disk, and print a time for each step |
| Slower hardware | No fixed promise. SATA SSD and USB 2.0 times are measured and published honestly |
| Boot to desktop | 8 seconds or less after the firmware, without the passphrase wait |
| Picture from first painted frame to desktop | One animation with no black frame, text or jump in the QEMU recording. On real machines, a graphics driver may still blank a monitor once; appendix U hides it |
| Anti-cheat | Every requirement that Epic publishes is met by the default boot on hardware that has the parts for it |
| Idle memory at the desktop | 900 MB or less |
| Root image, compressed | 1.6 GB or less |

20 seconds covers writing the disk. It does not cover typing, firmware start-up or downloading games. If a target is missed, publish the real figure and the slowest step. Do not change what is measured.

**Encryption is always on.** VapourOS has no unencrypted install. A PIN of at least four digits opens the computer, and there is a lock screen but never a login greeter. Appendix D has the rules.

## 3. Blood and Rust

The line between them is simple: **the system is Rust. The environment that people see is Rust and Blood.**

| Layer | Language | Parts |
| --- | --- | --- |
| **System**: everything that works without a screen | Rust only | Loader, disk unlocking, hardware scan and matching, `vapourised`, the `vapour` command, network, firewall, updates, snapshots, signing, ISO writer, installer engine, module registry, `vapour-assist`, AI sandbox |
| **Environment**: everything that is seen or arranged | Rust and Blood | VapourWC, shell, settings, lock screen, installer screens, themes, animation |

**In the environment, Blood owns** pure computation on trusted data, built as static libraries with C exports and called from thin Rust wrappers:

- `blood/paint`: the painted scenes: every frame of starting, unlocking, restarting and shutting down, and the desktop's picture until the graphics card takes over
- `blood/layout`: VapourWC's tiling, floating, scrolling and snapping geometry, window-rule matching, and animation curves
- `blood/theme`: palettes, contrast checks and theme compilation

**In the environment, Rust owns** the rest: Wayland protocols, input, rendering, windows, focus, and anything with privilege, secrets or outside data.

The painter is the one place where Blood runs before the desktop. It only draws pixels there: Rust programs own the screen, the keyboard and the secret, and the boot works without it. No system part may need Blood in order to work.

Blood is not optional in the environment: every build and CI job installs the pinned toolchain.

The reason, so that you do not reverse it: Blood is pre-alpha, has no UEFI or `no_std` target, its cryptography is unaudited, and its ownership checker still accepts some unsafe programs. Blood can still paint inside the loader, by way of WebAssembly: appendix U shows how, and that it was tried.

**Linux itself stays C.** `linux-vapour` is a configured, patched and signed Linux kernel, not a rewrite.

Appendix W sets the standard for code quality and memory safety.

Rust rules: pinned stable toolchain, edition 2024, `--locked`, no `unwrap`, `expect`, `panic!`, `todo!` or unchecked indexing, a `// SAFETY:` line on every `unsafe` block, secrets in `Zeroizing`, external programs started with argument lists and never a shell string, a timeout on every IPC and network call. Shell is allowed only in `PKGBUILD`, ALPM hooks and CI. Errors carry `VAPOUR-E####` codes: 1xxx toolchain, 2xxx boot, 3xxx kernel, hardware and security, 4xxx desktop, 5xxx release.

## 4. Stages

### Stage 1: Repository and CI

- Check that `origin` accepts a push. If it does not, record that, keep committing locally, and retry at each stage.
- `AGENTS.md` is already the short form of this plan and says which appendices each stage needs. Add the real build and test commands to it once they exist, and keep it true. `CLAUDE.md` and `GEMINI.md` only point to it.
- Set up the layout in appendix A: the workspace, the lints in appendix W, and a first small crate and Blood library, each with a test, so that every check has something real to run on.
- Write `.tangled/workflows/*.yml` for Spindle. Read <https://docs.tangled.org/spindles> first: workflows match on `when`, choose an `engine`, and list `steps`. Cover formatting, lints, tests, Blood check, lint and test, licences, advisories and the UEFI loader. Provide the same thing locally as `cargo xtask verify`, which is the gate if hosted CI is unavailable.

**Gate:** `cargo xtask verify` passes from a clean clone, and fails when a test, a lint or the Blood check is broken on purpose.

### Stage 2: The kernel, `linux-vapour`

- Base on the current CachyOS stable patch set, version and hash pinned. Clang ThinLTO, 1000 Hz, full preemption, BORE or EEVDF with `sched_ext`, `ntsync`, HDR and VRR support, the firmware framebuffer driver (`efidrm`, or `simpledrm` in kernels that still have it), and deferred console takeover.
- Two builds: `x86-64-v3` and baseline `x86-64`. The installer picks by CPU.
- Security settings: module signatures enforced, `lockdown=integrity`, BPF LSM, IOMMU on without passthrough, `kexec` off.
- Signed out-of-tree modules as prebuilt packages: NVIDIA open, `xone` or `xpadneo`, and any Wi-Fi driver that mainline lacks. No DKMS on users' machines. These load only with `linux-vapour`. The recognised kernel accepts only its maker's modules, so when a device needs one of ours, say so and let the user choose.
- **`linux-vapour` is always signed by VapourOS**, both the kernel and every module, as *How `linux-vapour` is signed* in appendix V says. No build of it is ever packaged unsigned, test builds included; those use a throwaway key whose name contains `TEST`.
- Always install Arch's `linux-lts` as a fallback entry.

Also build the first **test image** here with `vapour-media`: a small root, an initramfs and a boot partition, from pinned packages. Every later stage adds to this one image and tests in it. By stage 11 it is the image that the installer writes, so there is never a second, different system.

**Gate:** the test image builds from pinned packages, both kernels boot in QEMU to a shell, an unsigned module and one signed by another key are refused, and `sched_ext` loads a scheduler. `sbverify` accepts the signature on both builds of `linux-vapour`, and packaging fails when a signature is missing or a byte has changed.

### Stage 3: Hardware, set up by itself

`vapour-hwscan` reads `sysfs`, never wakes a sleeping graphics card, runs in under one second, in the live system and again on every boot, and applies profiles through `vapourised`. Until stage 5 has built that, `vapour-hwscan --plan` prints what it would change, and the gate tests the plan.

- **CPU:** vendor, instruction level, hybrid cores, X3D cache. Sets microcode, `amd-pstate-epp` or `intel_pstate`, and a `sched_ext` scheduler to match.
- **GPU:** AMD with RADV, Intel with ANV, NVIDIA open modules for Turing and newer, and NVK or the legacy driver for older cards. Hybrid laptops render the desktop on the integrated GPU and games on the discrete one, which sleeps when idle.
- **Desktop or laptop:** decided from chassis type, battery and lid. Laptops get power saving, lid and suspend handling, battery charge limits where supported, brightness and touchpad gestures. Desktops get the performance profile and no idle suspend by default.
- **Wi-Fi:** internal and USB, working in the installer without a cable. Ship `linux-firmware`, mainline `mt76`, `rtw88`, `rtw89`, `ath` and `iwlwifi`, and `usb_modeswitch` rules for dongles that first appear as a CD drive. Name the chip on screen when it is unsupported.
- **Controllers:** Xbox, DualShock, DualSense, Switch Pro, 8BitDo and Steam controllers by USB, Bluetooth and dongle, with udev rules, rumble and battery level.
- **Peripherals:** `libinput` profiles, high polling-rate mice, tablets, webcams, printers, Bluetooth audio, firmware updates through `fwupd`.

**Gate:** recorded sysfs trees for at least 25 real machine types give the expected profile in tests, a full scan takes under one second, and QEMU finds its GPU, network and USB controller.

### Stage 4: One painted animation, from boot to desktop

No GRUB, Plymouth, login greeter or console text. Appendix U is the specification.

- One Blood painter, `blood/paint`, draws every frame in every place: loader, initramfs, desktop, shutdown and restart.
- What it paints is the theme's scene, from appendix Y: Galaxy, Organic, Monet or Turner. All four are built here.
- Two boot paths look the same to the user: the **recognised path**, which anti-cheat accepts and which is the default where the hardware allows, and the **own path**, with `vapour-loader` and `linux-vapour`. Appendix V explains why there are two.
- `vapour-splashd` in the initramfs starts from the firmware's own logo, carries the animation through the graphics driver's start, asks for the PIN or passphrase inside the picture, and hands the live screen to VapourWC.
- The unlock prompt and the lock screen are one design, drawn by the same painter. Unlocking the disk also signs in, so with one account the PIN is typed once and the desktop opens. With several, each person then unlocks their own account.
- Three kinds of restart, using the lightest that will do: restart a part, restart everything but the kernel, or restart the machine.
- If anything in the picture fails, the machine still boots, and shows a plain prompt.
- VapourWC does not exist yet. Write `vapour-kms --stand-in-desktop`, a test program of a few hundred lines that takes the screen by the same steps and draws the same frames. It never ships.
- Test the recognised path here with Secure Boot off. Stage 10 repeats it with Secure Boot on.

**Gate:**

1. The painter gives the same pixels as native code, WebAssembly and firmware code, at every size, for every frame of the default timeline.
2. A recording in QEMU of each path shows no black frame, no text and no jump between any two frames from the first painted one to the stand-in desktop.
3. The PIN and the passphrase work with a US, UK, French and German keyboard. A PIN also works from the number pad, and with the French number row without `Shift`.
4. The kernel-keeping restart keeps the picture moving throughout, and the disk stays unlocked.
5. A full restart ends and begins on matching frames, with the same scene, seed and time, on both paths. All four scenes pass this and check 2.
6. Damaging the theme, the painter and the default kernel each still leads to a working boot. Stage 10 adds the TPM state.

### Stage 5: `vapourised` and the `vapour` command

- `vapourised` is the only privileged daemon: a D-Bus service behind Polkit, covering hardware profiles, power, themes on the boot partition, firewall, VPN, snapshots and updates.
- `vapour`: `hw`, `boot`, `theme`, `power`, `gaming`, `firewall`, `vpn`, `kernel`, `update`, `channel`, `passwd`, `snapshot`, `doctor`. Every command has `--json`. Install `vapor` as an alias.
- `vapour doctor` explains in plain English what is wrong and offers the fix.
- Build the module registry, change history and undo from appendix S now, because every later stage uses them. From here on, **a part is not finished until it has its schema, skill, preview, check, reset and AI card**.

**Gate:** every command whose part exists is tested against a real daemon on a private bus, and an unauthorised caller is refused. A sample module can be added, checked, previewed, applied, undone and removed. The hardware profiles from stage 3 are applied and undone.

### Stage 6: Firewall and network

Defaults follow Chris Titus Tech's linutil baseline, written as native `nftables` through `vapour-fw`:

- deny incoming, allow outgoing, allow replies and loopback
- limit `22/tcp`, refusing an address after 6 new connections in 30 seconds
- allow `80/tcp` and `443/tcp`
- the same for IPv4 and IPv6, active before the network comes up

Add two switches: **Strict**, which closes 22, 80 and 443 as few desktops serve anything, and **Local play**, which opens Steam Remote Play and LAN discovery on private networks only. No SSH server runs by default. Include WireGuard import with a kill switch, and encrypted DNS as an option.

**Gate:** network-namespace tests prove each rule allows and blocks what it should on both IP versions, including after a restart of the service.

### Stage 7: VapourWC

VapourWC is our own Wayland compositor, written in Rust on Smithay, **with its own window manager inside**. It is not a fork of another compositor, and no outside window manager runs on it.

| Part | Crate | Job |
| --- | --- | --- |
| Compositor | `vapour-wc` | Uses Smithay for Wayland protocols, input, screens and rendering |
| Window manager | `vapour-wm` | Decides where windows go: workspaces, focus, layouts, rules, scratchpad. Ours alone; it does not use Smithay |
| Layout arithmetic | `blood/layout` | Works out the rectangles for the window manager |

Read appendix E and [docs/research/wayland.md](docs/research/wayland.md) first. Build it in this order, and keep each step working and tested before the next:

1. **A window on a nested screen:** `xdg_shell`, keyboard and pointer, running inside another desktop. Study `smallvil`, then `anvil`.
2. **The window manager:** `vapour-wm` and `blood/layout`, with tests that need no display.
3. **A real screen in QEMU:** DRM, libinput, libseat, the frame loop, hotplug, `vapour-display` from appendix Z, and the handover from the painted scene.
4. **A usable desktop:** layer shell, session lock, clipboard, input methods, capture, fractional scaling, `xwayland-satellite`.
5. **Games:** explicit sync, direct scanout, VRR and 10-bit, then tearing.
6. **HDR and colour management**, last, as Smithay has neither. If it is blocked, leave it out by the rule in section 1 and finish the stage.

It must have:

- Tiling, floating, monocle and scrolling layouts per workspace, scratchpad, window rules, picture in picture.
- Explicit sync, direct scanout, tearing for games that ask, VRR, HDR and 10-bit, fractional scaling, per-output refresh rates, hotplug.
- Pointer lock, relative motion, input methods, tablets, touch and gestures.
- Screen and window capture through its own desktop portal for Discord, OBS and browsers.
- `xwayland-satellite` for X11 programs. Steam and Proton must work on it.
- Layouts can be added as modules, and the desktop parts are filled through the slots in appendix S.
- Session lock that stays locked if the locker crashes. Configuration that reloads live and never drops windows on a mistake.
- When a game is full screen: no animations, blur or notifications, and nothing between it and the display.
- The hooks that appendix X needs: the selection and focused program, given only when the person asks, and a list of windows and boxes that are never read. VapourWC enforces that list.

**Gate:** protocol conformance tests pass, a client cannot crash it in a one-hour fuzz run, and input-to-frame latency for a full-screen client is within 1 ms of `gamescope` in the same VM. The boot recordings from stage 4 pass again with VapourWC in place of the stand-in.

### Stage 8: Desktop shell and settings

- Bar, launcher, notifications, quick settings, on-screen displays, screenshots and annotation, clipboard history, Polkit prompt, source picker for screen sharing, lock screen.
- **The toolkit is Slint**, used as appendix P says. Build `vapour-ui`, which joins it to Wayland, before any part of the shell.
- **`vapour-scene`**, the living painting behind the desktop, and the material rules in appendix Y.
- The display page and panel from appendix Z.
- One settings program for display, sound, network, Bluetooth, input, language, power, themes, firewall, gaming, updates and snapshots. A change that could lose the picture reverts after 15 seconds without confirmation.
- Leave the places for AI that appendix X lists, such as extra launcher results, actions on a selection and the mark in the bar. They stay hidden until stage 13, and every part is finished and tested without them.
- Each of these is a module in a slot, and none has private access that a replacement could not have, apart from the lock screen and permission prompts.
- Keyboard-first in the way of Omarchy, with everything also reachable by mouse and by controller. Contrast meets WCAG AA; screen-reader labels and reduced motion are included.
- Defaults: a GPU terminal, file manager, browser, media player, Flathub, PipeWire, and fonts that cover CJK and emoji.
- Four themes, applied everywhere from loader to lock screen. `void / surface / raised / primary / secondary / tertiary / rose / border / text / muted / core`:
  - **galaxy** (default): `050611 0d1126 151b3a ffd79e 96b6ff 74e0d8 ff7294 c49bff f4f6ff a8b2d8 d94e34`
  - **organic**: `050d0a 0b1a14 132920 6ee7a8 f2c96b 4ecdc4 f27c85 98f5c4 eefaf3 9ec2b0 c97a32`
  - **monet**: `070917 0f152e 192246 66e6ff c08cff 7cf5d4 ff7aa8 8bb8ff eef5ff a2b4d9 8d6cff`
  - **turner**: `0f0708 1c0e11 2b161b ffa857 ff6b7a ffd28a ff5468 ff8766 fff4ec d4aba3 c83e2b`
- The wallpaper of each theme is its painted scene. Public-domain NASA photographs, pinned by ID and hash and credited, can be chosen instead.
- Build the look in appendix P, custom themes in appendix Q and app colours in appendix R. These are requirements, not suggestions; do not invent a different style.

**Gate:** screenshots of every surface in every theme are reviewed by you for clipping, contrast and alignment. The first frame of `vapour-scene` matches the painter's last one, nothing is drawn behind a full-screen program, and the contrast check passes at 20 moments of each scene. The screen reader reads every surface, and right-to-left layouts are mirrored. The whole desktop can be used by keyboard alone in a scripted test. A copied theme can be edited, checked, applied, undone, exported and imported, and hostile theme archives are refused. A GTK 4, GTK 3 and Qt 6 program and the terminal all change colour with the theme, and files the user wrote survive.

### Stage 9: Gaming

- **One button installs the lot**, offered in the welcome screen: Steam, GE-Proton (GloriousEggroll), `umu-launcher`, Heroic for Epic and GOG, Lutris, `gamescope`, MangoHud, `gamemode`, `vkBasalt`, and 32-bit graphics libraries. GE-Proton is kept up to date and set as Steam's default.
- `vapour gaming on` runs automatically with a game: performance governor, GPU power profile, `sched_ext` gaming scheduler, no idle or sleep, notifications off. All of it is undone when the game ends or crashes.
- Sensible kernel settings in the manner of CachyOS and Nobara: `vm.max_map_count`, `ntsync`, split-lock mitigation, zram with zstd, I/O schedulers per device type, higher file limits. Document the reason for each, and drop any that a benchmark here does not support.
- Shader cache on disk with its own Btrfs subvolume, a couch mode that starts Steam Big Picture in `gamescope`, and controller navigation for the shell.
- `vapour gaming check` says what works on this machine and why something does not.

**Gate:** in a VM, Steam starts and reaches its sign-in screen, a free Vulkan test program runs under GE-Proton through `umu`, a virtual controller drives it, and all settings are restored after the program is killed. The VM may draw with the processor, as this proves that the parts work together and not that they are fast. Speed on real graphics cards goes under *not tested*, with a script for me to run.

### Stage 10: Secure Boot and anti-cheat as standard

Appendix V is the specification.

- **Ready for anti-cheat by default.** On hardware with TPM 2.0 and an IOMMU, the normal boot meets every requirement in Epic's list. The user does not have to restart into something else to play.
- That needs a kernel and boot manager signed by a key that Epic recognises. Until VapourOS has one, the default boot uses CachyOS's signed `systemd-boot` and `linux-cachyos-eac`, unmodified. `linux-vapour` is one choice away.
- `linux-vapour` carries the VapourOS signature, which `vapour-sign` checks before the machine's own key signs the finished boot image.
- The machine's own keys sign everything else that starts from the boot partition, apart from the recognised path. Never use Machine Owner Keys, as Epic refuses a machine with an unknown one.
- `vapour secure-boot enrol` guides the user through the one visit to the firmware settings that nobody can automate, and carries on by itself afterwards.
- `vapour gaming check anticheat` tests each requirement and explains each failure with its fix. It reports facts. It never says that a game will certainly run.
- Prepare, for me to send, the request for our own key and the shim review.

**Gate:** in QEMU with Secure Boot and `swtpm`:

1. Enrolment works from Setup Mode and from an existing setup, and keeps Microsoft's certificates.
2. The default boot passes our check for all eight requirements, and each one switched off in turn is reported correctly.
3. A changed kernel, an unsigned module and a file signed by a removed key are all refused. `vapour-sign` refuses to wrap a `linux-vapour` without a valid VapourOS signature, one signed by a `TEST` key on a release system, and one on the list of withdrawn kernels.
4. No tool of ours ever signs or alters a file from the recognised path, including during updates.
5. The disk unlocks by TPM and PIN on both paths, and a changed initramfs makes it ask for the recovery key with a warning. After too many wrong PINs the TPM locks, the prompt says for how long, and the recovery key still works.
6. Damaged TPM state still leads to a working boot, a changed kernel option on the recognised path makes the TPM refuse the key, and the stage 4 recordings pass again with Secure Boot on.

Fortnite itself needs an Epic account and a real computer. List it under *not tested* with steps for me to try.

### Stage 11: The installer

Design for speed: do everything possible before the user presses *Install*.

- The image is checked and read into memory while the user answers questions. Disk encryption is benchmarked at the same time.
- Screens: **language** first, chosen from a list written in each language, then **keyboard** with a box to try it in, region, time zone and formats, Wi-Fi, name, password and PIN, disk, recovery key, extras, summary. Encryption is stated, not offered as a choice. Region and keyboard are guessed from the language, and always editable. Complex scripts and input methods work in the installer.
- Works with keyboard, mouse, touch and controller. Unattended installation from an answer file.
- The write itself: partition, LUKS2, then stream the prebuilt Btrfs image with parallel decompression, large aligned writes and direct I/O, skipping empty blocks. Then set identity, fstab, locale and boot entries. No package manager runs.
- Slow, optional work, such as Steam and language packs, happens after the first login, in the background, with progress shown.
- Offer to install beside another system. Never select a disk by default.

Disk safety comes before speed. Prove these rules: identify a disk by serial number and size as well as its path, check again immediately before the first write, refuse the installation media and mounted disks, and require the disk's name to be confirmed.

**Gate:** in QEMU, an install finishes and boots with a TPM and PIN and with a passphrase alone, on NVMe, SATA and virtio, in three languages including one non-Latin, and beside an existing system. Nothing but the EFI partition can be read from the disk without unlocking it, and no answer file can turn encryption off. Swapping disks between choice and write is refused. Pulling power at 20 random moments never damages another disk. The measured time is in the table of section 2.

### Stage 12: Updates, recovery and the USB creator

- `vapour update` reads a manifest signed with Ed25519, downloads only what changed, takes a Btrfs snapshot, writes to the spare kernel slot, and restarts only when needed. A failed boot goes back by itself.
- Channels `stable`, `rc` and `edge`. Expired manifests are reported, so nobody can hide an update silently. Arch packages update through the same snapshot and signing path.
- The update source is configurable: Tangled by default. A second source, such as GitHub Releases, can be switched on later without a code change, and is off now.
- `vapour-usb`, the USB creator, from appendix Z. It shares the signature checks of the updater and the disk rules of the installer.
- A recovery entry can roll back, repair the boot partition, reset a forgotten setting and collect logs without the network.

**Gate:** killing an update at 100 random points always leaves a system that boots, a forged, old or expired manifest is refused, and rollback works from the loader. In QEMU, the USB creator writes a virtual stick that boots, refuses every disk of the running system, and notices a changed byte when reading back.

### Stage 13: AI throughout the desktop

First comes setup, then two halves, built in this order. **Everyday AI** helps with what the person is already doing, and appendix X is the specification. **Vibing** changes the system: a person says what they want, sees it, keeps it or undoes it, and appendix T is the specification.

**Setup:**

- **Setup in under two minutes** from the welcome screen: sign in with a subscription, paste a key, use a model on this computer, or choose *No AI*. Nothing is installed, sent or running until one is chosen.

**Everyday AI:**

- **`vapour-assist`**, the one way from everyday AI to a model, with its tasks, permissions and log, and the interface for apps.
- **Text and selection:** `Super+I` in any text box, and actions on any selected text or part of the screen.
- **Search:** files by name and full text without AI, and by meaning with it. Plain sentences in the launcher and Settings.
- **Sound and sight:** dictation, on this computer by default, captions, reading aloud, text from pictures, descriptions for screen readers. The microphone is off until asked for, and always off on the lock and disk screens.
- The remaining places in appendix X, each one a module.

**Vibing:**

- **`vapour vibe`**, also on `Super+A` and in the launcher: describe a change to any part in appendix S, by typing or speaking.
- **Skills** for every part, shipped with the system and linked into every supported agent.
- **`vapour mcp`**, which gives any agent the same typed actions as the `vapour` command, with the same permission checks.
- **Look, test, keep or undo:** the agent sees its work in a private VapourWC session before the user is asked to keep it.
- **Fix it:** `vapour doctor`, a crash notice and a failed update each offer *Ask AI*, with the facts already collected and private details removed.

**Gate:** using a scripted stand-in for the model unless a check says otherwise, so that tests need no account:

1. Setup works for a subscription, a key, a local model and *No AI*. With *No AI*, no AI process runs and nothing is sent.
2. For every row of appendix S, a change is made, seen, applied and undone, and the system matches its earlier state exactly.
3. A broken change to every row leaves a usable desktop.
4. Hostile text in a web page, file, window title and shared module cannot make the agent read a secret, approve a prompt, or leave its sandbox.
5. With a real local model in the VM, "make the bar thinner and put the clock on the left" works. Record how often it succeeds in 20 tries.
6. Every place in appendix X works with AI, and its version without AI works with AI off.
7. Sense and Help tasks have no way to act: hostile text in each kind of input changes nothing but the answer.
8. Password boxes, the lock screen, prompts, private windows and excluded programs never reach `vapour-assist`.
9. A network capture shows that nothing leaves the computer for a kind of data that was not allowed, and `vapour ai log` matches the capture.
10. When a game starts, the models and `vapour-assist` end. When idle, neither is running.
11. The test sets run with a real local model, and the scores and times are recorded. The VM has no graphics card for this, so speed on real hardware goes under *not tested*.

### Stage 14: Extras

Only once stages 1 to 13 are finished. Each is a module, off until switched on, and uses nothing while off.

| Extra | What it does |
| --- | --- |
| Theme studio | A visual editor for appendix Q and the scenes of appendix Y, with a preview of the whole sequence and NASA picture search |
| Photograph to painting | Turns a picture into strokes for a scene, on this computer |
| Deep-space pictures | Opens FITS and OpenEXR files from telescopes such as JWST, with AgX tone curves, as wallpaper. Rust decoders in the sandbox of appendix W |
| Video walls | Screens in a grid as one desktop, with allowance for the frames between them, a test pattern, and window edges that avoid the joins |
| Shared canvas | One large surface across all screens, moved like a map |
| Sound of the scene | Quiet sounds that belong to each painting, made by a new `blood/sound` library. Silent at start-up unless asked |
| Workbench | One window for code, terminals, logs and AI, in Slint |
| Performance overlay | Frame times, graphics card and temperature, for people who make themes and modules |
| Large local models | Models bigger than graphics memory, read from a fast disk, if a maintained runtime can do it |
| Remote desktop | Reach this computer from another, through the portal, with a visible mark while it is on |
| Couch extras | Controller themes and a large-text shell for television |

- LocalSend file sharing.
- A gallery for sharing modules and themes, as a plain Tangled repository of signed entries.

**Gate:** each has tests, and idle memory is unchanged with all of them off.

### Stage 15: The release ISO

- `vapour-iso`, in Rust, makes one image that starts from DVD, virtual drives, USB sticks and Ventoy. The same input makes the same bytes.
- A tag builds it in a pinned container, runs the tests below, and produces the ISO, `SHA256SUMS`, signature, package list and release notes as a **draft**. Drafts stay in `target/release-draft` and are never uploaded; the owner publishes. Record Tangled's artifact size limit for later; if the ISO does not fit, say so and describe how to split it. Write `docs/github-release.md`: the steps for the owner to put the finished ISO on GitHub when they choose to.
- Write a user guide, a hardware support list built from tests rather than hopes, a security overview, and a build guide.

**Final gate, on the ISO itself, in QEMU:**

1. Starts as a USB disk and as a DVD with Secure Boot off and 4 GB of memory. With Secure Boot on, it starts too once our `shim` is signed; until then the guide explains the step.
2. Installs, restarts without the media, unlocks, and reaches the desktop, in one animation. After enrolment, the same works with Secure Boot on, and the anti-cheat check passes.
3. Network, sound, a controller and screen sharing work there.
4. The gaming button completes, an update applies, and a rollback returns.
5. AI setup, a rewrite in a text box, a search by meaning, one change by description and its undo work from the installed system, and so does choosing *No AI*.
6. All section 2 targets are measured.
7. Two clean builds give the same ISO.

## 5. What only I can do

No agent can do these. None holds up the build: carry on, and list what is still open in the final report. Prepare the text, files or steps for each, so that my part is short.

| Task | Needed for | Without it |
| --- | --- | --- |
| Ask CachyOS if the ISO may include its signed kernel and boot manager | Stage 10, before any release | The installer downloads them from CachyOS during setup instead |
| Make the release signing key, offline, and keep a second copy somewhere safe | Any public release | Only test images with throwaway keys |
| Make the two `linux-vapour` keys, for the kernel and its modules, in a hardware security module or token, and sign each release of the kernel | Any public release | Only `TEST` signed kernels, in test images |
| Try the ISO on a spare disk: one AMD, one Intel and one NVIDIA computer, one of them a laptop | Any public release | Say *tested in virtual machines only* on the download page |
| Start Fortnite on real hardware with an Epic account | Any claim about Fortnite | Say *meets the published requirements, not tested in the game* |
| Write to Epic about our own kernel key | Anti-cheat on `linux-vapour` | The recognised path stays the default |
| Legal organisation, code-signing certificate and shim review | An ISO that starts with Secure Boot on | The guide explains switching it off to install |
| Choose where the ISO is hosted, and say when GitHub may be used | Any public release | Local drafts only |
| Check that the name *VapourOS* is free to use, as others may have similar names | Any public release | Risk of a forced change later. Keep the name in one constant for each language |

## 6. Your final report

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
├── PLAN.md  PROMPT.md  AGENTS.md  CLAUDE.md  GEMINI.md  README.md  LICENSE
├── Cargo.toml  Cargo.lock  rust-toolchain.toml  deny.toml  taplo.toml
├── .tangled/workflows/        CI
├── .vapour/state.md           where the build has got to
├── blood/                     paint  layout  theme
├── crates/                    everything in the table below
├── kernel/                    linux-vapour: config, pinned patches, PKGBUILD
├── vendor/                    patched copy of Smithay, only if needed
├── packages/                  PKGBUILDs for our own and prebuilt module packages
├── modules/                   built-in modules: bar, launcher, layouts and so on
├── skills/                    one skill for each part, plus the "make" skills
├── system/                    units, udev rules, sysctl, defaults, Polkit
├── assets/                    themes, fonts, image manifest with hashes and credits
├── tests/machines/            recorded sysfs trees
├── tests/vm/                  QEMU tests
├── xtask/                     verify, vm, iso, bench
└── docs/                      research, decisions, progress, hardware, security, guides
```

| Crate | Job |
| --- | --- |
| `vapour-theme-core` | Palettes, fixed-point maths, animation, `theme.vbin`. `no_std`, no floating point |
| `vapour-boot-core` | Boot menu, kernel ordering, bitmap text. `no_std` |
| `vapour-loader` | UEFI loader. Outside the workspace, as it has its own target |
| `vapour-paint`, `vapour-layout`, `vapour-theme` | Rust wrappers for the three Blood libraries |
| `vapour-iso` | ISO 9660, El Torito, GPT and FAT32 layout and writing |
| `vapour-ukify`, `vapour-sign`, `vapour-initramfs`, `vapour-tpm` | Kernel images, Secure Boot signing, initramfs, TPM |
| `vapour-kms`, `vapour-splashd`, `vapour-shutdown` | Drawing without a compositor |
| `vapour-hwscan`, `vapour-hwmatch` | Reads hardware; matches PCI and USB IDs to driver profiles |
| `vapour-net`, `vapour-fw`, `vapour-vpn`, `vapour-dns` | Network, firewall, WireGuard, DNS |
| `vapour-snap`, `vapour-release` | Btrfs snapshots; signed update manifests |
| `vapourised`, `vapour-cli` | Privileged daemon; the `vapour` command |
| `vapour-wc` | VapourWC, the compositor: Smithay, protocols, input and rendering |
| `vapour-wm` | VapourWC's window manager: windows, workspaces, focus and rules, with no I/O |
| `vapour-portal`, `vapour-lock`, `pam_vapour_keyring`, `vapour-clip` | Screen sharing, lock, keyring, clipboard |
| `vapour-ui` | Joins Slint to Wayland: layer shell, scaling, input methods, screen readers, mirrored layouts |
| `vapour-scene` | The living painting behind the desktop |
| `vapour-display` | Screens: modes, scale, arrangement, brightness, profiles |
| `vapour-usb` | The USB creator and its small privileged helper |
| `vapour-shell`, `vapour-settings`, `vapour-welcome` | Bar, launcher and prompts; settings; first login |
| `vapour-gaming` | Game sessions, launch wrappers, `gaming check` |
| `vapour-modules` | Module registry, checks, sandbox, history and undo |
| `vapour-assist` | Everyday AI: tasks, choice of model, permissions, log, interface for apps |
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
| EFI system partition, FAT32 | 2 GiB | Recognised boot path, own loader, two kernel slots, LTS fallback, `theme.vbin` |
| Root | the rest | LUKS2, always; Argon2id for every passphrase; then Btrfs with `zstd:1` |

**What is not encrypted.** The computer's firmware can read only a plain FAT32 partition, so the EFI partition cannot be inside LUKS on any system. It holds the boot managers, kernels, initramfs and theme, and never a personal file, key or password. It is protected against changes instead: Secure Boot refuses altered signed files, and the TPM refuses the disk key when anything else in it has changed.

Btrfs subvolumes: `@`, `@home`, `@log`, `@cache`, `@games`, `@snapshots`. Compression is off for `@games`. Swap is zram; a swap file is made only if the user asks for hibernation, which Secure Boot lockdown rules out. Root and home partitions use the Discoverable Partitions types, so systemd finds them.

When installing beside another system, add up the real size of every kernel and initramfs for this computer, including the spare slots, and reuse its EFI partition only if twice that is free. Otherwise make a second one. A Windows EFI partition is often 100 to 300 MiB, so expect the second one to be normal. Never resize another system's partition without a second, separate confirmation.

## D. Boot and handoff

1. The loader reads `\EFI\vapour\theme.vbin`, checks it, and uses the built-in galaxy theme if it is missing or damaged. It never changes the screen mode when the firmware is already at native resolution.
2. It lists `\EFI\Linux\*.efi`, newest first, with snapshots and fallbacks last. Keys: `1` to `9` start an entry, `Space` or `Esc` pauses, `R` restarts, `P` powers off, `F` opens the firmware settings.
3. It writes the volatile EFI variable `VapourBootState` with the theme and animation position, and the systemd boot loader variables.
4. Each entry has a tries-left counter in its file name. The loader lowers it; a healthy desktop session clears it. At zero the entry is passed over.
5. The kernel command line starts with `quiet loglevel=3 vt.global_cursor_default=0 systemd.show_status=auto lockdown=integrity`.
6. `vapour-splashd` continues from the saved position using atomic modesetting, draws the passphrase prompt, and wipes the secret as soon as the disk is open.
7. `vapour-splashd` closes its framebuffer without clearing the screen, and VapourWC takes over with the same mode.
8. The TPM binding needs a PIN and follows the policy in appendix V. A recovery key always exists and is shown once during installation.
9. `vapour-shutdown` is a static program that runs from the initramfs after the root is unmounted. On restart it writes the one-shot variable `VapourRestartState`, with the scene, seed, moment and light. The loader reads and deletes it on the own path, and `vapour-splashd` on the recognised path.

`kexec` is never used.

**Signing in**

There is no greeter, and no display manager is installed. The person meets one screen in two places: at start-up it unlocks the disk, and later it is the lock screen.

| Computer | At start-up | Afterwards |
| --- | --- | --- |
| TPM 2.0, one account | Start-up PIN | The desktop opens |
| TPM 2.0, several accounts | Start-up PIN, shared by everyone who uses the computer | The lock screen, with a list of accounts. Each takes its own PIN or password |
| No TPM 2.0 | Passphrase | The same as above |

The lock screen appears after `Super+L`, when idle, and always before sleep. It takes that account's own lock-screen PIN on every computer, or the account's password.

**The PIN**

- At least four digits, up to 64. Suggest six. Refuse repeated digits, runs such as `1234`, and the most common choices. Letters are allowed as an option.
- There are two kinds. The **start-up PIN** belongs to the computer and opens the disk. A **lock-screen PIN** belongs to one account and opens only that account's session. No PIN ever opens another account.
- **With one account** and a TPM 2.0, they are the same PIN, so there is only one to remember. `vapour passwd` changes both in one journalled step, so that they can never differ after a power cut.
- **With several accounts** they must differ, as everyone knows the start-up PIN. Adding the second account asks an administrator for a new start-up PIN before the account can be used. From then on, only an administrator can change the start-up PIN, `vapour passwd` changes only the user's own lock-screen PIN, and a PIN of one kind that matches one of the other is refused.
- **At start-up it is safe because the TPM counts wrong tries** and then locks itself for a time. Never store it, or anything made from it, outside the TPM and the encrypted disk. Read the TPM's real limits, say in Settings how long guessing every PIN would take, and advise more digits where that is under a year. Do not change the limits of a TPM that Windows also uses.
- **Without TPM 2.0 a PIN must never open the disk**, as a copied disk could be tried against all 10,000 four-digit PINs in minutes to hours. The installer explains this and asks for a passphrase of at least 12 characters. The lock-screen PIN still works, on the lock screen only.
- At the lock screen, five wrong tries bring a wait that doubles each time, and ten require the password. Each account has its own count, which survives a restart. Checking happens in a small privileged helper, against an Argon2id hash that only root can read.
- A PIN is for someone at the computer. It is never accepted over the network, for `sudo`, or for administrator prompts; those take the account's password.
- It is typed on the number row, the number pad, a touch pad on the screen, or a controller.

**If the PIN is forgotten,** the recovery key opens the disk, then asks for a new start-up PIN. A forgotten lock-screen PIN is replaced with the account's password instead. The recovery key is made at random during installation, never chosen, and shown with a QR code. The user must type back part of it to go on. It is not saved on the computer or sent anywhere. Without the PIN, passphrase and recovery key, nobody can recover the files, and the installer says so.

A PIN is not the account's password, so it cannot open the login keyring by itself. Each account's keyring opens with a random key instead, kept on the encrypted disk where only root can read it. `pam_vapour_keyring` hands it over once, after that account has been let in by PIN, passphrase or password. Changing any of them must never lose the keyring; test each.

**Options for the kernel.** On both paths, add the options in appendix V's table to those in step 5: `module.sig_enforce=1`, `iommu.passthrough=0`, `intel_iommu=on` on Intel, and an `lsm=` list that includes `bpf`. On the recognised path the options are in a text file that no signature covers. So switch off the `systemd-boot` editor, and include the options in the TPM policy, so that changing them makes the TPM refuse the key.

This list describes the own path. The recognised path starts at step 5 with `systemd-boot`, and shares everything from there.

### Animation

All values are integers: Q16.16 for time and mixing, Q8.8 for positions, 16-bit turns for angles.

```text
smoothstep(t)  = (3·t² − 2·t³), t clamped to 0..65536, shifting right by 16 after each product
mix(a, b, u)   = (a·(65536 − u) + b·u + 32768) >> 16
bevelled box   = max(dx, dy, ((dx + dy + c)·181) >> 8), with dx = |x| − half width, dy = |y| − half height
```

Stages: loader 1.2 s, splash until unlocked, prompt, handoff 420 ms, shutdown 1.8 s, restart loop. The picture is the theme's scene from appendix Y; the default is a slow painted spiral of three colours round a glowing core. Shutdown draws the scene in, pulses once, shrinks to a point and ends in true black. `theme.vbin` is versioned, has a checksum, is at most 256 KiB, and its decoder is fuzzed.

## E. VapourWC

**Protocols:** `xdg_shell`, `xdg_decoration`, `xdg_activation_v1`, `layer_shell`, `viewporter`, `fractional_scale_v1`, `linux_dmabuf`, `linux_drm_syncobj_v1`, `presentation_time`, `tearing_control_v1`, `content_type_v1`, `color_management_v1`, `pointer_constraints`, `relative_pointer`, `pointer_gestures`, `cursor_shape_v1`, `tablet_v2`, `text_input_v3`, `input_method_v2`, `virtual_keyboard_v1`, `primary_selection`, `ext_data_control_v1`, `ext_session_lock_v1`, `ext_idle_notify_v1`, `idle_inhibit`, `ext_foreign_toplevel_list_v1`, `ext_image_capture_source_v1`, `ext_image_copy_capture_v1`, `output_management`, and DRM lease for VR headsets.

**Rendering:** redraw only what changed, once per refresh, as late as is safe. Try direct scanout first, then overlay planes, then composition. On hybrid laptops, copy between GPUs only when scanout is impossible.

**Smithay** is pinned to one commit. Start from `907cdaa774f9d7d62a2767a4de98bd4c6780df12`, which Niri also uses, unless a newer one is needed. At that commit it lacks `tearing_control_v1`, asynchronous page flips, `color_management_v1`, HDR and `output_management`, so write these ourselves. Where Smithay itself must change, keep a copy of the pinned commit in `vendor/smithay` with our changes as numbered patch files, as few as possible. Send nothing upstream: its policy strongly advises against AI-written contributions.

**Licences.** Niri, `cosmic-comp` and Jay are GPL-3.0 and VapourOS is MIT. Learn from their documents and behaviour. Never copy or translate their code. Smithay's examples are MIT and may be adapted, with their notice.

**Behaviour**

- The focused window never moves by itself. In the scrolling layout, a new window does not resize others.
- An action takes effect at once, and its animation follows. Input goes to the final place without waiting.
- An effect that is off costs nothing. An effect that is always on never prevents direct scanout.

**Frame loop.** Each screen is idle, queued, or waiting for the display. When a redraw changes nothing, a timer stands in for the display, so that programs still get at most one frame callback per refresh. All animation uses one clock that stays the same during one event, is set to the moment the frame will be seen, and is set by hand in tests. A slow screen must not hold up another.

**Tearing** is used only for a full-screen game that asks. At the first failed asynchronous flip, that screen goes back to normal flips until the next start, and `vapour gaming check` says so. It also says whether direct scanout is active and, if not, why.

**Finding games.** Use `content_type_v1`, window classes such as `steam_app_123`, and `SteamGameId` in the process, as most games run through Xwayland and never declare themselves. Browsers and terminals inherit that variable, so leave them out. While a game has focus, the touchpad works during typing, an idle cursor hides, and the screen stays on.

**Session start.** Give systemd and D-Bus the session's variables before starting anything else, then the shell. Slow helpers wait for the first frame. `xwayland-satellite` starts with the first X11 program and is restarted if it dies.

**Separate programs.** VapourWC, the shell, the lock screen and the permission prompt are four processes, so that none takes another down. While the shell restarts, VapourWC keeps a still picture of the bar and panels until the new ones are ready.

**Structure:** VapourWC is one process with two parts. `vapour-wc`, the compositor, turns Smithay's events into plain messages such as *window opened* or *key pressed*. `vapour-wm`, the window manager, holds windows, workspaces and focus, and answers with what should change. It has no I/O and no Smithay types, so it is tested without a display and an update to Smithay does not touch it. `blood/layout` receives numbers and returns rectangles. If it refuses, VapourWC falls back to a plain floating position.

**Robustness:** limits on memory, surfaces and buffers per client. A client that breaks a rule is disconnected, never the session. Two crashes within a minute start a safe session with default settings.

**Default keys** (`Super` with): `Return` terminal, `Space` launcher, `I` help with text or a selection, `E` files, `B` browser, `Q` close, `F` full screen, `V` floating, arrows focus, `Shift`+arrows move, `1` to `0` workspaces, `S` scratchpad, `A` vibe, `L` lock, `Tab` overview, `/` key list. `Print` takes a screenshot.

**Appearance** follows appendix P.

**Settings** live in `~/.config/vapour/wc.toml`. Unknown keys are refused with the line number, and the previous settings stay in use.

## F. Hardware profiles

A profile is data: what it matches, the packages it needs, the modules, module options, kernel options, udev rules and environment. `vapour-hwmatch` returns the best matches; `vapourised` applies them. Specific matches beat general ones, and every choice can be explained by `vapour hw explain`.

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
3. Inhibit sleep and notifications. Let VapourWC use direct scanout, VRR and tearing as the user prefers.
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

**Arch moves every day, and we do not control it.**

- Build images from one dated copy of the Arch repositories, from the Arch Linux Archive, with the date and every package hash in a lock file. The CachyOS packages are kept with their hashes too. Without this, no two builds can match.
- Installed systems use the normal Arch mirrors. The signed manifest can list packages to hold back, with the reason and an end date, when an update is known to break VapourOS. Show holds to the user, who can override them. Never hold back a security fix without saying so.
- Always update everything together, as Arch does not support partial updates.
- CI builds and boots an image from that day's Arch once a day, or `cargo xtask tomorrow` does so locally, to find breakage before users do.
- The Arch User Repository is off by default, since anyone can publish there. Switching it on explains this once, and each package's build file is shown before it runs.

## J. Security model

| Threat | Answer |
| --- | --- |
| Stolen computer | Disk encryption that cannot be left out, TPM with PIN, lock before sleep. A computer that is asleep still holds its disk key in memory, so advise turning it off when travelling |
| Tampered boot files | Secure Boot, signed kernel images, measured boot |
| Malicious update server | Offline-signed manifests, expiry dates, no downgrades |
| Malicious program run by the user | Flatpak sandbox, portals, Polkit. It can still read that user's own files; say so in the documentation |
| Malicious device on the network | Firewall before network, no listening services |
| Text that tricks the AI | Everyday AI has no tools at all. Agents have a sandbox, typed actions, and prompts that only the user can answer. Appendices T and X |
| AI that sees too much | Context only when asked, no background recording, protected windows enforced by VapourWC, a log of what was sent. Appendix X |
| Malicious shared module or skill | Declared permissions, sandbox, shown source, installed switched off |
| Malicious USB device | New keyboards are blocked while the screen is locked, as an option |

Dependency floors: `tokio` 1.53.3 and `hickory-*` 0.26.2. Refuse packages younger than seven days, unless the new version fixes a published weakness. Refuse unknown registries and Git dependencies, with one exception: **Smithay**, as its releases trail what compositors need, and Niri pins a commit too. Pin the full commit, list it in `deny.toml` with the reason, read the changes at each update, and return to a release when one has what we use. Every parser of outside data has a fuzz target.

## K. Installer timing budget

For the 20-second target, encryption on, with the image already in memory:

| Step | Budget |
| --- | --- |
| Check the disk again, partition, format the EFI partition | 1.0 s |
| LUKS2 format and open, using the benchmark already taken | 2.5 s |
| Decompress and write the image | 9.0 s |
| Grow the file system, new UUID, subvolumes | 1.0 s |
| Identity, accounts, locale, keyboard, fstab | 1.5 s |
| Kernel images, both boot paths, firmware entries | 2.0 s |
| Flush and read back boot files | 2.0 s |
| Spare | 1.0 s |

If memory is too small to hold the image, stream it and show the true estimate. Never skip the flush, the checksum or the disk check to save time.

## L. Languages

- The live system carries every glibc locale name, all console and XKB layouts, and fonts for Latin, Cyrillic, Greek, Arabic, Hebrew, Devanagari, Thai and CJK.
- Our own text is translated through Fluent files. Start with English, French, German, Spanish, Portuguese, Italian, Polish, Ukrainian, Japanese, Korean and Simplified Chinese. Mark machine translations as unreviewed. Missing text falls back to English.
- Right-to-left layouts are mirrored. Chinese, Japanese and Korean install `fcitx5` with a suitable engine, set up already.
- A PIN counts the number keys as digits on every layout. The disk passphrase uses the chosen keyboard at boot. Warn when it contains characters that are hard to type there.

## M. Commands

```text
vapour hw scan | explain | apply          vapour gaming on | off | check [anticheat]
vapour boot list | default | next         vapour kernel list | set | verify | sign
vapour theme list | new | check | preview | apply | undo | export | import
vapour power get | set                    vapour usb list | write | verify
vapour display list | mode | scale | arrange | brightness | profile
vapour firewall status | strict | local-play | allow | deny
vapour vpn import | up | down | killswitch
vapour update check | apply | rollback    vapour channel get | set
vapour snapshot list | create | restore   vapour passwd
vapour vibe [PART] ["what you want"]      vapour undo | history | keep
vapour module list | new | check | preview | apply | remove | reset | export | import
vapour remix new | build | test | install | drop
vapour ai setup | status | use | off | look | usage | log | memory | permissions
vapour ai do TASK [FILE]                  vapour find "what you remember"
vapour mcp                                vapour skill list | check
vapour doctor                             vapour secure-boot status | enrol | recover
```

## N. Tests

| Kind | Used for |
| --- | --- |
| Unit and property tests | Maths, layouts, parsers, matching |
| VapourWC with test clients in one process, no display | Windows, focus, layouts, lock, animation at set times |
| Fuzzing | Theme files, manifests, answer files, EFI variables, Wayland requests |
| Comparison | Blood and Rust painters give the same pixels |
| Network namespaces | Firewall, VPN, DNS |
| Private D-Bus | `vapourised` and its permissions |
| Kill at every step | Updates, PIN and password changes, signing |
| QEMU with OVMF and `swtpm` | Boot, install, Secure Boot, rollback, USB creator |
| Recorded EDID data | Displays |
| AI test sets | Each task in appendix X, for quality, speed and what must not happen |
| Benchmarks | Every target in section 2, stored so that a slowdown of 5 % fails |

**Second runs.** These checks use a stand-in first and are repeated with the real part:

| Check | First | Again |
| --- | --- | --- |
| Hardware profiles are applied and undone | Stage 3, as a printed plan | Stage 5 |
| Animation to the desktop | Stage 4, stand-in desktop | Stage 7 with VapourWC, stage 10 with Secure Boot |
| Damaged TPM state still boots | | Stage 10 |
| Commands for parts not yet built | | The stage that builds the part |
| Lock screen: PIN, wrong tries, several accounts, and that no PIN opens another account | Stage 7, plain lock | Stage 8 |
| Everything, from the ISO | | Stage 15 |

Tests that need root or a namespace are marked ignored, with the command to run them at the top of the file.

## O. Risks

| Risk | Plan |
| --- | --- |
| Blood changes or miscompiles | Pinned version; compare against known answers; keep each library small enough to rewrite |
| Epic changes its rules or key list | The check reads the rules from one data file; our own key request; never promised |
| CachyOS stops or delays its signed kernel | Keep the last working version, tell the user, and support a second recognised source |
| Blood stops building for the loader | The own path falls back to a still picture; the recognised path does not depend on it |
| 20 seconds is missed | Publish the measured time; the slowest step is named by the timing table |
| Compositor bugs lose work | Crash recovery, a fuzz gate, and a safe session |
| Slint does not suit a shell | `vapour-ui` is built and tested first; Iced through `libcosmic` is the way back |
| A painted scene costs too much power | Still on battery, nothing behind full-screen programs, measured in the benchmarks |
| HDR and tearing need code that Smithay lacks | They come last in stage 7, each can be left out, and the desktop does not depend on them |
| Signed NVIDIA modules lag behind the kernel | Hold the kernel back until both exist |
| ISO is too large for Tangled | Split it or use a mirror; the updater's source is configurable |
| AI gives a wrong answer that looks right | Marked as AI, linked to its source, test sets, and nothing is replaced without a choice |
| AI everywhere becomes tiring | One switch, quiet defaults, and no feature that turns itself on |
| Few computers can run good models | Measure first, offer only what works, and say what an API key would add |
| AI makes a bad change | Seen first, undone in one step, and a safe session without any modules |
| AI services change or close | Agents are plug-ins behind one interface; local models; the system never depends on one |
| An Arch update breaks installed systems | Snapshots, holds in the manifest, and a daily test build |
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
- **Corners:** bevelled, drawn with the formula in appendix D, on frames that VapourWC draws. Windows that draw their own frame keep it and get only the border.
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

### The toolkit

**Slint draws every surface of the shell**, Settings, the welcome screen, the installer and our apps. The lock screen is the one exception: like the unlock prompt, it is drawn by `blood/paint`, with its own small AccessKit tree, so that the two are the same and little code runs there. One toolkit, so that everything looks, reads aloud and is tested the same way. The comparison is in [docs/research/desktop.md](docs/research/desktop.md).

- **Version:** the newest 1.x, pinned, with the FemtoVG renderer on `wgpu`, and the software renderer where there is no graphics card. Do not use its Skia or Qt parts, which are C++.
- **`vapour-ui` fills what it lacks.** Slint has no layer shell and no mirrored layouts. Write a platform for it on `smithay-client-toolkit`, with popups, fractional scale, input methods, and the AccessKit tree sent to screen readers. Do this first and test it alone, as every surface depends on it. Do not use `layer-shika`, which is AGPL.
- **Live editing:** the Slint interpreter loads a changed surface in the preview session, which is how `vapour vibe` shows a change without a build. Shipped surfaces are compiled.
- **Modules** never touch Slint. They describe their interface as data, and the shell draws it with our widgets.
- **Licence:** use Slint under GPL-3.0. Our source files stay MIT, and the finished programs that contain Slint are distributed under GPL-3.0, with their source. VapourWC, `vapourised` and everything else without Slint stay MIT. State this in `LICENSE-NOTES.md` and in *About*.
- If `vapour-ui` cannot pass its tests after three attempts, use Iced through `libcosmic`, which already has layer shell, and record why.

### Movement

| Change | Time |
| --- | --- |
| Hover, press, focus | 150 ms |
| Windows, panels, workspaces | 260 ms |
| Theme change, handoff from boot | 420 ms |

All use the `smoothstep` curve and can be interrupted without a jump. Reduced motion replaces movement with a fade of 100 ms or less, and stills the painted scene. Nothing animates behind a full-screen game.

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

[scene]                     # one painting, from starting to shutdown
scene = "galaxy"            # or "organic", "monet", "turner"
seed = 7
stroke = "dust"             # or "thread", "dab", "wash"
density = 1.0
speed = 1.0
follow_time_of_day = true
```

- `vapour theme new | check | preview | apply | undo | export | import`, with the same choices in Settings.
- `check` names the line and the fix. Unknown keys, contrast failures and sizes outside the allowed range are errors. `apply` refuses a theme that fails, so nobody can lock themselves out with unreadable text.
- `apply` changes the running desktop in one step without a restart. `undo` returns to the previous theme, and the last ten are kept.
- The scene is compiled to `theme.vbin`. Writing it to the EFI partition goes through `vapourised` and Polkit. Refusing that prompt still changes the desktop.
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
6. **An AI card**, a short file that says what the part can share with AI, what must never be shared, and which tasks and typed actions suit it. *None* is a valid answer.

CI fails if any of the six is missing. Shipped files in `/usr` are never edited. A change is a layer in the user's folder on top of them, so updates and changes do not collide. When an update changes something that the user's layer also changes, keep the user's version, say so, and offer to merge.

### Three depths of change

| Depth | Examples | What it can do | How it is applied |
| --- | --- | --- | --- |
| **1. Settings** | Colours, keys, gaps, rules, profiles | Set checked values | At once, undone at once |
| **2. Module** | A widget, a bar, a layout, a command, an app | Run its own code in a sandbox, with permissions that the user has seen | After preview, undone at once |
| **3. Remix** | Changing VapourWC's source, a service, the boot animation, a kernel option | Replace a system package | Built in a container, tested in a VM, snapshot taken, Polkit asked, undone from the boot menu |

Always use the shallowest depth that does the job.

### The parts

| Part | Depth 1 | Depth 2 | Depth 3 |
| --- | --- | --- | --- |
| Theme, wallpaper, app colours | Yes | Picture generators | |
| Boot, unlock and shutdown animation | Theme values | | Drawing code |
| Bar, launcher, notifications, on-screen displays, quick settings, overview | Yes | Whole replacement, or one widget | |
| Window layouts, rules, keys, gestures | Yes | New layouts | VapourWC itself |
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

Not open to modules or AI: disk encryption, keys and their storage, signature checks, `vapourised`'s permission rules, and the record of changes. Their settings pages work as normal for the user. A remixed kernel or boot part is signed with the machine's own key; say that anti-cheat games will refuse that kernel, and leave the recognised path untouched.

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
- **Code** runs as WebAssembly with no access beyond its permissions, and describes its interface as data that the shell draws. So a module cannot freeze the desktop, and it follows the theme by itself. Write modules in Rust or Blood. Blood 0.0.25 builds small, self-contained WebAssembly with `--emit cdylib --target wasm32-unknown-unknown`.
- **Limits:** memory, processor time and frame time. A layout has 2 ms to answer, or VapourWC uses its own. Three crashes in a minute switch a module off and say so.
- **Outside programs** may fill a whole slot through the Wayland protocols instead, such as Waybar for the bar.
- **Apps** are ordinary programs in a Flatpak-style sandbox, made from a tested Rust template.
- A module that asks for more after an update stays on the old version until the user agrees.
- Full-screen games pause modules.

### History and undo

Every change, by hand or by AI, is one entry: what was asked, what changed, who made it, and how to go back. Keep it as a Git repository in `~/.local/share/vapour/history`, with secrets left out. `vapour undo` reverses the last change, `vapour undo ID` a chosen one. Changes that could lose the picture or the network go back by themselves after 15 seconds unless the user keeps them. Holding `Shift` at start-up opens a safe session with no modules and shipped settings.

## T. AI that changes the system

Everyday AI is in appendix X. The choices, safety rules and costs here apply to both.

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
5. **Look.** `vapour ai look` draws it in a private VapourWC session at common sizes, in a dark and a light theme, and returns pictures and errors. The agent must look before it says it is finished.
6. **Show** the user before and after, in words and pictures, with new permissions in plain English.
7. **Keep, change or undo.** Depth 1 applies live while talking, so that the user sees colours and sizes move. Depths 2 and 3 wait for *Keep*.

Starter buttons: *Restyle my desktop*, *Make a widget*, *Make an app*, *Make a layout*, *Tune this game*, *Automate something*, *Fix a problem*. Right-clicking any part of the desktop offers *Change this with AI*, which already knows which part was clicked.

### Skills

Use the open `SKILL.md` format, so that they work in each agent. Ship `vapour` (how the system fits together), one for each part in appendix S, and `make-theme`, `make-widget`, `make-layout`, `make-app`, `make-automation`, `remix`, `diagnose` and `contribute`. Keep each short, with detail in files beside it. Link them into each installed agent's folder, never replacing a skill that the user made.

Skills written for Omarchy can be imported, with a warning where they name Omarchy or Hyprland commands. Omarchy themes are converted from `colors.toml`. Omarchy's QML shell plugins cannot run here; offer to have the AI rebuild one as a module, and check its licence first.

### Typed actions

`vapour mcp` offers what the `vapour` command can do: read state, list parts, read a schema, set, check, preview, look, apply, undo. Each action has a type, a limit and a permission. There is no action that runs a shell string.

**Agents read structure, not pictures.** For a window that the person has given to an agent, offer its accessibility tree, through AT-SPI, and VapourWC's own list of windows and layout. It is quicker, cheaper and more exact than screenshots. Pictures are for surfaces without such a tree. While an agent acts in the real session, show a mark at the screen's edge and what it is doing, and let any key press by the person stop it. Work that needs no real window runs in the private session instead.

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

## U. One painted animation

### Why not Plymouth

Plymouth is C, has its own theme language, draws with its own code, and knows nothing of the desktop that follows. The picture therefore stops and another begins. Here, one painter and one clock run through the whole sequence, so there is nothing to hand over but the screen.

| Part | Language | Why |
| --- | --- | --- |
| Drawing a frame | Blood | Pure arithmetic on whole numbers. The same input gives the same pixels everywhere |
| Timeline, themes, easing | Blood | The same |
| Screens, keyboard, passphrase, TPM, EFI variables | Rust | Privileges, secrets and data from outside |

This appendix says how the screen is handed from one program to the next. Appendix Y says what is painted. The painter is a function of `(theme, moment, size)` and keeps no state. Any program that knows the moment can draw the right frame, and so continue where another stopped.

### Blood in the firmware

Blood 0.0.25 has no firmware target. It does build freestanding WebAssembly, which was used for a trial on 28 December 2026:

1. `blood build paint --emit cdylib --target wasm32-unknown-unknown` gave an 8 KB file with **no imports**.
2. `wasm2c` turned it into C, and `clang --target=x86_64-unknown-uefi` into a 21 KB object. Only nine small support functions were missing, about 30 lines.
3. The translated code and the native library drew the same 144 frames at six sizes up to 3840 by 2160. **Every pixel matched.** A 4K frame took 12.1 ms against 11.5 ms.

It was linked for Linux to compare it, and compiled but not yet started as firmware. Do that first in this stage. Then:

- Make the translation a build step with pinned tools, and never edit or commit its output. It is generated code, not a C part of the project.
- Keep the bounds checks. The painter can reach only its own memory, even inside the loader.
- Write the support functions in Rust. A trap must return to the loader, which then shows a still picture and boots.
- Redraw only the square that moves, so that 4K holds 60 frames a second.
- If the trial fails in real firmware, use the painter's numbers in a Rust version, compared pixel by pixel.

### The sequence

| Moment | Who draws | Picture |
| --- | --- | --- |
| Firmware | The maker's logo | Not ours. Never change it: replacing firmware logos has been a security hole |
| Boot manager, recognised path | Nobody; the logo stays | `systemd-boot` with its menu hidden, no mode change, `Space` for the menu |
| Boot manager, own path | `vapour-loader` | The logo dissolves into the first strokes of the scene |
| Kernel start | Nobody; the last picture stays | Quiet kernel, no console, target under 1 s |
| Initramfs | `vapour-splashd` | Takes the picture on screen, or the logo from `/sys/firmware/acpi/bgrt`, and grows the scene out of it |
| Unlocking | `vapour-splashd` | The scene slows and draws in; the prompt forms in its centre. A wrong PIN or passphrase shakes it; the right one releases it |
| System start | `vapour-splashd` | The scene opens with real progress, not a pretend bar |
| Desktop | VapourWC, then `vapour-scene` | The same frame, then fine detail fills in and the bar slides in. The scene stays as the wallpaper |

The logo comes from the firmware, so treat it as untrusted: decode it in Rust, in a process without privileges, with a size limit.

Never delay the boot for the picture. If the desktop is ready early, the ending shortens, and it can be shortened from any moment without a jump.

### Handing over the screen

1. Load the real graphics driver in the initramfs, chosen by the hardware scan, so that the change of driver happens early and once.
2. `vapour-splashd` starts on the firmware's framebuffer. When the real driver's card appears, it draws the current moment there first, then lets the old one go. It must cope with cards that appear late, vanish or change number.
3. Take over the running mode. Ask for a change of mode only if the driver refuses, and test it with `DRM_MODE_ATOMIC_TEST_ONLY` before.
4. When a mode change cannot be avoided, as with some NVIDIA cards and monitors, plan it for the darkest moment of the animation. A blink of the monitor then falls between two almost black pictures.
5. For the desktop: VapourWC opens the screens and prepares its first frame while the splash still moves. It says *ready*; the splash gives up control and keeps its picture; VapourWC shows the frame for that very moment and says *shown*; the splash closes its framebuffer with `DRM_IOCTL_MODE_CLOSEFB`, which leaves the screen alone, and ends.
6. Both use one clock, `CLOCK_BOOTTIME`, and one timeline in `/run/vapour/boot`. If VapourWC is not ready within 10 s, the splash offers the recovery screen.

Several monitors each get the same picture at their own size. Rotated and scaled laptop panels are drawn the right way up.

### Restarting without a break

| What changed | What happens | What the user sees |
| --- | --- | --- |
| A module, the shell, a service | That part restarts. VapourWC can restart and keep programs that support it | Nothing |
| Most updates | `systemctl soft-reboot`: everything but the kernel starts afresh. The disk stays unlocked and measured boot stays true | One unbroken animation, target under 5 s |
| Kernel, graphics driver, firmware, boot files | Full restart | The animation draws in to the core, the firmware shows its logo, and the animation grows out from the same point |

For the middle row, `vapour-splashd` survives by the documented settings: `SurviveFinalKillSignal=yes`, `IgnoreOnIsolate=yes`, `DefaultDependencies=no`, and the listed conflicts. It takes the screen back from VapourWC by the same steps in reverse. It must run from memory and not from the old root, and must be a new copy after an update to itself. Choose the row by comparing what an update changed with what is running, and never keep a kernel that has a security fix waiting without telling the user.

**A full restart cannot be unbroken.** The firmware resets the graphics card, and the screen is dark for some seconds that no operating system controls. The usual trick, `kexec`, skips the firmware but is forbidden by Epic's rules and by lockdown, as it would let a changed kernel start unmeasured. So make the break look meant: end on a single glowing point, and begin from it. Use the full restart only when it is needed.

If the kernel crashes, show the kernel's own panic screen with its code. Do not hide it behind the animation.

### Accessibility

Reduced motion shows a still picture with a slow change of brightness. No flash is faster than three times a second. The prompt has a high-contrast form, a visible keyboard layout, Caps Lock state, and an option to beep. `Esc` shows plain messages at any time.

## V. Secure Boot and anti-cheat

Facts here were read on 28 December 2026 from [Epic's requirements](https://onlineservices.epicgames.com/news/introducing-easy-anti-cheat-linux-v2), the [CachyOS guide](https://wiki.cachyos.org/configuration/easy_anti_cheat/), the [shim review rules](https://github.com/rhboot/shim-review) and [Microsoft's 2023 certificate guidance](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/linux-distribution-guidance-handling-2023keys). Epic says that it will change its list, so read them again before starting stage 10.

### What Epic checks

| Requirement | How VapourOS meets it | How `check` tests it |
| --- | --- | --- |
| Kernel and modules signed by a well-known key | `linux-cachyos-eac` and its module packages; `module.sig_enforce=1` | Signature of the running kernel, and of each loaded module |
| TPM 2.0 | Hardware | `/sys/class/tpm`, version and SHA-256 bank |
| Secure Boot, with only well-known keys used to boot | Recognised path; no Machine Owner Keys | EFI variables, and the measured record of what verified the boot |
| Measured boot | `systemd-boot` measures what it starts | Event log has entries for PCR 4, 9, 11 and 12 as that path should make |
| IOMMU on, passthrough off | `iommu.passthrough=0`, and `intel_iommu=on` for Intel | Active groups and default domain type |
| Lockdown in integrity mode | `lockdown=integrity` | `/sys/kernel/security/lockdown` |
| `kexec` off | `kernel.kexec_load_disabled=1`, set early | The same setting |
| BPF security module active | `lsm=` includes `bpf` | `/sys/kernel/security/lsm` |

The rules sit in one versioned data file, so that a change needs no new code. Failing the check does not get an account banned, by Epic's own statement; the game shows a message.

### The two paths

| | Recognised path | Own path |
| --- | --- | --- |
| Boot manager | `systemd-boot`, signed by CachyOS | `vapour-loader`, signed by the machine's key |
| Kernel | `linux-cachyos-eac`, signed by CachyOS | `linux-vapour`, signed by VapourOS, inside a boot image signed by the machine's key |
| Initramfs | Ours, measured by the TPM | Ours, inside the signed image |
| Default when | TPM 2.0, IOMMU, keys enrolled | Anything else, or by choice |
| Costs | No hibernation, no DKMS, no undervolting, no modules of ours | Anti-cheat games refuse to start |

Why not only the recognised path? A tuned kernel of our own, the painted boot manager, and computers without these parts all need the other. Why not only ours? No anti-cheat game would start. Both share the root, home, settings, initramfs and animation.

- Install the CachyOS packages from its own repository with its signing key pinned. Do not repackage, rename or sign them again. Ask CachyOS before the ISO ships them, and credit it. Follow each licence, above all for the older NVIDIA driver.
- `vapour-sign` keeps a list of files that it must never touch, and an update checks their signatures before and after.
- `linux-cachyos-eac` can be older than our kernel. Show both versions. If it falls behind on a security fix, say so.
- Path and kernel are chosen in Settings, or with `vapour boot next own`. This uses the firmware's `BootOrder` and `BootNext`; neither boot manager starts the other.
- Both paths count failed boots and fall back.

### Keys

1. **Make** a platform key, a key exchange key and a signing key for this machine only, unless the user already has them, in which case use those.
2. **Enrol** them together with Microsoft's 2011 and 2023 certificates, the Option ROM certificate, the firmware's own, and the CachyOS certificate. Read the state first, save the old variables, and add nothing twice. Some ASUS and Gigabyte boards refuse to start when the firmware's own keys are enrolled again, so leave those out there.
3. **Never** use Machine Owner Keys or `shim` on an installed system. Epic trusts custom keys in the signature database for other boot entries, but refuses any unknown Machine Owner Key.
4. **Protect** the signing key. It stays on the encrypted disk, readable by root alone, and is bound to the TPM. It protects against changes made while the computer is off. It cannot protect against someone who already has root, so say that.
5. **Update** Microsoft's certificates and revocations through `fwupd`. New signatures by Microsoft use only the 2023 certificate since June 2026, so a computer without it needs that update.
6. **Warn first** where Windows is installed: changing keys can make BitLocker ask for its recovery key. Require the user to confirm that they have it.

Refuse to enrol on a Steam Deck, where it can leave the device unable to start.

### Unlocking the disk

- TPM with a start-up PIN of at least four digits, and a recovery key that always works.
- Use a `systemd-pcrlock` policy that allows exactly the known versions of both paths, renewed before each update switches. A plain binding to PCR 7 is too weak, because any program signed by any enrolled key would satisfy it.
- The initramfs of the recognised path is measured but not signed. If someone changes it, the TPM refuses the key. So that a false prompt cannot ask for the PIN or passphrase unnoticed, the user chooses a small picture during setup, which only the TPM can release. **No picture means do not type.** The prompt says this in words too.

### How `linux-vapour` is signed

There are two signatures, because they prove two things: that the kernel is ours, and that this computer accepts it.

| What | Signed by | When | Checked by |
| --- | --- | --- | --- |
| Kernel image | **VapourOS kernel key** | At release | `vapour-sign`, before each boot image is made |
| Kernel modules, ours and the prebuilt drivers | **VapourOS module key**, whose certificate is built into the kernel | At release | The kernel itself, with `module.sig_enforce=1` |
| Package | Package signing key | At release | `pacman` |
| Boot image: kernel, initramfs and options | This machine's own key | At installation and each update | The firmware, through Secure Boot |

The boot image must be signed on the computer, as the initramfs and options are made there. The VapourOS signature on the kernel inside is kept.

1. **Build** twice in clean containers, with only the public module certificate given to the build. Never let the kernel make its own key. The two unsigned results must be the same bytes.
2. **Sign** apart from the build. Print the hash and version, and I sign on the machine that holds the keys, with a time stamp. The private keys never reach CI, an agent, the repository or a user's computer.
3. **Check** the signed files before they are packaged: removing the signature must give back the built bytes. Publish the certificates and hashes in `docs/keys/`.
4. **Withdraw** a kernel with a serious hole by adding it to a signed list that updates bring. `vapour-sign` then refuses to build a boot image from it, once a fixed kernel has started properly.
5. **Replace a key** by building the new certificate into a kernel that is still signed by the old key, and shipping that first. Write the steps for a lost and for a stolen key before the first release.

Do not add the VapourOS certificate to the firmware's keys yet. The machine's signature already covers the kernel, and a further trusted key would only be a further risk. That changes if Epic accepts our key.

A kernel remixed by the user is not `linux-vapour`: it has another name and only the machine's signature.

`vapour kernel verify` shows who signed the running kernel and its modules, and Settings shows the same. **This signature does not by itself satisfy anti-cheat.** Epic must recognise the key first, as follows.

### A key of our own

The aim is one path: `linux-vapour`, recognised everywhere. In order:

1. The kernel and module keys above, in a hardware security module, with published certificates and a written policy on who can sign what.
2. Kernels and modules that anyone can rebuild to the same bytes, before signing, built away from any one person's computer.
3. A public record of security updates kept for some months.
4. A request to `linux-gaming@epicgames.com`. Epic invites maintainers to write, and plans to accept proposals for its key list in public.
5. A `shim` signed by Microsoft, so that the ISO starts with Secure Boot on. The review asks for a legal organisation, a code-signing certificate, two security contacts with PGP keys, shim 16.1, revocation data (SBAT) in each part, and a second stage it knows: GRUB or `systemd-boot`. So use `systemd-boot` there, not `vapour-loader`.

Write everything for these steps in `docs/keys/`, and leave sending, paying and signing to me. **Until step 5 is done, the ISO starts only with Secure Boot off.** The boot guide and the download page must say so, and installing turns it back on.

### Never

Never pretend to be another distribution or kernel, change the anti-cheat or its answers, hide a failed requirement, or help anyone to do so.

## W. Code standards

### Memory safety

- All new code is Rust or Blood. Keep `docs/memory-safety.md`: each C or C++ part we ship, why, what it is exposed to, how it is fenced in, and what would replace it. This follows the [advice of CISA and the NSA](https://www.cisa.gov/resources-tools/resources/memory-safe-languages-reducing-vulnerabilities-modern-software-development).
- No first-party C, C++, Python, JavaScript, QML, GLSL or HLSL. CI refuses those files outside `kernel/` and `vendor/`. Shaders are WGSL. Generated C from `wasm2c` is never committed.
- Everything that reads data from outside is Rust: files, network, firmware, devices and other programs.
- Decoders of pictures, sound, fonts and archives run in a process without network, privileges or access to files.
- Services use `systemd` sandboxing, Landlock and system-call filters. CI fails if a service's exposure grows.
- Build with control-flow protection, full RELRO, stack protection for C, and position-independent code.

### Rust

- Latest stable, pinned, edition 2024. Update it within two weeks of a release.
- Deny: `unsafe_op_in_unsafe_fn`, `missing_safety_doc`, `undocumented_unsafe_blocks`, `multiple_unsafe_ops_per_block`, `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects`, `as_conversions`, `await_holding_lock`, `let_underscore_must_use`. An exception uses `#[expect]` with a reason.
- `#![forbid(unsafe_code)]` unless a crate is on a short list. Each on that list has one `sys` module that holds all its `unsafe`, with a safe interface. CI prints the count, and an increase needs a written reason.
- Shipped code builds with the pinned stable compiler. Miri, the sanitisers and `cargo-fuzz` need a nightly one, so pin one by date for tests alone. Nothing built with it ships.
- Run Miri on every crate with `unsafe` that it can run, address and thread sanitisers on the rest, `loom` on code with its own locking, and `cargo-fuzz` on every decoder. Prove small critical functions with Kani where it is practical.
- Types that make wrong states impossible: a checked disk differs from an unchecked one, a verified manifest from a received one, a secret from a string.
- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/). Use the draft [Safety-Critical Rust guidelines](https://github.com/Safety-Critical-Rust-Consortium/safety-critical-rust-coding-guidelines) as a checklist for the loader, `vapourised`, installer and signing. They are unfinished, so do not claim to comply.

### Blood

- Pinned toolchain, checked by hash. Update it as a change of its own, with every known answer compared.
- `blood check` and `blood lint` clean, and `blood test` with `--seeds`, `--fuzz` and `--guard`. Test the libraries with `--asan` and `--ubsan`.
- `requires` and `ensures` on every exported function, checked numbers everywhere, and `@overflow(wrap)` only where wrapping is the intention.
- `@budget(max_heap_allocs: 0)` in tests of the painter and layouts. Neither may allocate per frame.
- No system services, no files, no network and no C calls from Blood libraries. No secrets. No keys from outside in a plain `Map`, which can be made slow on purpose.
- Every exported function is compared with a simple Rust version on random input. The Rust version lives in the tests.
- Speed is kept by `blood bench` with a limit in CI.

Learn from the source: the skill in the Blood toolchain first, then `blood guide`. [Bloodletter](https://blood.fondasi.dev/) is a free course with 84 exercises checked by the real compiler, good for practice. It is a separate project and can be behind. For Rust, start from [rust-lang.org/learn](https://rust-lang.org/learn/): the Book, the Reference, the Edition Guide, and the Rustonomicon before any `unsafe`.

### Supply chain

- Lock files everywhere, `cargo deny`, `cargo audit`, and `cargo vet` for anything in the loader, installer, signing or `vapourised`.
- Release files come with a list of parts (CycloneDX), build provenance and signatures, and rebuild to the same bytes.
- `SECURITY.md` gives a private way to report problems, and a time by which we answer. EU rules on reporting exploited weaknesses have applied to commercial makers since September 2026. A free project that earns nothing is mostly outside them; if VapourOS is ever sold, I must take advice first.

### Review

Each change states what it does, how it was tested, and what was not. A change to `unsafe`, cryptography, disks, boot or permissions gets a second review by a fresh agent that sees only the change and this plan, and must try to break it.

## X. AI throughout the desktop

Appendix T covers AI that *changes* the system. This appendix covers AI that is simply *there* while someone works, plays, reads or listens. Most of it is not an agent: it takes something in, gives something back, and does nothing else.

### Principles

1. **In place.** Help appears where the person already is: in the text box, launcher, file, picture or notification. Nobody has to copy something into a chat window.
2. **The ordinary way always works, and never waits.** Typing in the launcher finds programs at once; AI results join below when ready and never move what is already shown. Every feature has a version without AI, or is hidden.
3. **Suggest, do not impose.** Nothing is replaced, sent, moved or deleted without a choice. A suggestion is one key to take, one to dismiss, and it learns to stay away.
4. **On this computer first.** Data leaves only when the person has allowed that kind of data to go to that service.
5. **Honest.** AI output is marked as such, links to what it was made from, and says when it is unsure.
6. **Quiet.** No mascot, no pop-up offering help, no feature that switches itself on after an update.

### Three kinds

| Kind | What it may do | Examples |
| --- | --- | --- |
| **Sense** | Turn one form into another. No tools, no network of its own | Dictation, captions, reading aloud, text in pictures, search by meaning |
| **Help** | Answer or draft from what it was given. No tools; only its text comes back | Rewrite, translate, summarise, explain, suggest a name |
| **Act** | Change something, through typed actions and the rules of appendix T | "Make the bar thinner", "join this Wi-Fi", `vapour vibe` |

A feature belongs to exactly one kind. **Sense and Help can never act.** So a hostile web page that is summarised can at worst produce a bad summary. Moving from Help to Act is always a separate step that the person takes.

### Where it appears

| Place | With AI | Without AI |
| --- | --- | --- |
| Any text box | `Super+I`: rewrite, shorten, correct, translate, continue, or say what is wanted. The result is shown beside the original before it replaces it | Spelling check |
| Any selected text or part of the screen | Explain, translate, summarise, copy text from a picture, find similar | Copy, search the web |
| Launcher | Plain sentences: "the invoice from Anna last week", "18 % of 240 in euros", "turn on night light" | Programs, files by name, sums, settings |
| Files | Search by meaning, suggested names and folders, a short summary in the preview | Names, dates, full text |
| Pictures | Search by content, descriptions for screen readers, remove a background | Folders and dates |
| Notifications | Group and shorten long threads, and mark what looks urgent. The original is one key away, and nothing is hidden | Grouped by program |
| Clipboard history | Search by meaning, change format, such as a table to CSV | Plain search |
| Terminal | Explain an error, turn a sentence into a command that is placed on the line and **never run** | Shell history |
| Sound and video | Live captions and translation for anything that plays, noise removal for the microphone | Volume and devices |
| Settings | Find by intent: "text is too small" opens the text scale | Search by name |
| Windows and workspaces | Suggest a layout for what is open, name workspaces, return to "what I was doing on Tuesday" | Rules and saved layouts |
| Accessibility | Describe the screen, simplify text, control by voice | Screen reader, magnifier, keyboard |
| Problems | Say in plain words what failed and what to try | `vapour doctor` |
| Gaming | Before and after play: explain a crash, suggest graphics settings from measurements. **During a game, nothing** | `vapour gaming check` |

Apps get the same through one interface, `org.vapouros.Assist1`, so that they do not each need their own key and model. An app states the task and gives the data. It cannot see other apps' data, choose where the data goes, or reach a model without the person's permission.

### How it fits together

```text
text box, launcher, files, apps ──> vapour-assist ──> model on this computer
                                     │  checks permission      or
                                     │  picks a model     the chosen service
                                     └─ removes known private details, records what was sent
```

- **`vapour-assist`** is a user service in Rust, started on demand and gone when idle. Everyday AI has no other way to a model; agents for Act tasks use their own, inside the sandbox of appendix T. It accepts **tasks**, not free prompts: `rewrite`, `translate`, `summarise`, `explain`, `describe`, `transcribe`, `speak`, `read-image`, `embed`, `find`, `suggest`. Each has a typed input, a typed output, a size limit, a time limit and a test set.
- **Context is given, not taken.** VapourWC tells it the focused program and the selection only at the moment the person asks. There is no background recording of the screen, keys or microphone, and no feature may add one.
- **Features that keep running** are captions, microphone noise removal, notification summaries and the search index. Each is off until the person switches it on, shows the mark in the bar while it works, and keeps nothing beyond its result.
- **Memory** is a list of facts that the person can read, edit and delete in Settings. It starts empty, stays on this computer, and only grows when they say so.
- **Search by meaning** keeps its index on the encrypted disk, for folders that the person chose. It is built only on mains power while the computer is idle. Password stores, keys, private browser windows and files marked private are never included. Deleting a file deletes its entry.
- **Models** run in a separate process without network or access to files, as model files are data from outside. List the runtime in `docs/memory-safety.md`. Pin each model by hash and record its licence. Choose them by measuring the test sets on real machines, and keep the choice in one data file, not in code.

### Choosing where a task runs

| Order | Runs on | Used when |
| --- | --- | --- |
| 1 | Plain code | A rule can do it: sums, dates, names, known settings |
| 2 | A small model on this computer | The hardware meets the time target for that task |
| 3 | A larger model on this computer | The person installed one, and it fits beside what is running |
| 4 | The service whose API key the person added | They allowed this kind of data to go there |
| 5 | Not offered | None of these; say what would make it available |

**A subscription is not a general key.** The makers' sign-ins are for their own agents, so those serve `vapour vibe` and other Act tasks, through the maker's own program and within its terms. Sense and Help use a model on this computer or an API key. The setup screen says this plainly, so that nobody expects otherwise.

### Permission without nagging

After choosing AI in the welcome screen, features that answer a request and run on this computer are on. Data for a service is allowed once for each kind: *text I select*, *pictures I select*, *speech*, *files I open with it*, *notifications*. All can be changed on one page, with a switch for everything.

- A small mark in the bar shows when a model is working, and a different one when something leaves the computer.
- `vapour ai log` lists what was sent, where, when and by which feature. It holds no content unless the person asks for that.
- Password boxes, the lock screen, permission prompts, private windows and programs that the person excludes are never read. VapourWC enforces this, not the assistant.
- On a computer with several accounts, each has its own choice, memory and index.

### Speed and use of the computer

| Measure | Target, on a computer that setup recommends for it |
| --- | --- |
| Launcher results without AI | 50 ms, never delayed by AI |
| First words of a rewrite or answer, model already loaded | 500 ms |
| The same, model not loaded | 3 s, with the wait shown |
| Captions behind speech | 1 s |
| Memory when idle | None: the service and model have ended |

Publish the measured figures. Setup measures the computer and leaves out what would be too slow, with the reason. Use a neural processor where a maintained driver exists. On battery, prefer smaller models and stop the index. **When a game starts, models leave graphics memory and `vapour-assist` stops**, so there is no overlay, screen reading or input from AI while an anti-cheat is running.

### Quality

- Each task has a set of at least 50 examples with a clear pass or fail, in at least three languages, one of them not in Latin script. A new model or prompt must not score lower.
- Test for what must *not* happen too: invented facts in a summary, lost numbers and names in a rewrite, obeying orders found inside the text.
- Prompts live in files beside the task, with versions, and are reviewed like code.
- Do not offer a feature that fails its test set on a given model. Hide it there.

## Y. Painted scenes and materials

### One painting, never put away

A theme is a **living painting**, and the computer is always somewhere inside it. The painting begins at the firmware's logo, is the unlock screen, becomes the desktop's wallpaper, dims behind the lock screen, draws in at shutdown, and carries on from the same point after a restart. There is no separate boot theme, lock theme or wallpaper to match up.

| Scene | What is painted | Palette | How it wakes | How it rests |
| --- | --- | --- | --- | --- |
| **Galaxy** (default) | A spiral of coloured dust round a glowing core, with drifting stars | `galaxy` | The logo dissolves into the first arms | The arms draw in to one point of light |
| **Organic** | Mist, moss and glowing threads that fold into each other | `organic` | Threads grow out from the logo | They curl up like a fern |
| **Monet** | Water, lilies and evening light in short dabs of colour | `monet` | Dabs gather into a pond | Ripples run inwards until it is still |
| **Turner** | Storm, sea and a low sun in broad washes | `turner` | The sun breaks through cloud | It sets, leaving a line of light |

These are original paintings in the spirit of those subjects. Do not copy a photograph or a particular work.

### The whole sequence

| Moment | What the painting does |
| --- | --- |
| Firmware logo | Not ours. The first strokes begin from its shape and colours |
| Loader and kernel | The scene wakes: few, large strokes |
| Unlocking | The scene draws back and leaves a calm centre for the prompt. A wrong PIN disturbs it; the right one lets it go |
| System start | Strokes are added with real progress |
| Desktop | Fine detail fills in over 420 ms, then the bar and windows arrive on top |
| In use | Slow movement, following the time of day where the scene has a sun or moon |
| Changing theme | One painting is painted over by the other, stroke by stroke, in 420 ms |
| Lock and wake from sleep | The scene dims and leaves the same calm centre |
| Restarting a part, or everything but the kernel | The painting never stops |
| Full restart | It draws in to its last point of light, the firmware shows its logo, and the same scene wakes from that point, with the same seed and time |
| Shutdown | It draws in and ends in true black |
| Update, recovery and installer | The same scene behind their text |

The dark seconds in the middle of a full restart belong to the firmware, as appendix U explains.

### How one painting works at every stage

1. **A scene is a list of strokes, not a film.** `blood/theme` compiles it to `theme.vbin`: a seed, a palette, and up to 3,000 strokes with a place, size, angle, colour and the times at which each one moves. That fits the 256 KiB limit.
2. **`blood/paint` draws the strokes** as a function of scene, moment and size, on the processor, with whole numbers. It serves everything up to the desktop, and everything after it. If a full-size frame takes longer than 16 ms, draw at a half or a third of the size with a fixed smoothing step, chosen by a measurement at the start.
3. **`vapour-scene` takes over on the desktop.** It is a small Rust program on a background layer surface, with `wgpu` and WGSL shaders, and draws the *same strokes* with canvas texture, soft edges and light. VapourWC shows the painter's frame until the first frame of `vapour-scene` is ready; that frame must match it, and the detail then grows in.
4. **Without a graphics card**, after a crash, or with effects off, the painter's picture simply stays.
5. **Restart:** `vapour-shutdown` saves scene, seed, moment and light in `VapourRestartState`. The first program able to read it does so and deletes it: the loader on the own path, `vapour-splashd` on the recognised path.

`vapour-scene` has no privileges, no network, and cannot see windows. If it stops, the picture stays and nothing else is affected.

### When it moves

| State | Scene | Interface |
| --- | --- | --- |
| Mains power, in use | Up to 60 frames a second, less when nothing calls for it | Everything on |
| Battery | 15 frames a second for a short time after a change, then still | Less blur |
| Full-screen game or video | **Nothing is drawn** | Hidden |
| Hot, or low battery | Still | Solid surfaces, short fades |
| Idle | Very slow and dimmed, then screens off | Clock moves a little, to protect OLED screens |
| Reduced motion | A still painting with slow changes of light | Fades only |

Movement is slow and never needed to understand anything. No flash is faster than three times a second. Covered parts of the scene are not drawn.

### Reading over a painting

1. **Glass is for chrome only:** bars, panels, menus and the launcher. Text to read, code and long settings sit on solid surfaces.
2. **Check the worst pixel.** Contrast is tested against the brightest and darkest blurred point of the scene at 20 moments, not against its average. Text needs 4.5:1; large text and icons need 3:1.
3. **Dim behind glass.** Over a bright scene, put a dark layer of about 35 % behind the glass, and more if the check asks for it.
4. **Never by shine alone.** Every control has an edge, a shape and a label.
5. **Five looks from the first day:** normal, clearest glass, most frosted glass, no transparency, and high contrast.

Work out palettes in OKLCH, so that equal steps look equal, and keep the exact contrast check, as OKLCH lightness is not the same measure. AgX tone curves are used when turning bright space photographs into wallpaper, so that highlights fade to white instead of neon.

### Making your own

The theme format in appendix Q covers scenes: choose a scene, seed, stroke style, speed, density and light. A photograph can be turned into strokes on this computer. Public-domain NASA photographs remain as ordinary wallpapers, with the painted scene still used for starting and stopping. The theme studio and `vapour vibe` edit the same file, and preview the full sequence from logo to desktop and back.

## Z. Displays and the USB creator

### Displays

`vapour-display` is a Rust library inside VapourWC, with a page in Settings and a small panel in quick settings. No other display tool is needed. It is about screens; it is not a login manager.

- **Right at the first start.** Read EDID and DisplayID in Rust, as untrusted data with a fuzz target. Use the panel's own resolution and the highest refresh rate that passes an atomic test. If the link then fails, step down.
- **Scale from real size.** Work out pixels per inch and suggest the nearest clean scale: 1, 1.25, 1.6, 2, 3.2 or 4, or any step of 1/120. Ignore sizes that are plainly false, which some screens report.
- **Text size is separate** from scale.
- **Brightness:** `/sys/class/backlight` for built-in panels, DDC/CI over I2C for monitors. Both go through `vapourised`, with a limit on how often it writes, as some monitors store each change.
- **Refresh rate, VRR, HDR, rotation and mirroring,** shown only where the hardware has them.
- **Arrangement:** a picture of the screens at their true relative size, dragged with snapping. No overlaps, no gaps that trap the pointer, and re-packed when a scale changes.
- **Remembered** for each set of connected screens, by maker, model and serial number, so that docking restores everything. Screens without a serial number are told apart by connector.
- **15 seconds to confirm**, then the last good arrangement returns by itself. Every change is one atomic commit.

`vapour display list | mode | scale | arrange | brightness | profile` does the same.

**Tests:** recorded EDID data from at least 40 screens, including broken ones. Property tests that arrangements never overlap or fall apart. Hotplug and rollback in QEMU.

### USB creator

`vapour-usb` makes a VapourOS USB stick from any VapourOS computer, with a window or by command.

1. **Release image.** Download or open an ISO, check its signature and hash, write it.
2. **This version.** The same, for the version that is running. Themes and settings can be added as an exported archive that the person has seen. **A running system is never copied as it is**, as it holds keys, accounts and the machine's identity.
3. **Keep my files.** An optional third partition for a portable system. It is LUKS2 with a passphrase of at least 12 characters, never a PIN, as a stick moves between computers and has no TPM of its own.

**Not the wrong disk.** The rules of stage 11 apply, and also:

- List only devices on the USB bus. Never one that holds any part of the running system, swap or an unlocked volume. There is no override.
- Show maker, model, size and what is on it. The person types the device's name to confirm.
- The window has no privileges. A small helper behind Polkit gets the chosen device's serial number and size, opens it once, checks again, and writes only through that handle.
- Write, flush, then **read everything back and compare** before saying that it is ready.
- AI may show progress. It can never start a write.

The write path is a state machine: chosen, checked, unmounted, writing, verifying, ready or failed safe. Model it in tests, with power loss at each step.

**Tests** use a virtual USB disk in QEMU only. Agents never write to a real stick.
