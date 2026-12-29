# VapourOS Pure Blood Progress

- [x] **Phase 1 — Workspace, CI & Quarantine:** Clean Blood-only repo, `workspace.blood`, `Blood.toml`, `flake.nix` (SHA-256 pinned `v0.0.25`), `SCOPE.md`, `AGENTS.md`, `docs/substrate-ledger.md`, `docs/decisions.md`, Tangled CI extension ban.
- [x] **Phase 2 — Foundational Pure Packages:** `vapour-policy` (`tiling`, `display`, `power`, `usb`), `vapour-ipc`, `vapour-layout`, `vapour-display`, `vapour-wall` with zero-alloc hot paths and contract tests.
- [x] **Phase 3 — Compositor, HDR, Render & Shell Spine:** `vapour-input`, `vapour-comp`, `vapour-hdr-io`, `vapour-render` (OKLCH/AgX, 4 archetypes, 5-state OLED governor), `vapour-shell` (bar, dock, Control Centre, Display Manager popover, lock, Settings).
- [x] **Phase 4 — AI, Index, WASM & Bootable USB:** `vapour-ai`, `vapour-agent-tools`, `vapour-index`, `vapour-wasm`, `applets-wasm` (`caps: []`, `allow_ffi: false`), `vapour-usb`.
- [x] **Phase 5 — Verification & Push:** `blood check`, `blood lint` (0 findings), `blood test`, `--guard`, `--asan`, `--ubsan`, extension-ban check, clean commit and push to Tangled.
