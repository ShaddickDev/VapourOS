# Owner shim / MOK signing for `linux-vapour`

This is the planned owner-MOK process for a `linux-vapour` UKI the operator must build. This tree does not compile `linux-vapour`, join that UKI, or boot it. A full shim boot has not been run from this branch.

It is **not** the Fortnite / Easy Anti-Cheat path. EAC Linux v2 accepts well-known keys and an unmodified `linux-cachyos-eac` boot chain. An owner MOK is an unknown key. Fortnite has not been run from this tree.

Blood does not generate keys or compute signatures. Arch OpenSSL, `sbsigntools`, `mokutil`, and the kernel `sign-file` script do that work. `vapour-sign` only names the paths and refuses EAC artifacts. `vapour-sign-helper` runs as root through Polkit.

## What you need

```sh
sudo pacman -S --needed openssl sbsigntools mokutil zstd shim
vapour sign shim --confirm
```

`vapour sign shim --confirm` copies a **Microsoft-signed** `shimx64.efi` from Arch `shim` or AUR `shim-signed` to `/efi/EFI/VapourOS/shimx64.efi` and checks it with `sbverify`. Blood does not sign shim. A self-signed shim does not boot on default Secure Boot firmware until you enroll your own key separately.

Firmware that trusts Microsoft can then start shim. Shim must then start a loader signed by your enrolled key. `vapour sign boot --confirm` signs systemd-boot and the kernel that loader starts, and places the signed loader where shim looks for its next stage.

This tree does not compile `linux-vapour`. Build or install that kernel separately, then point `packaging/arch/vapour.preset` `default_kver` at `/boot/vmlinuz-linux-vapour` before `mkinitcpio -p vapour`.

## Process

```sh
vapour sign plan
vapour sign status
vapour sign keys --confirm
vapour sign boot --confirm
vapour sign uki --confirm
vapour sign modules /usr/lib/modules/<ver>-linux-vapour --confirm
vapour sign enroll --confirm
```

1. `keys` writes `/var/lib/vapour/secureboot/MOK.key` (mode 600), `MOK.crt`, and `MOK.cer`. It refuses to replace an existing key.
2. `uki` signs `/efi/EFI/Linux/vapour-linux+3-0.efi` with `sbsign` and checks it with `sbverify`. It refuses when `/boot/vmlinuz-linux-vapour` is missing, or when `vapour.preset` still names stock Arch `linux`. The shipped preset wraps stock `linux` under that UKI name.
3. `modules` signs every `.ko` / `.ko.zst` under a `linux-vapour` modules directory so `module.sig_enforce=1` still holds.
4. `enroll` runs `mokutil --import`. Reboot, open MokManager, and confirm **VapourOS Owner MOK**.
5. `boot` signs systemd-boot and `/boot/vmlinuz-linux`, the kernel this tree actually boots, places that signed kernel on `/efi` when the ESP is mounted there, and writes a Type 1 entry when the loader directory exists. Live UEFI boot uses the `ARCHISO_EFI` image. Extract that image and run `vapour sign boot ROOT --confirm` on the extracted root. A mounted ISO9660 tree is refused.
6. Boot firmware → shim → signed systemd-boot → signed kernel. The UKI step stays refused until `linux-vapour` exists.

Every write needs `--confirm`. The helper refuses `linux-cachyos-eac`, `vapour-linux-eac`, shim binaries, and paths that contain `..`.

## EAC and other boot options

Keep a separate recognised entry if you later boot Fortnite: unmodified `linux-cachyos-eac`, Microsoft / well-known keys, TPM 2.0, measured boot. Do not treat an enrolled owner MOK as EAC-ready. Epic’s notes also say a custom key for other boot options belongs in firmware `db`, while enrolled MOKs are visible to the protected-title key check.

The own-signed path still refuses the Windows chain. Use `vapour boot chain eac` only on the recognised path.
