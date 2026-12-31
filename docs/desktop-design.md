# VapourOS desktop design

The compositor is **vpr-wc**. The tree still names the binary `vapourwc` and the package `vapour-wc`. Noctalia, Omarchy, and YaST are studies. Their source is not vendored.

## Bar

The desktop is the NASA wallpaper. The bar is the only always-on chrome. There are no desktop widgets, no dock, and no clocks on the plate.

The default bar is Slim, 26 px tall, with 12 pt marks. Glass is 28 px. Solid is 32 px. Hidden reserves nothing. vpr-wc tiles later windows beside the current bar band, so Slim, Glass, Solid, and Hidden each keep the reserved height. The strip stays near-black, with the amber accent on the active workspace and an open module. Items use 6 px gaps and 14 px end padding. The clock is `HH:MM` in plain digits. It repaints when the minute changes.

The bar has four faces. Super+B cycles them. Super+G chooses Glyphs, Super+K chooses Clock, Super+W chooses Spaces, and Super+D chooses Status. Clock is the fresh face. Every face stays on the thin bar. Workspace numbers on the bar are 1 through 5. The bar shows no other counted indicator.

Bar items are plain 12 pt marks on the strip. The active workspace is amber. The bar does not draw chip capsules, so the 26 px strip keeps the reference density.

Every face uses the same right side, in this order: Wi-Fi, Bluetooth, display, control center, volume, and the AI tracker. Those modules are glyphs. The language prefix stays on the left so the session language is visible.

- Glyphs: the logo, workspaces 1–5, the language prefix, and the right-side modules. No clock, so the strip stays sparse.
- Clock: the logo, workspaces 1–5, and language on the left. Center has the calendar, weather, `HH:MM`, and weather again. The right side holds the modules.
- Spaces: the logo and language stay at the start. Workspaces 1–5 sit in the center with the calendar, weather, and clock. The modules stay at the end.
- Status: the Clock face plus a power glyph. It stays on the 26 px strip and does not add a counted indicator.

The bar mark is the simplified galaxy cut: two bold spiral arms, an amber core, and two stars inside an amber ring. Source art lives with the other images in `packages/vapour-render/`: `mark.svg` is the full distro mark, `mark-bar.svg` is the 16 px bar cut, and `mark-splash.svg` is the circular splash badge. Raster exports sit beside those files as `logo-16.png` through `logo-512.png` and the matching `logo-bar-*.png` set. The session still decodes JPEG, so the bar loads `packages/vapour-render/logo.jpg`, 512×512, drawn at 16×16. A missing image leaves the mark empty. The bar does not fall back to the letter V. Live and package payloads copy the logo to `/usr/share/vapour/logo.jpg`. The ISO boot cinematic carries the splash badge on frames 0–2, then dissolves to the sky.

Wi-Fi is `~`, with `.` when no network is listed. Bluetooth is `*`, with `+` when powered and `-` when no adapter is present. Display is `[]`, or `[~]` while a display change is waiting. Control center is `+`. Volume is `)`, `)-` when muted, and `).` when no volume tool is present. The AI tracker is `@`, `@+` while the assistant is open, and `@.` when first-use setup is unfinished or the assistant is off. Weather is `wx.`, or `wx` when a reading exists. This desk has no weather reading, so the center shows `wx.`. Workspace numbers stay 1 through 5. Clicking volume, or Super+M, toggles mute when `wpctl`, `pactl`, or `amixer` is present. Super+T still opens the theme flyout.

The six theme names are Tadpole, Cliffs, Ultra deep, Mosslight, Stardust, and Lily Water. Tadpole, Cliffs, and Ultra deep keep the NASA plates on the slugs `mosslight`, `stardust`, and `lilywater`. Mosslight uses `moss`, Stardust uses `starlight`, and Lily Water uses `lily`. Those three sit beside the NASA skies. They do not take the NASA slugs, and they do not replace the NASA plates. Super+T opens a thin flyout for the six listed themes.

## Keyboard

The shell has no designated Menu, Close, or Close menu buttons.

- Super+Space opens the system menu.
- Escape closes the menu, steps Control back one level, then closes Control.
- Super+Q closes the focused application after that window has focus. vpr-wc does not close the shell.
- The Control chord opens and closes Control. The bar Control item does the same.
- Super+T opens the theme flyout.
- Super+M toggles mute when a volume tool is present.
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
