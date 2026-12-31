# Recognised Easy Anti-Cheat boot path

Fortnite has **not** been run from this tree. The live ISO boots stock Arch `linux` with EAC-oriented cmdline tokens; it does not ship `linux-cachyos-eac` or enable firmware Secure Boot by itself.

## What EAC needs

Epic’s Linux Easy Anti-Cheat v2 expects:

- UEFI Secure Boot on with **well-known** `db` keys (Microsoft / recognised vendors), not an owner-enrolled MOK alone
- Unmodified **`linux-cachyos-eac`** and its signed boot manager
- Lockdown `integrity`, signed modules, TPM 2.0, measured boot, IOMMU without passthrough, BPF LSM, and the EAC runtime
- Steam/Proton and Epic allowing the Linux client

The owner shim / MOK path for `linux-vapour` is separate and **not** EAC-ready. See [`docs/own-key-signing.md`](own-key-signing.md).

## Commands

```sh
vapour gaming eac-plan    # operator steps and honesty boundaries
vapour gaming status      # host probes (not an EAC-ready verdict)
vapour boot eac ...       # pure policy gate from supplied facts
```

## Install outline (operator, outside this repo)

1. Install from CachyOS or another source that ships **unmodified** `linux-cachyos-eac`.
2. Build the EAC UKI: `mkinitcpio -p vapour` with preset `eac` (see `packaging/arch/vapour.preset` and `/etc/vapour/eac-cmdline`).
3. Enable Secure Boot with well-known keys; boot the recognised UKI at `/efi/EFI/Linux/vapour-linux-eac+3-0.efi`.
4. Run `sudo vapour update --profile gaming` for Steam/Wine packages (`vapourised` does **not** install the EAC kernel).

`vapourised` installs `sbctl` for key management on an installed system; it is not a substitute for the CachyOS EAC kernel package.