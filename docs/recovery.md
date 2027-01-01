# VapourOS First Boot, Recovery & Rollback

These steps describe a planned installed encrypted system. `vapour-install` can write an unencrypted root or a LUKS2 root unlocked by the install passphrase. It does not enroll a LUKS PIN, skip a greeter, or write a `linux-lts` UKI.

## 1. First Boot & Your LUKS2 PIN
- `vapour-boot` plans LUKS2 PIN policy: a 6-digit PIN, rejection of weak patterns, and a 32-character hex recovery key (`vapour boot pin <PIN>`, `vapour boot recovery <KEY>`).
- The live ISO does not unlock an installed root, skip a greeter, or enroll that PIN.
- Save a recovery key offline only after an installer exists that actually writes the encrypted root.

## 2. Automatic 3-Try Boot Fallback
- `vapour-boot` names counted UKI files (`vapour-linux+3-0.efi`) and a fallback name `linux-lts+3-0.efi`.
- This tree does not build those UKIs. The shipped preset still wraps stock Arch `linux` if someone runs `mkinitcpio -p vapour`.
- Live fallback is Safe Mode / Nomodeset on the same stock Arch `linux` kernel.

## 3. When The Live Image Cannot Start The Desktop
1. **Use the live Safe Mode entry:** Hold `Space` at UEFI boot, or pick the BIOS nomodeset entry. Both boot stock Arch `linux` with `nomodeset`.
2. **Installed `linux-lts`:** that name is a package `vapourised` can install. This tree does not write `/efi/EFI/Linux/linux-lts+3-0.efi`.
3. **Btrfs rollback names:** `vapour-snap` plans keeping `@home` and the newest 5 `@` snapshots. Nothing in this tree switches an installed `@` root.

## 4. Quick CLI Diagnostics
```sh
vapour status                     # Live EFI, TPM 2.0, lockdown & block probe
vapour recovery                   # Print this recovery & rollback checklist
vapour boot order                 # Inspect planned UKI priority order
vapour themes export stardust gtk # Export GTK4/Qt6 theme tokens
```
