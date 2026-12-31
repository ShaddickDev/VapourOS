# VapourOS desktop design

The compositor is **vpr-wc**. The tree still names the binary `vapourwc` and the package `vapour-wc`. Noctalia, Omarchy, and YaST are studies. Their source is not vendored.

## Bar

The desktop is the NASA wallpaper. The bar is the only always-on chrome. There are no desktop widgets, no dock, and no clocks on the plate.

The default bar is Slim, 26 px tall, with 12 pt marks. Glass is 28 px. Solid is 32 px. Hidden reserves nothing. vpr-wc tiles later windows beside the current bar band, so Slim, Glass, Solid, and Hidden each keep the reserved height. Omarchy is the proportion reference: a 26 px strip, 12 px marks, about 6 px between items, and about 14 px at the ends. VapourOS keeps its own mark, workspace numbers, ASCII status, and the word Control. The clock is `HH:MM` in plain digits. It repaints when the minute changes.

The bar has four faces. Super+B cycles them. Super+G chooses Glyphs, Super+K chooses Clock, Super+W chooses Spaces, and Super+D chooses Status. Clock is the fresh face. Every face stays on the thin bar. Workspace numbers on the bar are 1 through 5. The bar shows no other counted indicator.

Bar items are plain 12 pt marks on the strip. The active workspace is amber. The bar does not draw chip capsules, so the 26 px strip keeps the reference density.

- Glyphs: the mark, workspace numbers 1–5, the theme name, radio glyphs, and Control as `+`. No layout word and no clock, so the strip stays sparse.
- Clock: three lanes. Start has the mark, workspaces 1–5, and the layout name. Center has `HH:MM`. End has the theme name, ASCII status glyphs, and Control.
- Spaces: workspaces 1–5 sit in the center at the same 12 pt marks. The mark stays at the start. The clock, theme name, radio glyphs, and Control stay at the end.
- Status: the Clock face plus the power name and the words Wi-Fi, Eth, and BT. The theme name stays at the end. It stays on the 26 px strip and does not add a counted indicator.

The old bar mark was the body-text word “VapourOS”, about 48×12 px of ink on the previous bar. The shipped mark is `packages/vapour-render/logo.jpg`, 256×256 and 19015 bytes, drawn at 16×16 on the bar. Live and package payloads copy it to `/usr/share/vapour/logo.jpg`.

Wi-Fi, Ethernet, and Bluetooth read as short ASCII glyphs (`~`, `=`, `*`, with `.`, `+`, or `-` for the off or on state). Status uses the words Wi-Fi, Eth, and BT. Workspace numbers stay numbers, and the bar shows 1 through 5. Control stays the word Control, except Glyphs, which marks it `+`. It does not flip to Close.

The six theme names are Tadpole, Cliffs, Ultra deep, Mosslight, Stardust, and Lily Water. Tadpole, Cliffs, and Ultra deep keep the NASA plates on the slugs `mosslight`, `stardust`, and `lilywater`. Mosslight uses `moss`, Stardust uses `starlight`, and Lily Water uses `lily`. Those three sit beside the NASA skies. They do not take the NASA slugs, and they do not replace the NASA plates. Super+T or the bar theme name opens a thin flyout for the six listed themes.

## Keyboard

The shell has no designated Menu, Close, or Close menu buttons.

- Super+Space opens the system menu.
- Escape closes the menu, steps Control back one level, then closes Control.
- Super+Q closes the focused application after that window has focus. vpr-wc does not close the shell.
- The Control chord opens and closes Control. The bar Control item does the same.
- Super+T, or the bar theme name, opens the theme flyout.
- Super+B cycles the bar face. Super+G, Super+K, Super+W, and Super+D choose Glyphs, Clock, Spaces, and Status.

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
