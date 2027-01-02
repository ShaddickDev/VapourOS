# AGENTS.md — VapourOS Blood programs & Arch Linux Rules

1. **Toolchain:** `anomalyco/blood` pinned in `Blood.toml` (currently `v0.0.29`, `blood-0.0.29-linux-x86_64.tar.gz` SHA-256 `9b79537d6096747979ea1d63d92a14aacd4a041ab8e1b4c6e8e74329ab421083`). Do not switch compilers. `vapour toolchain update` is the only way the pin moves, and it checks SHA-256.
2. **Arch Linux (`x86_64`) only:** never add `flake.nix`, `flake.lock`, Debian/Ubuntu, Fedora, macOS, Windows, or non-`x86_64` scaffolding. Packaging lives solely under `packaging/arch/`.
3. **Blood is the main language; other languages allowed:** Blood (`anomalyco/blood` `v0.0.29`) is the main language of VapourOS. First-party VapourOS programs stay in Blood. Other languages are allowed. A Python, shell, C, or other file is allowed when it is the native form of the component being configured or shipped, and not as a second implementation of a Blood program. Examples already in the tree: nftables syntax in `nftables.conf`, systemd units, boot loader config, bash login profiles, PKGBUILD text, AppArmor, and polkit policy XML. GitHub Actions CI still fails on `flake.nix`, `flake.lock`, and a committed `.blood` directory.
4. **Syntax (`anomalyco/blood` `v0.0.29`):**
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
7. **README preview sync:** Whenever any **theme**, **bar** (`settings.toml` / icons / geometry), or **app** (`vapour-control`, `vapourwc`, etc.) changes, redraw `docs/look/desktop.png` (using real vector icons — no ASCII labels like `BT`/`Vol`/`PWR`), update `README.md` to match, visually inspect the rendered PNG, and keep `README.md` clean and beginner-friendly.

