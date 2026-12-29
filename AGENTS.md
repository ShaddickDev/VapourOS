# AGENTS.md — VapourOS Pure Blood Rules

1. **Toolchain:** `anomalyco/blood` `v0.0.25` ONLY (SHA-256 `0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84`).
2. **Blood-only mandate:** never add `.rs`, `Cargo.toml`, `.c`, `.cpp`, `.h`, `.py`, `.js`, `.ts`, `.qml`, `.glsl`, or `.hlsl` files to first-party source directories. CI enforces this ban on every push.
3. **Syntax (`anomalyco/blood` `v0.0.25`):**
   - Never use `jkindrix/blood` `perform`/`resume` syntax.
   - Use dot paths everywhere except `@prelude` bare names.
   - Use explicit call-site ownership (`x`, `mut x`, `move x`), `defer`/`errdefer`, `needs { ... }`, `fails { ... }`, `provide`, and `requires`/`ensures` contracts.
   - Target `< 250` lines per `.blood` file; one clear responsibility per file.
4. **Security & quarantine:**
   - Never commit `.blood/` cache directories.
   - Keep `caps: []` and `allow_ffi: false` on `packages/applets-wasm/`.
   - Never import unaudited Blood crypto (`std.crypto`, `pkg/tls`, `pkg/jwt`, `pkg/bls`, `pkg/kzg`, `pkg/merkle`, `pkg/secp256k1`) in production auth, TLS, or disk verification; see `docs/substrate-ledger.md`.
5. **Verification before every commit:**
   ```sh
   BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood check
   BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood lint
   BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test
   BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test --guard
   ```
   `blood lint` must report `ok: 0 lint findings`.
