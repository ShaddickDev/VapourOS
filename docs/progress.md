# VapourOS Pure Blood Progress (Arch Linux `x86_64`)

- [x] **Phase 1 — Workspace, Arch Packaging & CI:** Clean Blood-only, Arch-only repo (`workspace.blood`, `Blood.toml`, `packaging/arch/PKGBUILD`, `packaging/arch/vapour.preset`, `packaging/arch/polkit/org.vapouros.usb.policy`, `SCOPE.md`, `AGENTS.md`, `docs/substrate-ledger.md`, `docs/decisions.md`, Arch Tangled CI enforcing non-Blood and Nix bans).
- [x] **Phase 2 — Foundational Pure Packages:** `vapour-policy` (`tiling`, `display` with `Scale120`, `power`, `usb` with `>= 4 GiB` & no-unattended-agent guard), `vapour-ipc`, `vapour-layout`, `vapour-display`, `vapour-wall` with zero-alloc hot paths.
- [x] **Phase 3 — Compositor, HDR, Render & Shell Spine:** `vapour-input`, `vapour-comp`, `vapour-hdr-io`, `vapour-render` (OKLCH/AgX, 4 archetypes, 5-state OLED governor), `vapour-shell` (bar, dock, Control Centre, Display Manager popover, lock, Settings).
- [x] **Phase 4 — AI, Index, WASM & Arch Bootable USB:** `vapour-ai`, `vapour-agent-tools`, `vapour-index`, `vapour-wasm`, `applets-wasm` (`caps: []`, `allow_ffi: false`), `vapour-usb`.
- [x] **Phase 5 — Verification & Push:** `blood check`, `blood lint` (0 findings), `blood test`, `--guard`, `--asan`, `--ubsan`, extension + Nix ban check, clean commit and push to Tangled.
