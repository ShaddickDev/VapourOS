# VapourOS Security Plan (Blood · Arch Linux `x86_64`)

## 1. Trust Domains & Threat Model

VapourOS divides execution into three strict trust domains:

| Domain | Scope | Enforcement Mechanism |
| --- | --- | --- |
| **Core Spine** | `packages/vapour-*` | `anomalyco/blood` `v0.0.29` ownership, checked arithmetic, exhaustive enums, `caps: []` on pure packages. Tangled runs `--guard`. `--asan` and `--ubsan` are local gates |
| **Plugin Sandbox** | `packages/applets-wasm`, third-party applets | `wasm32-unknown-unknown`, `caps: []`, `allow_ffi: false`, binary Import-section scanner (`0` host imports), fuel budget, 3-crashes/min circuit breaker |
| **Arch Linux Substrate** | Kernel, DRM/KMS, Polkit, LUKS2, TLS, UKI | OS-verified primitives documented in [`docs/substrate-ledger.md`](substrate-ledger.md); never re-implemented in unaudited Blood crypto |

## 2. Cryptographic Quarantine (Hard Ban)

`anomalyco/blood` `v0.0.29` marks its built-in crypto packages as **unaudited**. VapourOS enforces a permanent quarantine:
- **Forbidden in production auth, TLS, signing, and disk verification:** `std.crypto`, `pkg/tls`, `pkg/jwt`, `pkg/bls`, `pkg/kzg`, `pkg/merkle`, `pkg/secp256k1`.
- **Mandated Arch Linux substrates:**
  - Disk encryption & integrity: `cryptsetup` (LUKS2 / Argon2id / AES-XTS) and `dm-verity`.
  - Boot & kernel signing: `sbsigntools`, OpenSSL, `mokutil`, UEFI Secure Boot, `mkinitcpio` UKI (`systemd-boot`). Owner MOK signing for `linux-vapour` is `vapour sign` plus `/usr/bin/vapour-sign-helper`; see [`docs/own-key-signing.md`](own-key-signing.md). That path is not EAC ready.
  - Network TLS: Arch OpenSSL / GnuTLS / kernel `kTLS`. GitHub sign-in and upload use Arch `gh`, `git`, and `curl`. Blood does not implement TLS.
  - GitHub credentials: host `gh` store (`~/.config/gh/hosts.yml`, mode 600) or the git credential helper. VapourOS ships no shared token. Upload refuses a world-readable credential file.

## 3. AI Semantic Bus & Zero-Trust Containment (`vapour-ai`, `vapour-agent-tools`)

- **Zero-Screenshot Default:** Agents read structured scene graphs (AT-SPI2 / MCP `2026-07-28`); pixel capture is restricted to explicit XDG `RemoteDesktop`/`ScreenCast` portal sessions clamped to a single approved window (`clamp_capture_rect`).
- **Protected-Surface Firewall:** Password fields, lock screens, Polkit prompts, and private windows are unconditionally redacted to `role = "redacted", label = ""` before leaving the compositor.
- **Forbidden Security Areas:** `encryption`, `luks`, `keys`, `polkit`, `history`, and `signatures` are permanently closed to all AI tools and WASM applets (`vapour_ai.is_forbidden_area`). Ajax also refuses a command or program whose tokens name those areas, `cryptsetup`, `pkexec`, or `sbsign`.
- **Headless Blackbox Isolation:** Untrusted agent sessions run inside isolated Blackbox sessions (`BlackboxIsolation`: private `XDG_RUNTIME_DIR`, isolated D-Bus, cgroup v2 memory cap, Landlock filesystem restriction, seccomp syscall filter, and zero host network).
- **Deterministic Trial Deadlines:** Capability-typed tool actions enforce `ToolClock` 15-second rollback windows unless explicitly confirmed by a human.
- **Model catalogue:** nine kinds (local GGUF, Ollama, llama.cpp, vLLM, LM Studio, OpenAI, Anthropic, Gemini, OpenRouter). Grok is the default assistant. Easy setup stores no API key and downloads no weights. `vapour-ai` and `vapour-desk` do not call a model server. `vapour ai ask` probes `grok` and local endpoints and names a completion that cannot run. A cloud setup still fails `portal_allows_read` while a game is active.
- **Odysseus helper:** optional record for the external Odysseus workspace. The package does not vendor that program. Ajax is the local model name (`qwen3.5-9b` fine-tune) and its weights are not fetched. A confirmed user request can ask Ajax to run a command or a short `bash`/`sh` program and return the output. `vapour-ai` and `vapour-agent-tools` keep `caps: []` and only gate that request. `/usr/bin/vapour` and the host runner `/usr/bin/vapour-ajax` execute it. The same runner works on Omarchy (Arch Linux `x86_64` with Hyprland) and on VapourOS. It does not start vpr-wc, talk to Hyprland, or read the desktop. Theme sync is off unless the caller turns it on, and then only a theme id is offered. `READS_DESKTOP` stays false.

## 4. Arch Bootable USB & Privilege Boundary (`vapour-policy/usb.blood`, `vapour-usb`)

- **Six-Gate Target Validator (`UsbVerdict`):** Refuses unattended AI-agent calls (`UnattendedAgent`), internal drives (`InternalDisk`), active OS/root/boot/swap disks (`SystemDisk`), mounted partitions (`MountedPartitions`), drives `< 4 GiB` (`TooSmall`), and serial-less devices (`MissingSerial`).
- **Polkit Elevation Boundary:** Destructive block-device writes run only in `/usr/bin/vapour-usb-helper` (`packages/vapour-usb-helper`) gated by [`packaging/arch/polkit/org.vapouros.usb.policy`](../packaging/arch/polkit/org.vapouros.usb.policy) (`auth_admin_keep` active / `auth_admin` inactive). The helper refuses internal, mounted, serial-less, and undersized targets, then calls Arch `dd`. `vapour media download` no longer prints a `sudo dd` recipe. Owner MOK generation, UKI signing, and enrollment run only in `/usr/bin/vapour-sign-helper` gated by [`packaging/arch/polkit/org.vapouros.sign.policy`](../packaging/arch/polkit/org.vapouros.sign.policy). That helper calls Arch OpenSSL, `sbsign`, and `mokutil`.
- **Write Integrity:** 1 MiB-aligned UEFI GPT primary header (`"EFI PART"`, IEEE 802.3 CRC32) + FAT32 ESP (`BOOTX64.EFI` UKI) + full read-back verification (`verify_readback`).

## 5. Supply-Chain & Memory-Safety Gates (CI)

Every push to `main` on Tangled (`verify.yml`) boots the `nixos` microVM, then runs these checks in the pinned Arch container:
1. **Pinned Toolchain Digest:** `blood-0.0.29-linux-x86_64.tar.gz` verified against SHA-256 `9b79537d6096747979ea1d63d92a14aacd4a041ab8e1b4c6e8e74329ab421083`.
2. **Nix & Cache Bans:** Fails on `flake.nix`, `flake.lock`, or a committed `.blood/` directory. Blood is the main language of VapourOS. A file in another language is allowed when it is the native form of the component being configured or shipped.
3. **Blood verification on Tangled:** `blood pkg fetch` writes the locked `ui` provenance receipts into the container cache, then `BLOOD_OFFLINE=1` runs `blood check`, `blood lint` (`0 lint findings`), `blood test`, `blood test --guard`, and `blood run vapour_index.main` with a clean `README.md`. `blood test --asan` and `blood test --ubsan` are local gates. The Tangled workflow does not run them. `@budget(max_heap_allocs: 0)` stays on the allocation-free hot paths.
