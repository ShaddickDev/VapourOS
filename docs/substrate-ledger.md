# Substrate Ledger (Arch Linux `x86_64`)

Honest inventory of external Arch Linux `x86_64` kernel, GPU, packaging, and cryptographic substrates that VapourOS interfaces with rather than re-implementing in Blood.

| Domain | Arch Linux Substrate | Quarantine / Boundary Rule |
| --- | --- | --- |
| Kernel & Hardware | Arch kernel device nodes (DRM/KMS `ioctl`, `/dev/i2c-*` DDC/CI, `/sys/class/backlight`, `/sys/block/*`, `O_DIRECT`, Landlock, seccomp, cgroups v2) | Interfaced via standard Arch kernel device nodes and syscalls; never re-implemented in userspace. `vapour-kernel` names `linux-vapour` and `linux-cachyos-eac`. This tree builds neither gaming kernel. Owner MOK signing does not produce that kernel. `vapour-build` is retired. |
| GPU, Audio & Init | `mesa` / Vulkan ICDs, `nvidia`, `pipewire`, `systemd`, `dbus-broker`, `systemd-boot`, `mkinitcpio` | `vapour-comp` and `vapour-render` compute deterministic commit plans and OKLCH/AgX math in Blood; Arch substrates execute page-flips and boot UKIs. |
| Packaging | `pacman` + `makepkg` (`packaging/arch/PKGBUILD`) | Arch Linux `x86_64` only; zero Nix or non-Arch packaging. The recipe text is written to that path by `blood run vapour_index.main` and may be committed. `vapour-apps` returns an install plan of native names and Flatpak refs. It does not invoke `pacman`. |
| Flatpak | `flatpak` + Flathub (`https://dl.flathub.org/repo/`) | `vapour-flatpak` plans Wayland, portals, and per-app GPU or network. It refuses host and home filesystem overrides. It does not invoke `flatpak`. |
| Privilege Elevation | `polkit` (`packaging/arch/polkit/org.vapouros.usb.policy`, `org.vapouros.sign.policy`) | Privileged USB flashing crosses an explicit Polkit boundary (`/usr/bin/vapour-usb-helper`). The helper is Blood with host caps; the write itself is Arch `dd`. Owner MOK generation, UKI signing, and `mokutil` enrollment cross `/usr/bin/vapour-sign-helper`. |
| Disk Encryption & Signing | `cryptsetup` (LUKS2/Argon2id/AES-XTS), `dm-verity`, `sbsigntools`, OpenSSL, `mokutil` | **Crypto Quarantine:** unaudited Blood crypto (`std.crypto`, `pkg/tls`, `pkg/jwt`, `pkg/bls`, `pkg/kzg`, `pkg/merkle`, `pkg/secp256k1`) is strictly forbidden in auth, TLS, and disk-verification paths. Owner shim/MOK signing for `linux-vapour` uses those Arch tools; see [`docs/own-key-signing.md`](own-key-signing.md). |
| Transport TLS | Arch-verified TLS stack (`openssl` / `gnutls` / kernel `kTLS`) | Never replaced by `pkg/tls`. |
| GitHub sign-in & upload | Arch `gh` (`github-cli`), `git`, host credential store | `vapour github login` starts `gh auth login`. Upload uses `git push` after the signed-in account matches `--as LOGIN`. Blood stores no token and implements no TLS. The live image lists `github-cli` and `git`. |
| Accessibility & Portals | `dbus-broker` (`org.a11y.atspi`, `org.freedesktop.portal.Desktop`) | `vapour-ai` projects semantic scene nodes and enforces protected-surface gates before any IPC leaves the compositor. |
