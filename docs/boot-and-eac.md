# `vapouros-boot` and the Easy Anti-Cheat check

VapourOS boots through the `vapouros-boot` contract in [`packages/vapour-boot/`](../packages/vapour-boot/boot.blood). `/usr/bin/vapouros-boot` writes that contract. Blood `v0.0.29` cannot emit a UEFI PE boot manager, so firmware still starts systemd-boot on UEFI or syslinux on BIOS. Those loaders start stock Arch `linux`. The planned UKI `vapour-linux+3-0.efi` is not built, so that UKI cannot boot.

## 1. Dual Boot Paths (`BootPath`)

| Boot Path | Entry Pattern | Trust Chain | Purpose |
| --- | --- | --- | --- |
| **`OwnSigned`** | `vapour-linux+3-0.efi` | Planned own-signed UKI name | Names an installed UKI this tree does not build. Live ISO boots stock Arch `linux` |
| **`EacRecognised`** | `vapour-linux-eac+3-0.efi` | Unmodified `linux-cachyos-eac` and its signed boot manager | Easy Anti-Cheat titles. This tree does not build that kernel |

`vapour-kernel` is the image contract those paths use. `choose` returns `linux-vapour` or `linux-cachyos-eac`. `own_spec` records 1000 Hz, preempt, ntsync, BORE, lockdown integrity, forced module signatures, BPF in `lsm=`, IOMMU passthrough off, and no kexec or hibernation. `COMMON_CMDLINE` is the disk builder's common start line. That spec is not a compiled kernel. `vapour-stage` opens its theme loop from `BootHandoff.theme_id`, so the splash and the background are one scene and Plymouth is not involved.
| **Fallback** | `linux-lts+3-0.efi` | Planned LTS UKI name | Planner name only. This tree does not build that UKI. Live ISO has no `linux-lts` |

- **LUKS2 PIN policy (`luks_pin.blood`):** The planner accepts a 6–16 digit PIN, rejects weak patterns, backs off, and escalates to the 32-char recovery key after 5 failures. `vapour-install` can write an unencrypted root or a LUKS2 root through Arch `cryptsetup`. This tree does not enroll the `vapour-boot` PIN on that volume. Argon2id/AES-XTS run in Arch `cryptsetup` / kernel `dm-crypt`.
- **Boot Counting (`BootCounter`):** The planner starts entries at `+3-0`, decrements `tries_left`, and names `linux-lts` as the fallback. This tree does not write that UKI. The live ISO has no automatic `linux-lts` fallback.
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
| `eac SB own\|eac well\|owner\|none LOCK MOD TPM NODEBUG MEASURED REPLAY dma\|off\|pt BPF RUNTIME` | One EAC status. `MEASURED` is registers 4, 9, 11 and 12. `REPLAY` is registers 4 and 7 |
| `chain own\|eac` | Windows EFI path, or a refusal on the own-signed path |

## 2. Easy Anti-Cheat check (`eac.blood`)

`vapour_boot.check_eac_ready` answers from facts the caller supplies. It does not inspect a running machine, read the TPM log, or start a game. The order is the first failure:

1. **UEFI Secure Boot enabled** (`SecureBootDisabled`)
2. **Well-known keys only** (`UnknownOwnerKey`) — a non-empty Machine Owner Key list, or a used signature that is not from `db` or not a recognised or Microsoft key
3. **The boot record names those keys** (`AuthorityUnrecorded`) — an empty authority record is not Ready
4. **Recognised unmodified boot chain** (`UnrecognisedBootChain`) — Epic's list has no VapourOS key, so the own-signed path is not a protected-title path
5. **Kernel Lockdown in `integrity` mode** (`KernelLockdownMissing`)
6. **All loaded kernel modules signed** (`UnsignedKernelModule`)
7. **TPM 2.0 active** (`Tpm2Missing`)
8. **No `kexec` or unsigned kernel debug flags** (`DebugOrKexecEnabled`)
9. **Measured boot** (`MeasuredBootMissing`, then `MeasuredBootMismatch`) — registers 4, 9, 11 and 12 each have an event, and the replay of registers 4 and 7 matches
10. **IOMMU on, without passthrough** (`IommuOff`, then `IommuPassthrough`) — `iommu=pt`, `iommu=off`, `iommu.passthrough=1`, `intel_iommu=off` and `amd_iommu=off` fail. Zero groups fail. Every group in passthrough fails. One DMA or DMA-FQ group passes even when some other groups stay open
11. **BPF LSM active** (`BpfLsmMissing`)
12. **EAC runtime present** (`EacRuntimeMissing`)

`enrol_verdict` is the same stage and still writes nothing. A Steam Deck (`Valve` `Jupiter` or `Galileo`) is refused first. A missing Microsoft certificate and a firmware that is not in Setup Mode when it must be are refused next. A BitLocker warning without the recovery key is `NotConfirmed`, before any write. A firmware state that no longer matches the plan is `Outdated`. ASUS and Gigabyte boards leave their own keys out; that is a warning, not a refusal. `WRITES_EFI` and `SIGNS_VARIABLES` stay false.

> Fortnite has not been run from this tree. The live ISO boots stock Arch `linux` and does not claim Fortnite/EAC readiness. A protected title still uses the recognised path (`linux-cachyos-eac` and its signed boot manager) after install and Epic's well-known Secure Boot keys. Operator steps: `vapour gaming eac-plan` and [`docs/eac-recognised-path.md`](eac-recognised-path.md). The own-signed path still refuses the Windows chain; `chain eac` keeps Secure Boot on and returns `\EFI\Microsoft\Boot\bootmgfw.efi`. Custom UKIs need the matching keys enrolled in firmware; EAC Linux v2 accepts only well-known keys for a protected session. Owner shim/MOK signing for `linux-vapour` is documented in [`docs/own-key-signing.md`](own-key-signing.md). `vapour sign shim --confirm` stages a Microsoft-signed shim; owner UKIs use `vapour-sign-helper` with Arch OpenSSL, `sbsign`, and `mokutil`. That owner-key path is not EAC ready.
