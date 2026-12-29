# Architectural Decision Records

## ADR-001: 100% First-Party `anomalyco/blood` `v0.0.25`
- **Decision:** Replace all legacy Rust/C/script first-party code with a single clean `anomalyco/blood` `v0.0.25` workspace (`workspace.blood` + `Blood.toml` index, pinned SHA-256 `0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84`).
- **Note on manifests:** `blood v0.0.25` natively reads `workspace.blood` and per-package `package.blood`; `Blood.toml` is kept in sync at the root as the canonical machine-readable index.
- **Rejected:** Mixing Rust and Blood crates across the same domain, or using `jkindrix/blood` algebraic-effect syntax.

## ADR-002: Telemetry-First Display Manager & 15-Second Rollback
- **Decision:** `vapour-display` computes optimal modes from EDID 1.4 / DisplayID 2.0 descriptors, PPI-normalised `1x`–`4x` scaling, $M \times N$ matrix placement, and DDC/CI brightness, with mandatory 15-second rollback unless confirmed. `vapour-shell` exposes these live in the Display Manager popover.
- **Rejected:** Unconfirmed blind mode switches that can leave a panel dark.

## ADR-003: Self-Installing Vapour USB Safety Invariants
- **Decision:** `vapour-policy/usb.blood` and `vapour-usb` enforce hard refusal of internal disks, running-system disks, mounted partitions, undersized media, and serial-less devices before planning GPT/FAT32 ESP/UKI writes behind a Polkit privilege boundary.
- **Rejected:** Allowing raw block-device writes without serial + removable + unmounted verification.

## ADR-004: Strict Crypto Quarantine & WASM Sandbox
- **Decision:** Unaudited Blood crypto packages (`std.crypto`, `pkg/tls`, `pkg/jwt`, `pkg/bls`, `pkg/kzg`, `pkg/merkle`, `pkg/secp256k1`) are banned from production auth, TLS, and disk verification; those boundaries route to verified OS/kernel primitives (`docs/substrate-ledger.md`). `packages/applets-wasm/` enforces `caps: []` and `allow_ffi: false`.
- **Rejected:** Shipping unaudited cryptography or granting host FFI to applets.
