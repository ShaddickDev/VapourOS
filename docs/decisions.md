# Architectural Decision Records

## ADR-001: 100% First-Party `anomalyco/blood` `v0.0.28`
- **Decision:** Replace all legacy Rust/C/script first-party code with a single clean `anomalyco/blood` `v0.0.28` workspace (`workspace.blood` + `Blood.toml` index, pinned `blood-0.0.28-linux-x86_64.tar.gz` SHA-256 `6722f48ec0407017595c0539682077132385607710f1657e3766884a6483365b`).
- **Note on manifests:** `blood v0.0.28` natively reads `workspace.blood` and per-package `package.blood`; `Blood.toml` stays in sync at the root as the canonical machine-readable index.
- **Rejected:** Mixing Rust and Blood crates across the same domain, or using `jkindrix/blood` algebraic-effect syntax.

## ADR-002: Arch Linux (`x86_64`) Only
- **Decision:** Target Arch Linux `x86_64` exclusively via `packaging/arch/PKGBUILD`, `packaging/arch/vapour.preset` (`mkinitcpio` UKI + `systemd-boot`), `packaging/arch/polkit/org.vapouros.usb.policy`, and an Arch Linux Tangled CI workflow. The PKGBUILD and `packaging/arch/iso/profiledef.sh` texts live in `vapour_index` and are written by `blood run vapour_index.main`. Those two names are not committed, because the knot counts them as Shell. The preset, the polkit policy, and the rest of the ISO profile stay in the tree. Blood does not run `makepkg` or `mkarchiso`.
- **Rejected:** Nix (`flake.nix`), Debian/Ubuntu, Fedora, macOS, Windows, and non-`x86_64` shims.

## ADR-003: Telemetry-First Display Manager, `Scale120` & 15-Second Rollback
- **Decision:** `vapour-display` computes optimal modes from EDID 1.4 / DisplayID 2.0 descriptors, divisor-clean `Scale120` presets (`1x`, `1.25x`, `1.6x`, `2x`, `3.2x`, `4x`), $M \times N$ matrix placement, and DDC/CI brightness, with mandatory 15-second rollback unless confirmed.
- **Rejected:** Unconfirmed blind mode switches that can leave a panel dark.

## ADR-004: Self-Installing Arch Vapour USB Safety Invariants
- **Decision:** `vapour-policy/usb.blood` and `vapour-usb` enforce hard refusal of internal disks, running-system disks, mounted partitions, drives `< 4 GiB`, serial-less devices, and unattended AI-agent invocations before planning GPT/FAT32 ESP/`BOOTX64.EFI` UKI writes behind Polkit.
- **Rejected:** Allowing raw block-device writes without removable + unmounted + serial + human-initiated checks.

## ADR-005: Strict Crypto Quarantine & WASM Sandbox
- **Decision:** Unaudited Blood crypto (`std.crypto`, `pkg/tls`, `pkg/jwt`, `pkg/bls`, `pkg/kzg`, `pkg/merkle`, `pkg/secp256k1`) is banned from production auth, TLS, and disk verification; those boundaries route to verified Arch Linux / kernel primitives (`docs/substrate-ledger.md`). `packages/applets-wasm/` enforces `caps: []` and `allow_ffi: false`.
- **Rejected:** Shipping unaudited cryptography or granting host FFI to applets.

## ADR-006: `vapouros-boot` Commands Stay Pure Policy
- **Decision:** Phase 6 finishes the boot manager as Blood policy plus a pure command dispatcher (`dispatch`). Entry parsing, boot order, the LUKS2 PIN and recovery-key checks, handoff encode/decode, the EAC gate, the enrolment verdict, and the Windows chain path do not touch disks, EFI variables, or key derivation. The EAC gate answers from caller-supplied facts: Secure Boot, the key record, the recognised path, lockdown, signed modules, TPM 2.0, no kexec, measured boot, the IOMMU, BPF, and the EAC runtime. `enrol_verdict` can refuse and still does not sign or write. Argon2id/AES-XTS stays in Arch `cryptsetup` / `dm-crypt`. The package keeps `caps: []`.
- **Rejected:** A host-capable boot binary inside this package, and any Blood implementation of LUKS cryptography.

