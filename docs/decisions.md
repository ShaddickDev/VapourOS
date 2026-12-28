# Decisions

One entry for each choice that the plan left open or that departs from it, newest last.

```text
## Short title
Date, stage
Chosen, and why
Rejected, and why
```

## Arch Linux stays the base
28 December 2026, planning
Chosen: Arch packages with Btrfs snapshots. The owner's decision. Games, anti-cheat, the CachyOS kernel and fast installation all rest on it.
Rejected: Nix builds with a read-only root image, from the *Rust + Blood Edition* document.

## Slint is the UI toolkit
28 December 2026, planning
Chosen: Slint 1.x, under GPL-3.0 for the programs that contain it. It has a stable interface, screen-reader support and an interpreter for live editing. Our source stays MIT.
Rejected: Iced, which calls itself experimental; GPUI, at version 0.3; Vello with Parley, which draws but has no widgets; GTK and Qt, which are C and C++. See `research/desktop.md`.

## One painted scene from starting to shutdown
28 December 2026, planning
Chosen: a theme is one scene made of strokes. Blood paints it wherever there is no graphics card yet, and a separate `wgpu` program paints the same strokes on the desktop.
Rejected: drawing all of VapourWC with `wgpu`, as Smithay has no such renderer. Separate boot and desktop themes, as they cannot join without a break.

## Blood keeps the layouts
28 December 2026, planning
Chosen: Blood owns painting, layouts and themes, as the owner decided. Rust owns everything else.
Rejected: layouts in Rust with Blood only checking them, and Blood for the search index and AI tools, as both read data from outside.

## `linux-vapour` is signed by VapourOS
28 December 2026, planning
Chosen: VapourOS signs the kernel and its modules at release, and each computer signs the boot image around them. The owner's decision.
Rejected: only the machine's key, as it does not show where a kernel came from. Signing in CI, as the key could be stolen. Adding our certificate to the firmware now, as nothing needs it yet.
