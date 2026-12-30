# AGENTS.md — VapourOS Pure Blood & Arch Linux Rules

1. **Toolchain:** `anomalyco/blood` pinned in `Blood.toml` (currently `v0.0.28`, `blood-0.0.28-linux-x86_64.tar.gz` SHA-256 `6722f48ec0407017595c0539682077132385607710f1657e3766884a6483365b`). Do not switch compilers. `vapour toolchain update` is the only way the pin moves, and it checks SHA-256.
2. **Arch Linux (`x86_64`) only:** never add `flake.nix`, `flake.lock`, Debian/Ubuntu, Fedora, macOS, Windows, or non-`x86_64` scaffolding. Packaging lives solely under `packaging/arch/`.
3. **Blood-only mandate:** never add `.rs`, `Cargo.toml`, `.c`, `.cpp`, `.h`, `.py`, `.js`, `.ts`, `.qml`, `.glsl`, or `.hlsl` files to first-party source directories. Tangled Arch CI enforces this ban on every push.
4. **Syntax (`anomalyco/blood` `v0.0.28`):**
   - Never use `jkindrix/blood` `perform`/`resume` syntax.
   - Use dot paths everywhere except `@prelude` bare names.
   - Use explicit call-site ownership (`x`, `mut x`, `move x`), `defer`/`errdefer`, `needs { ... }`, `fails { ... }`, `provide`, and `requires`/`ensures` contracts.
   - Target `< 250` lines per `.blood` file; one clear responsibility per file.
5. **Security & quarantine:**
   - Never commit `.blood/` cache directories.
   - Keep `caps: []` and `allow_ffi: false` on `packages/applets-wasm/`.
   - Never import unaudited Blood crypto (`std.crypto`, `pkg/tls`, `pkg/jwt`, `pkg/bls`, `pkg/kzg`, `pkg/merkle`, `pkg/secp256k1`) in production auth, TLS, or disk verification; see `docs/substrate-ledger.md`.
6. **Verification before every commit:**
   ```sh
   BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood check
   BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood lint
   BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test
   BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test --guard
   ```
   `blood lint` must report `ok: 0 lint findings`.