## ADR-007: The Session Window Does Not Take the DRM Seat
- **Decision:** `vapour-desk` is the Blood desktop session: a dynamic tiling window and a control centre, drawn with `ui.app` on the host Wayland display. Frame planning calls `vapour_layout.solve_tile`, `vapour_comp.encode_xdg_configure`, and `vapour_comp.plan_atomic_commit`. Gap, bar style, bar edge, border, and radius are `vapour-policy` chrome. The compositor plan insets a tiled window by the border. Display rollback, scale, brightness, and the power governor call `vapour-policy` and `vapour-display`. The package keeps `caps: []`. `OWNS_DRM_SEAT` stays false.
- **Rejected:** A from-scratch DRM/KMS seat in this package, host sysctl/firewall/EFI writes, and treating the control centre as if it had replaced the host compositor.

## ADR-008: Session Modules Plan, They Do Not Take the Machine
- **Decision:** Kernel choice, the Blood-drawn theme loop, the session manager, model setup, the Odysseus helper, the game profile, Flatpak policy, and the app installer are Pure Blood packages with `caps: []`. The theme stage and the background share one theme id. Plymouth is not used. Odysseus stays an optional external helper: theme sync defaults off, Ajax is a name, and the package neither vendors the program nor reads the desktop. Flatpak's baseline remote is Flathub, with Wayland and portals on and host and home filesystems off. Install plans name pacman packages and Flatpak refs and mark every step unexecuted.
- **Rejected:** Building `linux-vapour` in this tree, taking the DRM seat, downloading model weights, copying Odysseus source, calling `pacman` or `flatpak` from these packages, and a Plymouth splash.

## ADR-009: The Installable Line Lives Here as Pure Blood
- **Decision:** The decisions of the installable system (`vapour-build`: firewall, network, VPN, clipboard, snapshots, updates, installer disk checks, hardware profiles, lockout, shutdown, and the part daemon) are Blood packages with `caps: []`. They plan and they check. They do not call nft, networkd, iwd, resolved, btrfs, WireGuard, or reboot, and they do not write a disk, store a VPN key, hash a secret, or compute a signature. Crypto, the DRM seat, UKI bytes, TPM commands, and package execution stay with the Arch substrate, as ADR-005, ADR-006 and ADR-008 already require. An Omarchy carry keeps `@home`, the person, and the existing LUKS volume, snapshots `@`, and names `@vapour` as the next root. It does not format home or re-encrypt. Those programs are not reimplemented here, and no `.rs` file is added. The `vapour-build` branch is retired: `main` is the only line.
- **Rejected:** Merging the Rust crates back into the canonical tree, and a second implementation of LUKS, Secure Boot signatures, or a from-scratch DRM seat.

## ADR-010: The Control Suite Plans and Explains
- **Decision:** `vapour-control` is one Ctrl+Space sheet of eight rooms and one search line, drawn by `vapour-desk`. The installer can see Official packages, one AUR pkgbase with the version the person saw, Flathub refs that pass `is_safe`, and one AppImage basename. A plan holds one origin. A newer catalogue generation makes a staged plan outdated. Arch applies the staged plan. Both packages keep `caps: []`. They do not call pacman, flatpak, makepkg, nft, networkd, iwd, resolved, or reboot, and they do not fetch a catalogue, write a disk, store a key, hash a file, or launch an AppImage. Search copies the index score locally, because depending on `vapour-index` would require `Fs` and `Stdio`. See `docs/control-plan.md`.
- **Rejected:** A module grid that performs the change, mixing origins in one plan, and granting filesystem capability so the sheet can call the index package.

## ADR-011: Keys, Motion, HDR, Boot, and the Image Plan Stay on the Sheet
- **Decision:** The control sheet and five prebaked skills stage the same wishes: a closed 16-row bind table, six motion durations, a four-stage boot scene, a Plasma 6 `wp_color_manager_v1` version 3 output (reference white 203 cd/m², UI surfaces stay sRGB), and an install-image plan whose UKI names match `packaging/arch/vapour.preset` and `packaging/arch/iso`. Arch performs the effect. Blood does not take the DRM seat, program an HDMI infoframe, hash the image, call `dd`, or accept a shell command as a key binding. An AI skill may fill the image wish only with `initiated_by_agent` forced true. With no AI installed the skills return the previous wish and the sheet still works. The mkinitcpio preset no longer names a splash bitmap that is not in the tree. Early firmware has no Blood window; boot customisation is the four-stage loop.
- **Rejected:** A shell-command bind, the frog color protocol, a Plymouth splash, a built ISO in CI, and an agent that writes the USB.

