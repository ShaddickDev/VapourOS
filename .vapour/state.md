# Build state

Keep this under 80 lines. Update it before every commit made while building.

- **Status:** planning. The build has not started, and starts only when the owner says so.
- **Stage:** none. Stage 1 is first.
- **Last passing gate:** none.
- **Code:** none. The repository holds documents only.

## Next exact step

When told to build, start stage 1:

1. Unpack Blood 0.0.25 as section 1 of the plan says, and read its skill and trap list.
2. Read <https://docs.tangled.org/spindles>.
3. Create `rust-toolchain.toml`, `Cargo.toml` with the lints from appendix W, `deny.toml`, and `xtask` with `verify`.
4. Add one small crate and one small Blood library, each with a test.
5. Write `.tangled/workflows/`, then run the gate.

## Blocked

Nothing.

## Machine, checked 28 December 2026

| Item | Found |
| --- | --- |
| Memory, threads, disk | 15 GB, 12 threads, 397 GB free. `/tmp` is a 7.8 GB memory disk |
| Push to `origin` | Works over SSH |
| Rust | `rustup` with stable 1.101.0 and an undated nightly; `x86_64-unknown-uefi` is installed for stable |
| VM tools | `/dev/kvm` is writable, QEMU 11.1.3, `swtpm`, `xorriso`; OVMF is in `/usr/share/edk2/x64/`, with a Secure Boot build |
| Containers | Rootless `podman` 6.2.1 with subordinate IDs |
| Also there | `clang` 23.1.5, `cargo-deny`, `cargo-audit`, `cryptsetup`, `mkfs.btrfs`, `sbsign`, `nft` |
| Missing | Blood, `wasm2c`, `ld.lld`, `wasm-ld`, `cargo-vet`, `cargo-fuzz` |

Get missing tools without `sudo`: unpack Blood and `wasm2c` as the plan says, use `cargo install --locked` for Cargo tools, and use the build container for the linkers.
