# VapourOS First Boot, Recovery & Rollback

VapourOS treats boot failures, forgotten PINs, and bad updates as first-class recovery flows — never dead ends.

## 1. First Boot & Your LUKS2 PIN
- On first boot, VapourOS unlocks your encrypted root volume directly into the desktop session (no extra greeter) using a **6-digit LUKS2 PIN** (`vapour-boot`).
- Weak patterns (repeated digits like `111111`, sequential runs like `123456`, common PINs) are rejected before enrollment (`vapour boot pin <PIN>`).
- **Save your 32-character hex recovery key** somewhere offline during setup (`vapour boot recovery <KEY>`).

## 2. Automatic 3-Try Boot Fallback
- Every installed UKI carries a `+LEFT-DONE` boot counter (`vapour-linux+3-0.efi`).
- Each boot attempt decrements `LEFT`. After a healthy desktop start, tries renew back to `3`.
- If a kernel update fails to boot 3 times (`+0-3`), `vapouros-boot` automatically skips the spent entry and boots the **`linux-lts`** fallback UKI (`/efi/EFI/Linux/linux-lts+3-0.efi`).

## 3. When VapourOS Cannot Start
1. **Pick the fallback kernel:** Hold `Space` at UEFI boot to open the `systemd-boot` menu and select **`linux-lts`**.
2. **Unlock with your recovery key:** After too many wrong PIN tries, VapourOS transitions to the 32-hex recovery prompt without wiping your disk.
3. **Roll back Btrfs root (`@`):** VapourOS keeps your `@home` untouched and preserves the newest 5 automatic `@` snapshots (`vapour-snap`). Switch `@` atomically to the last known-good snapshot and reboot.

## 4. Quick CLI Diagnostics
```sh
vapour status                     # Live EFI, TPM 2.0, lockdown & block probe
vapour recovery                   # Print this recovery & rollback checklist
vapour boot order                 # Inspect UKI priority order
vapour themes export stardust gtk # Export GTK4/Qt6 theme tokens
```