## ADR-012: The Session Card Is the Compositor Language
- **Decision:** `vapour-lang` is the session card, a line language read by `vapour-desk`. `vapourwc` is the compositor plan and `vapourwm` is the window manager. The card carries Look's gap, bar, edge, border, radius, and layout, plus a gaming plan: one niceness (gamemode or ananicy, never both), one `%command%`, Valve Proton unless anti-cheat asks for the Steam Linux Runtime build, NTSync on, and a 12 GiB shader-cache size. A foreign compositor, a DRM seat, Proton on NTFS, native Proton with anti-cheat, a microphone, or an out-of-range chrome value is refused. The package keeps `caps: []`. It does not start sched-ext, write an environment file, call gamemode, install an agent, or store a key. Arch performs those effects.
- **Rejected:** A Hyprland or Lua config as the source of truth, loading a BPF scheduler from Blood, and an agent installer that copies credentials.

## ADR-013: The Live Image Boots linux, and the UKIs Stay Installed
- **Decision:** `packaging/arch/iso` is a BIOS + UEFI (`bios.syslinux` + `uefi.systemd-boot`) profile an Arch host can build with `mkarchiso`. The live menu boots `linux` and `linux-lts` with `archisobasedir` and `archisosearchuuid`. The initramfs hooks include `archiso` and `archiso_loop_mnt`. They omit `memdisk` and the PXE hooks, because those commands are not in the image and a missing command aborts boot. They also omit the display-driver hook: the image build has no GPU, so that hook packs every display driver into both initramfs images and the ISO exceeds the GitHub asset limit of 2 GiB. `simpledrm` is the early console. Vendor drivers stay in the root filesystem, and the initramfs is zstd level 19. The image list names `mkinitcpio`, `mkinitcpio-archiso`, `arch-install-scripts`, `parted`, `syslinux`, `wlroots0.20`, `wireplumber`, `curl`, `git`, `sudo`, bare-metal Vulkan ICDs, and both microcode packages. The three installed UKI paths stay in `packaging/arch/vapour.preset` with `fallback_kver=/boot/vmlinuz-linux-lts`. On `tty1` the live shell auto-launches `/usr/bin/vapourwc -- /usr/bin/vapour-desk`. `systemd-firstboot` is a no-op on this medium, so the console is not asked for a timezone before the root shell.
- **Rejected:** A loader entry that points at a UKI the image does not contain, an `mkarchiso` job in CI, and a foreign compositor on the live seat.

## ADR-014: The Media Creator Names the Download and Does Not Write
- **Decision:** The Disk room is the media creator. Linux and Windows both name `vapouros-0.1.0-x86_64.iso`. The stick plan still refuses an unsafe target. `WRITES_DISK`, `CALLS_DD`, and `SHIPS_WINDOWS_WRITER` stay false. A chosen Look, layout, gap, bar, power, DNS, or stop control is drawn as the selected chip. The room list keeps the name on the button and the sentence under it.
- **Rejected:** A Windows writer binary, a second operating system in this tree, and a button that hides the value it already holds.

## ADR-015: The Annotated Tag Builds the Live Image
- **Decision:** ADR-013 keeps `RUNS_MKARCHISO` and `BUILDS_ISO` false in Blood. The annotated tag `v0.1.0` is the spindle job that builds `vapour`, `vapour-desk`, and `vapouros-0.1.0-x86_64.iso`, then checks the image with `sha256sum -c`. The knot blob limit is 50 MiB, so the published artifact is `SHA256SUMS.txt`, not the image. A verified checksum is a successful release. The checksum file is uploaded when `RELEASE_HANDLE` and `RELEASE_APP_PASSWORD` are set. The image file is the GitHub release asset `vapouros-0.1.0-x86_64.iso` on `ShaddickDev/VapourOS` tag `v0.1.0`, and the Tangled downloads row links to that file. A push to `main` does not build the image.
- **Rejected:** An `mkarchiso` job on every push to `main`, uploading the image as a knot blob, and hashing the image in Blood.
