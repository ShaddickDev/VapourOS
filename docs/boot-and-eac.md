# `vapouros-boot` & Fortnite / Easy Anti-Cheat (EAC) Readiness

VapourOS boots through its own Pure Blood boot manager logic in [`packages/vapour-boot/`](../packages/vapour-boot/boot.blood) (`vapouros-boot`).

## 1. Dual Boot Paths (`BootPath`)

| Boot Path | Entry Pattern | Trust Chain | Purpose |
| --- | --- | --- | --- |
| **`OwnSigned`** | `vapour-linux+3-0.efi` | VapourOS-signed UKI | Daily desktop, custom kernel tuning, Btrfs snapshot boot (`snapshot-*.efi`) |
| **`EacRecognised`** | `vapour-linux-eac+3-0.efi` / upstream-signed chain | Unmodified Microsoft/upstream-recognised Secure Boot + TPM 2.0 chain | Easy Anti-Cheat titles and clean Secure Boot chain-booting |
| **Fallback** | `linux-lts+3-0.efi` | Pinned LTS kernel | Automatic recovery when primary entry reaches `0` tries left |

- **LUKS2 PIN Unlock — No Login Greeter (`luks_pin.blood`):** Unlocking the encrypted LUKS2 root volume once at boot with a 6–16 digit PIN (rejecting repeated/sequential PINs, exponential backoff `2s → 16s`, escalating to the 32-char recovery key after 5 failures) sets `BootHandoff.skip_greeter = true` and hands straight into the user's `vapour-comp` desktop session with zero secondary display manager or greeter screen. (Argon2id/AES-XTS runs exclusively in Arch `cryptsetup` / kernel `dm-crypt`.)
- **Boot Counting (`BootCounter`):** Every entry starts at `+3-0`. `vapouros-boot` decrements `tries_left` before launch, renews tries to `3` on healthy desktop start, and automatically falls back to `linux-lts` if an update fails three times.
- **Flicker-Free Handoff (`BootHandoff` v2):** Writes a 60-byte CRC32-protected framebuffer handoff record so the boot splash dissolves seamlessly into `vapour-comp`.

## 2. Easy Anti-Cheat / Fortnite Readiness Gate (`eac.blood`)

`vapour_boot.check_eac_ready` verifies all 7 hardware and kernel invariants before entering an anti-cheat session:
1. **UEFI Secure Boot enabled** (`SecureBootDisabled`)
2. **Recognised unmodified boot chain** (`UnrecognisedBootChain`) — never modifies upstream-signed binaries
3. **Kernel Lockdown in `integrity` mode** (`KernelLockdownMissing`)
4. **All loaded kernel modules signed** (`UnsignedKernelModule`)
5. **TPM 2.0 active** (`Tpm2Missing`)
6. **No `kexec` or unsigned kernel debug flags** (`DebugOrKexecEnabled`)
7. **EAC runtime present** (`EacRuntimeMissing`)

> **Honest Note on Fortnite & Linux:** VapourOS provides full OS-level Easy Anti-Cheat readiness (UEFI Secure Boot, TPM 2.0, Kernel Lockdown, signed modules, unmodified recognised boot path, and `vapouros-boot` chain-booting). For titles whose publisher enables the Linux/Proton EAC runtime, this launches natively on Arch Linux. For **Fortnite**, Epic Games currently enforces a server-side policy blocking Linux/Proton clients regardless of OS configuration—`vapouros-boot` keeps Secure Boot and TPM 2.0 intact in `EacRecognised` mode so you can chain-boot a Windows EFI entry cleanly from the `vapouros-boot` menu without ever toggling Secure Boot in BIOS.
