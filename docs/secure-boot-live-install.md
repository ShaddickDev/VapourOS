# Secure Boot on the live ISO and installed system

Fortnite has **not** been run from this tree. Firmware Secure Boot boot of the VapourOS desktop has **not** been run. Signing the files is not that evidence.

## Chain

The live ISO lists `shim`, `sbsigntools`, `mokutil`, `openssl`, and `zstd`. `vapour gaming status` reports firmware Secure Boot state via `mokutil --sb-state` when available. `vapour sign secure-boot` lists live and install boundaries without writing firmware.

Omarchy's Secure Boot layout, which this tree follows for the files it actually boots:

1. Optional Microsoft-signed shim. Arch `shim` itself is unsigned; `vapour sign shim --confirm` stages a shim only after `sbverify` accepts a Microsoft signature.
2. Shim starts `EFI/VapourOS/grubx64.efi`, which is systemd-boot signed by the owner key. Upstream shim loads `grubx64.efi` by default. Omarchy's own shim, still in review, loads `systemd-bootx64.efi` instead.
3. systemd-boot loads a signed `vmlinuz` and an unsigned initramfs. The initramfs is not a PE image. Omarchy leaves it unsigned for the same reason.

`vapour sign boot --confirm` signs the installed kernel at `/boot/vmlinuz-linux` and the systemd-boot binaries it finds. When `/efi` is mounted, it also places that signed kernel at `/efi/vmlinuz-linux` and copies the unsigned initramfs beside it.

Live UEFI firmware boots the `ARCHISO_EFI` FAT image. That image holds `EFI/BOOT/BOOTx64.EFI` and `arch/boot/x86_64/vmlinuz-linux`. Extract it and run `vapour sign boot ROOT --confirm` on the extracted root. A mounted ISO9660 tree is refused, because signing those copies does not change the image firmware loads. Rebuild the ISO after the signed EFI image is written back.

The owner key is not enrolled by that command. Until it is enrolled, firmware with Secure Boot enforcement refuses the signed files.

## What is still not this path

- `linux-vapour` is not compiled here. The UKI sign command still refuses a missing own kernel.
- `linux-cachyos-eac` stays unmodified. An owner key is not an Easy Anti-Cheat key.
- `vapour-install` can write an installed system, with optional LUKS2 through Arch `cryptsetup`. A firmware Secure Boot boot of that installed system has not been run.

## Verify

Use OVMF with Secure Boot enabled. A signed chain that firmware accepts is the evidence. Do not treat the presence of the sign command as that evidence.
