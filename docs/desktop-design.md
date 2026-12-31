# VapourOS desktop design

The compositor is **vpr-wc**. The tree still names the binary `vapourwc` and the package `vapour-wc`. Noctalia, Omarchy, and YaST are studies. Their source is not vendored.

## Bar

The desktop is the NASA wallpaper. The bar is the only always-on chrome. There are no desktop widgets, no dock, and no clocks on the plate.

The default bar is Slim, 26 px tall, with 12 pt marks. Glass is 28 px. Solid is 32 px. Hidden reserves nothing. vpr-wc tiles later windows beside the current bar band, so Slim, Glass, Solid, and Hidden each keep the reserved height.

The bar has three lanes:

- Start: a 16 px mark from a 256×256 JPEG, workspaces 1–9, and the layout name.
- Center: the clock.
- End: ASCII status glyphs and Control.

The old bar mark was the body-text word “VapourOS”, about 48×12 px of ink on the previous bar. The shipped mark is `packages/vapour-render/logo.jpg`, 256×256 and 19015 bytes, drawn at 16×16 on the bar. Live and package payloads copy it to `/usr/share/vapour/logo.jpg`.

Wi-Fi, Ethernet, and Bluetooth read as short ASCII glyphs (`~`, `=`, `*`, with `.`, `+`, or `-` for the off or on state). Workspace numbers stay numbers. Control stays the word Control. It does not flip to Close.

The six theme names are Tadpole, Cliffs, Ultra deep, Mosslight, Stardust, and Lily Water. Tadpole, Cliffs, and Ultra deep keep the NASA plates on the slugs `mosslight`, `stardust`, and `lilywater`. Mosslight uses `moss`, Stardust uses `starlight`, and Lily Water uses `lily`. Those three sit beside the NASA skies. They do not take the NASA slugs, and they do not replace the NASA plates. Super+T or the bar theme name opens a thin flyout for the six listed themes.

## Keyboard

The shell has no designated Menu, Close, or Close menu buttons.

- Super+Space opens the system menu.
- Escape closes the menu, steps Control back one level, then closes Control.
- Super+Q closes the focused application after that window has focus. vpr-wc does not close the shell.
- The Control chord opens and closes Control. The bar Control item does the same.

## Control

Control is a compact 680×420 panel over the wallpaper, in the same neighbourhood as YaST’s control-center window. It is a desk panel, not a second toplevel and not a full-height sheet.

The panel follows the YaST control-center shape, drawn by the Blood desk:

- One search line. Typing filters rooms by name and keyword.
- Left: the room list. This desk, Machine, Boot, Disk, Network, Software, People, Stop, and AI. The selected room is filled. Up and Down move the selection.
- Right: the settings of the open room.
- Bottom: one status sentence.

Opening Control selects This desk. Letters type into the search line. Back is a room action. Keep, Revert, and Stage stay verbs on the setting pages that already use them. Display still stages for 15 seconds.

The panel uses the near-black glass already chosen for the NASA plates and the dust-amber accent for the focused row. Printers, NFS, Samba, mail, and a sudoers editor stay out. Qt, libyui, ncurses, and Cockpit stay out.

See `docs/control-plan.md` for the rooms and the planners.
