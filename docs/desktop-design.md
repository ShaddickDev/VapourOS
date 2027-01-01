# VapourOS desktop design

The compositor is **vpr-wc**. The tree still names the binary `vapourwc` and the package `vapour-wc`. Noctalia, Omarchy, and YaST are studies. Their source is not vendored.

## Bar

The desktop is the NASA wallpaper. The bar is the only always-on chrome. There are no desktop widgets, no dock, and no clocks on the plate.

The default bar is Slim, 26 px tall, with 12 pt marks. Glass is 28 px. Solid is 32 px. Hidden reserves nothing. vpr-wc tiles later windows beside the current bar band, so Slim, Glass, Solid, and Hidden each keep the reserved height. The strip stays near-black, with the amber accent on the active workspace and an open module. Items use 6 px gaps and 14 px end padding. The clock is `HH:MM` in plain digits. It repaints when the minute changes.

The bar has four faces. Super+B cycles them. Super+G chooses Glyphs, Super+K chooses Clock, Super+W chooses Spaces, and Super+D chooses Status. Clock is the fresh face. Every face stays on the thin bar. Workspace numbers on the bar are 1 through 5. The bar shows no other counted indicator.

Bar items are plain 12 pt marks on the strip. The active workspace is amber. The bar does not draw chip capsules, so the 26 px strip keeps the reference density.

Every face uses the same right side, in this order: Wi-Fi, Bluetooth, display, control center, volume, battery, and the AI tracker. Those modules stay shapes. The session locale prefix stays on the left. The session language itself is chosen in Control.

- Glyphs: the logo, workspaces 1–5, the locale prefix, and the right-side modules. No clock, so the strip stays sparse.
- Clock: the logo, workspaces 1–5, and the locale prefix on the left. Center has the weekday, day, month, weather when a reading exists, and `HH:MM`. The right side holds the modules.
- Spaces: the logo and locale prefix stay at the start. Workspaces 1–5 sit in the center with the date and clock. The modules stay at the end.
- Status: the Clock face plus the power glyph. It stays on the 26 px strip.

The bar mark is the simplified spiral cut: one pale arm and one Blood-red arm of even stroke, drawn as clean curves around a cream star, over a dark galaxy field. The amber ring frames both the galaxy and the spiral. Black remains where the galaxy does not cover, and the area outside the ring is transparent. Source art lives with the other images in `packages/vapour-render/`: `mark.svg` is the full distro mark, `mark-bar.svg` is the 16 px bar cut, and `mark-splash.svg` is the circular splash badge. Raster exports sit beside those files as PNG `logo-16.png` through `logo-512.png` and the matching `logo-bar-*.png` set. The README uses `logo-512.png`. The bar loads the transparent `packages/vapour-render/logo-bar-512.png`, 512×512, drawn at 16×16. A missing image leaves the mark empty. The bar does not fall back to the letter V. Live and package payloads copy the logo to `/usr/share/vapour/logo-bar-512.png`. The bar keeps that mark as chrome. Wallpaper plates and boot cinematic frames stay the sky or landscape only, with no logo, splash badge, or wordmark baked into the JPEG. Boot frames 0–2 fade the sky in, then frame 3 is the full sky. Firmware POST still belongs to the board.

The bar keeps the digits `1` through `5` and the clock `HH:MM`. Workspaces stay numbered for Super+1 through Super+5. The calendar reads as weekday, zero-padded day, and month, such as `Thu 01 Jan`. Language is the locale prefix, such as `en`. Wi-Fi is `≋` when a network is listed, `≈` when none is listed, and `◌` before the probe. Bluetooth is `◆` when powered, `◇` when an adapter is idle, `◊` when no adapter is present, and `◇` before the probe. Display is `▭`, or `▣` while a change is waiting. Control center is `▦`. Volume is `◖` when sound is ready, `×` when muted, and `·` when no volume tool is present. Battery is `▯` on mains, `▮` when on battery, and `▱` at 20 percent or below. The AI tracker is `✧` before setup or while the assistant is off, `★` while the assistant is open, and `✦` when it is ready and closed. Weather is `☀` when a reading exists, and stays off the bar when none exists. Power is `▬` when balanced, `▽` for saver, and `△` for performance. Clicking volume, or Super+M, toggles mute when `wpctl`, `pactl`, or `amixer` is present. Super+T still opens the theme flyout. Super+Space opens the system menu.

The six theme names are Tadpole, Cliffs, Ultra deep, Mosslight, Stardust, and Lily Water. Tadpole, Cliffs, and Ultra deep keep the NASA plates on the slugs `mosslight`, `stardust`, and `lilywater`. Mosslight uses `moss`, Stardust uses `starlight`, and Lily Water uses `lily`. Those three sit beside the NASA skies. They do not take the NASA slugs, and they do not replace the NASA plates. Super+T opens a thin flyout for the six listed themes. Super+A redraws the current plate as ASCII characters. The bar stays the only always-on chrome.

## Keyboard

The shell has no designated Menu, Close, or Close menu buttons.

- Super+Space opens the system menu.
- Escape closes the menu, steps Control back one level, then closes Control.
- Super+Q closes the focused application after that window has focus. vpr-wc does not close the shell.
- The Control chord opens and closes Control. The bar Control item does the same.
- Super+T opens the theme flyout.
- Super+A toggles the ASCII character wall of the current theme plate.
- Super+M toggles mute when a volume tool is present.
- Super+B cycles the bar face. Super+G, Super+K, Super+W, and Super+D choose Glyphs, Clock, Spaces, and Status.

## Control

Control is a compact 680×420 glass panel over the wallpaper, in the same neighbourhood as YaST’s control-center window. It is a desk panel, not a second toplevel and not a full-height sheet.

The panel follows the YaST control-center shape, drawn by the Blood desk:

- One search line. Typing filters rooms by name and keyword.
- Left: a compact room rail. This desk, Machine, Boot, Disk, Network, Software, People, Stop, and AI sit in Desk, Connect, Session, and Install. The selected room is filled. Up and Down move the selection.
- Right: Home when no room is open, otherwise the settings of the open room.
- Bottom: one status sentence.

Home is the landing after Escape from a room. It shows a short session summary from facts the desk already has, then shortcuts into This desk, Network, Software, and AI. Opening Control still selects This desk unless a room was requested. Letters type into the search line. Back is a room action. There is no Close button. Escape steps back, then closes Control. Keep, Revert, and Stage stay verbs on the setting pages that already use them. Display still stages for 15 seconds.

The panel uses the near-black glass already chosen for the NASA plates, consistent padding, and the dust-amber accent for the focused row. Printers, NFS, Samba, mail, and a sudoers editor stay out. Qt, GTK, libyui, ncurses, and Cockpit stay out.

See `docs/control-plan.md` for the rooms and the planners.
