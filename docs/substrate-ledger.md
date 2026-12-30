# Substrate Ledger (Arch Linux `x86_64`)

Honest inventory of external Arch Linux `x86_64` kernel, GPU, packaging, and cryptographic substrates that VapourOS interfaces with rather than re-implementing in Blood.

| Domain | Arch Linux Substrate | Quarantine / Boundary Rule |
| --- | --- | --- |
| Kernel & Hardware | Arch kernel device nodes (DRM/KMS `ioctl`, `/dev/i2c-*` DDC/CI, `/sys/class/backlight`, `/sys/block/*`, `O_DIRECT`, Landlock, seccomp, cgroups v2) | Interfaced via standard Arch kernel device nodes and syscalls; never re-implemented in userspace. The signed gaming kernel is `linux-vapour` on `vapour-build`. The kernel Easy Anti-Cheat can recognise is `linux-cachyos-eac`. This tree builds neither. |
| GPU, Audio & Init | `mesa` / Vulkan ICDs, `nvidia`, `pipewire`, `systemd`, `dbus-broker`, `systemd-boot`, `mkinitcpio` | `vapour-comp` and `vapour-render` compute deterministic commit plans and OKLCH/AgX math in pure Blood; Arch substrates execute page-flips and boot UKIs. |
| Packaging | `pacman` + `makepkg` (`packaging/arch/PKGBUILD`) | Arch Linux `x86_64` only; zero Nix or non-Arch packaging. |
| Privilege Elevation | `polkit` (`packaging/arch/polkit/org.vapouros.usb.policy`) | Privileged USB flashing crosses an explicit Polkit boundary (`vapour-usb-helper`). |
| Disk Encryption & Signing | `cryptsetup` (LUKS2/Argon2id/AES-XTS), `dm-verity`, `sbsigntool`, OpenSSL | **Crypto Quarantine:** unaudited Blood crypto (`std.crypto`, `pkg/tls`, `pkg/jwt`, `pkg/bls`, `pkg/kzg`, `pkg/merkle`, `pkg/secp256k1`) is strictly forbidden in auth, TLS, and disk-verification paths. |
| Transport TLS | Arch-verified TLS stack (`openssl` / `gnutls` / kernel `kTLS`) | Never replaced by `pkg/tls`. |
| Accessibility & Portals | `dbus-broker` (`org.a11y.atspi`, `org.freedesktop.portal.Desktop`) | `vapour-ai` projects semantic scene nodes and enforces protected-surface gates before any IPC leaves the compositor. |
