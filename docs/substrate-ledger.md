# Substrate Ledger

Honest inventory of external Linux, GPU, and cryptographic substrates that VapourOS interfaces with rather than re-implementing in Blood.

| Domain | External Substrate | Quarantine / Boundary Rule |
| --- | --- | --- |
| Kernel & Drivers | Linux kernel (DRM/KMS, `evdev`, `io_uring`, `DRM_ACCEL`, Landlock, seccomp, cgroups v2) | Interfaced via OS device nodes and kernel syscalls; never re-implemented in userspace. |
| GPU & Display | Mesa / Vulkan / atomic DRM/KMS / explicit sync (`sync_file`) | `vapour-comp` and `vapour-render` compute deterministic commit plans and colour/motion math in pure Blood; kernel/driver executes atomic page-flips. |
| Authentication & Privilege | Polkit (`org.freedesktop.PolicyKit1`) | Privileged USB flashing and system writes cross an explicit Polkit boundary (`vapour-usb`). |
| Disk Encryption & Signing | `cryptsetup` (LUKS2/Argon2id/AES-XTS), `sbsigntool`, OpenSSL / kernel `MODULE_SIG` | **Crypto Quarantine:** unaudited Blood crypto (`std.crypto`, `pkg/tls`, `pkg/jwt`, `pkg/bls`, `pkg/kzg`, `pkg/merkle`, `pkg/secp256k1`) is strictly forbidden in auth, TLS, and disk-verification paths. |
| Transport TLS | OS-verified TLS stack (`openssl` / `gnutls` / kernel `kTLS`) | Never replaced by `pkg/tls`. |
| Accessibility & Portals | D-Bus (`org.a11y.atspi`, `org.freedesktop.portal.Desktop`) | `vapour-ai` projects semantic scene nodes and enforces protected-surface gates before any IPC leaves the compositor. |
