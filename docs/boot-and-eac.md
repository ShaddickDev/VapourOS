# `vapouros-boot` and the Easy Anti-Cheat check

VapourOS boots through its own Pure Blood boot manager logic in [`packages/vapour-boot/`](../packages/vapour-boot/boot.blood) (`vapouros-boot`).

## 1. Dual Boot Paths (`BootPath`)

| Boot Path | Entry Pattern | Trust Chain | Purpose |
| --- | --- | --- | --- |
| **`OwnSigned`** | `vapour-linux+3-0.efi` | VapourOS-signed UKI | Daily desktop, custom kernel tuning, Btrfs snapshot boot (`snapshot-*.efi`) |
| **`EacRecognised`** | `vapour-linux-eac+3-0.efi` | Unmodified `linux-cachyos-eac` and its signed boot manager | Easy Anti-Cheat titles. This tree does not build that kernel |

`vapour-kernel` is the image contract those paths use. `choose_for_path` returns `linux-vapour` or `linux-cachyos-eac` with `built_here = false`. The own-image spec is 1000 Hz, preempt, ntsync, BORE, lockdown integrity, forced module signatures, and no kexec or hibernation. That spec is not a compiled kernel. `vapour-stage` opens its theme loop from `BootHandoff.theme_id`, so the splash and the background are one scene and Plymouth is not involved.
| **Fallback** | `linux-lts+3-0.efi` | Pinned LTS kernel | Automatic recovery when primary entry reaches `0` tries left |

- **LUKS2 PIN Unlock — No Login Greeter (`luks_pin.blood`):** Unlocking the encrypted LUKS2 root volume once at boot with a 6–16 digit PIN (rejecting repeated/sequential PINs, exponential backoff `2s → 16s`, escalating to the 32-char recovery key after 5 failures) sets `BootHandoff.skip_greeter = true` and hands straight into the user's `vapour-comp` desktop session with zero secondary display manager or greeter screen. (Argon2id/AES-XTS runs exclusively in Arch `cryptsetup` / kernel `dm-crypt`.)
- **Boot Counting (`BootCounter`):** Every entry starts at `+3-0`. `vapouros-boot` decrements `tries_left` before launch, renews tries to `3` on healthy desktop start, and automatically falls back to `linux-lts` if an update fails three times.
- **Flicker-Free Handoff (`BootHandoff` v2):** Writes a 60-byte CRC32-protected framebuffer handoff record so the boot splash dissolves seamlessly into `vapour-comp`. `decode_handoff_v2` accepts a record only when the length, CRC32, magic and version all match.
- **Entry names:** `name.efi`, `name+LEFT.efi` and `name+LEFT-DONE.efi`. A spent entry (`LEFT` = 0) is skipped. On the own-signed path the order is newest kernel, then snapshot, then `linux-lts`. On the recognised path only an `-eac` kernel is chosen. Version order treats digit runs as numbers (`7.10` after `7.9`) and puts `-rc` before its release.
- **Windows chain:** `chain eac` returns `\EFI\Microsoft\Boot\bootmgfw.efi`. The own-signed path refuses the chain, so Secure Boot is not switched off to reach Windows.
- **Recovery key:** after 5 failed PINs the flow is the recovery prompt. A valid key is 32 hex characters and not a repeated character. A valid key sets the same direct session as a correct PIN.

## Commands

`dispatch` is the whole command surface. It takes the argument list and returns text. It does not open files, EFI variables, or `cryptsetup`.

| Command | Result |
| --- | --- |
| `classify FILE` | `eac-kernel`, `kernel`, `snapshot`, `fallback`, or `windows` |
| `try FILE` | Next counted file name, or `spent` |
| `renew LEFT DONE` | Healthy counter, tries restored to 3 |
| `select PRIMARY_LEFT FALLBACK_LEFT` | `0` for the primary entry, `1` for fallback |
| `order own\|eac FILE...` | Bootable names, best first, or `none` |
| `handoff-encode ...` | Hex of the 60-byte handoff record |
| `handoff-verify HEX` | `ok` plus the decoded fields, or `bad` |
| `pin PIN` | PIN verdict |
| `unlock 0\|1 FAILS` | `pin`, `backoff:N`, `recovery`, or `direct` |
| `recovery KEY` | Recovery verdict and the flow it produces |
| `eac SB own\|eac LOCK MOD TPM NODEBUG RUNTIME` | One of the eight EAC statuses |
| `chain own\|eac` | Windows EFI path, or a refusal on the own-signed path |

## 2. Easy Anti-Cheat check (`eac.blood`)

`vapour_boot.check_eac_ready` answers from the 7 facts it is given. It does not inspect a running machine, and it does not start a game:
1. **UEFI Secure Boot enabled** (`SecureBootDisabled`)
2. **Recognised unmodified boot chain** (`UnrecognisedBootChain`) — never modifies upstream-signed binaries
3. **Kernel Lockdown in `integrity` mode** (`KernelLockdownMissing`)
4. **All loaded kernel modules signed** (`UnsignedKernelModule`)
5. **TPM 2.0 active** (`Tpm2Missing`)
6. **No `kexec` or unsigned kernel debug flags** (`DebugOrKexecEnabled`)
7. **EAC runtime present** (`EacRuntimeMissing`)

> **What this gate does not cover.** Epic's Easy Anti-Cheat Linux v2 announcement of 14 October 2026 also requires measured boot, an IOMMU with passthrough off, an active BPF LSM, and a kernel signed by a key on Epic's well-known list. Those are recorded on the `vapour-build` branch, in `crates/vapour-secureboot/data/requirements.toml` and `kernel/options.config`. Epic's list does not include a VapourOS key, so a protected title still uses the recognised path (`linux-cachyos-eac` and its signed boot manager). Fortnite has not been run from this tree. The own-signed path still refuses the Windows chain; `chain eac` keeps Secure Boot on and returns `\EFI\Microsoft\Boot\bootmgfw.efi`.
