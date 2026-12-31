# Secure Boot on the live ISO and installed system

Fortnite has **not** been run from this tree.

## What this repository can do

- **Live ISO:** The UEFI menu boots stock Arch `linux` with integrity-oriented cmdline flags. The image includes `shim`, `sbsigntools`, `mokutil`, `openssl`, and `zstd` so a live session can run `vapour sign shim` and the owner MOK flow when `/efi` is mounted.
- **Probes:** `vapour gaming status` reports firmware Secure Boot state via `mokutil --sb-state` when available.
- **Plans:** `vapour sign secure-boot` lists live and install boundaries without writing firmware.

## What still blocks firmware Secure Boot **on** while using the live desktop

The archiso loader loads an **unsigned** `vmlinuz-linux` from the ISO. UEFI with **Secure Boot enforcement enabled** normally refuses that path unless the binary is signed with a key already in firmware `db` (or you enroll a custom key). This tree does not ship a Microsoft-signed UKI for the live kernel and does not run archiso signing in Blood CI.

**A successful live session with firmware Secure Boot enforcement has not been demonstrated here.**

## Installed system

There is still **no disk installer** in this tree. After a hypothetical install, Secure Boot-on boot needs either:

- The **recognised EAC path** (`linux-cachyos-eac`, well-known keys) — see [`docs/eac-recognised-path.md`](eac-recognised-path.md), or
- The **owner path** (`vapour sign shim`, owner MOK, `linux-vapour` UKI) — see [`docs/own-key-signing.md`](own-key-signing.md). `linux-vapour` is not built here.

`vapourised --profile gaming` installs `sbctl` and the signing packages; it does not enable firmware Secure Boot or sign the live kernel.

## Verify in QEMU (operator)

Use OVMF with Secure Boot enabled, TCG if no KVM, and an ISO built from this tree. If enforcement is on and the loader is still unsigned, the expected result is a firmware refusal—not a desktop. Document that outcome rather than claiming the live session works with Secure Boot on until a signed chain is actually built and booted.