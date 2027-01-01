# VapourOS Control Plan

One Ctrl+Space panel. Nine rooms. One search line. The panel plans and explains. Arch performs the effect.

Super+Space opens a system-wide menu. Check, stage, apply, install, and ISO download call `/usr/bin/vapour`. Control and Terminal stay on the menu. Lock and Power off call `/usr/bin/vapour-session`. Install to disk opens a terminal running `sudo vapour-install`. Escape closes the menu.

The paints stay the listed picker themes: Tadpole, Cliffs, Ultra deep, Mosslight, Stardust, and Lily Water. The NASA plates stay on `mosslight`, `stardust`, and `lilywater`. Radius 12, frost 14, glass Surface. Control is a 680×420 glass two-pane panel over the wallpaper: search, a grouped room rail, Home or the open room, and one status sentence. Heartbeat stays out of the picker. Theme id 4 stays unused. The bar label stays Control. See `docs/desktop-design.md`.

## Rooms

| Room | What the sentence answers |
| --- | --- |
| This desk | Theme, layout, display, power, gaming preset, session |
| Machine | Laptop or desktop, CPU vendor, disk class |
| Boot | First EAC failure, enrolment verdict |
| Disk | Install-layout planner; the disk is not written. Five snapshot slots |
| Network | Strict or local, DNS over TLS, kill switch |
| Software | One installer plan, and where an admitted update lands |
| People | PIN-try lockout waits, or the wait, and the clipboard refusal. This is not a session lock |
| Stop | Power off, halt, or reboot, with unmount first |
| AI | Default assistant Grok, optional model kinds, Odysseus off until asked. No key is stored and no weights are downloaded |

This desk keeps Look, Display, Power, Gaming, Session, About, Keys, Motion, and Radios. Display still stages for 15 seconds, then Keep or Revert. Power still reads `vapour-policy` and does not write sysctl. Heartbeat still refuses to replace Stardust.

Look sets the gap to none (0), tight (8), room (12), or wide (24), and can still step by four pixels. The clamp stays 0 through 64. The bar is Solid (32), Glass (28), Slim (26), or Hidden, on the top or the bottom edge. The fresh desk uses Slim. Look also turns the mark, workspaces, layout, clock, and Control items on or off. The visible bar follows those choices on the next frame. Border steps by one pixel up to 8. Radius steps by two up to 24. A tiled window is inset by the border. A fullscreen window, including the only window on a workspace, keeps the tile. Glass is the sheet surface. It does not sample the wallpaper. The session still does not take the DRM seat. The same values are a session card in `vapour-lang`: `compositor vapourwc` and `manager vapourwm`. A card that names another compositor is refused.

Escape steps back one level: a room, then the panel. Letters append to the search line while the panel is open. Backspace removes one letter. The line is key-fed text. It is not a new text field. Up and Down move the room selection.

## Search

Room search matches a case-insensitive prefix of one word in the room label or its keywords. An empty query lists all nine rooms. `ssh` and `firewall` resolve to Network only. `heartbeat` matches nothing. `hdr` resolves to This desk only: a prefix does not treat those letters as a hit inside `hardware`. `scene` resolves to Boot. `iso` resolves to Disk. `grok` and `ollama` resolve to AI.

`bar`, `border`, and `radius` resolve to This desk. `score_query` remains the subsequence score the installer uses. It is the same single-pass score as `vapour_index.fuzzy_score`. `vapour-control` keeps `caps: []`, so it does not depend on `vapour-index`. That package needs `Fs` and `Stdio`, which would exceed this ceiling. The score is copied for that reason.

Desk keywords omit `theme`, `snapshot`, and `splash`. The boot words are `scene`, `dissolve`, and `caption`.

## Installer

Software is one installer. The origins are Official (pacman), AUR, Flatpak, and AppImage. One staged plan holds one origin. Official names are not mixed with an AUR build, a Flatpak ref, or an AppImage.

The built-in seven (foot, gamescope, gamemode, steam, the portal, flatpak, firefox) search with no snapshot. AUR, Flatpak, and AppImage chips say "Catalogue not loaded." until a caller supplies a snapshot. The sheet does not fetch AUR or Flathub, and it does not keep a catalogue vector on the desk. A caller stages one row with `stage_origin`. `executed` stays false.

- AUR is one pkgbase plus the version the person saw. No version, or a second AUR package, is refused. The sentence is "Builds from a PKGBUILD. Nothing runs."
- Flatpak stages only when `is_safe` is true: filesystem closed, no X11, no device-all, Wayland and the portal on. The remote stays Flathub. `EXTRA_REMOTES` stays false.
- AppImage is one basename. A slash, `..`, or an empty name is refused. The destination is the constant `Applications`. The checksum fact is Match, Missing, or Mismatch, supplied by Arch. Blood does not hash the file. Mismatch is refused. Missing is refused unless the wish records that the person accepted an unnamed file. An already installed basename is the rollback name.
- A newer catalogue generation makes a Ready plan Outdated: "The catalogue changed. Stage again." The planner never sets Applied.

`CALLS_PACMAN`, `CALLS_FLATPAK`, `CALLS_MAKEPKG`, `RUNS_PKGBUILD`, `FETCHES_CATALOGUE`, `WRITES_APPIMAGE`, `LAUNCHES_APPIMAGE`, and `HASHES_FILE` stay false.

Software also has Sign in and Upload. Sign in starts `foot` running `vapour github login`, which starts host `gh auth login`. Upload opens `foot` with the GitHub menu. Nothing is pushed until the person runs `vapour github upload PATH OWNER/REPO --as LOGIN --confirm`. The sheet stores no token. Search `github` or `upload` opens Software.

## Network, boot, and stop

Network DNS uses the same stage, Keep, and Revert rhythm as display. The wish does not call systemd-resolved, networkd, or iwd. The default service is Quad9, with DNS over TLS except Off. The session window shows live Wi-Fi and Ethernet state on that room. Boot detection stays `/usr/bin/vapour-net`. In-session Bluetooth, Wi-Fi, Ethernet, and notifications live on the Radios section of this desk.

Boot answers from caller-supplied facts. The first EAC failure wins. `WRITES_EFI` and `SIGNS_VARIABLES` stay false. A Steam Deck enrolment says "Enrolment refused · Steam Deck".

Stop names Power off, Halt, or Reboot. Unmount is first. `asks_kexec` is false for every verb. `CALLS_REBOOT` stays false. The sheet does not reboot the machine.

People says "PIN tries clear" when the wrong count is zero. A clipboard secret is refused before it is read. `READS_SECRET_BYTES` and `STORES_KEYS` stay false.

An admitted update lands on `@update`.

## Keys and motion

Keys edits the 16-row bind table. The actions are Control, Lock, Terminal, Close, Focus next, Focus previous, Cycle layout, and Workspace 1 through 9. A chord is modifiers plus one key. An empty chord is refused, so Control and Lock cannot be cleared. Two rows cannot share a chord. There is no shell command in a binding. The session window installs the table, and `match_shortcut` reads that same table.

Motion names Open, Close, Move, Resize, Workspace, and Boot dissolve. Duration clamps to 0 through 1000 ms. Easing is Linear, Ease out, or Spring. Reduce Motion, a dark screen, or a game forces the effective duration to 0. The integer spring step is unchanged.

## HDR

Display stages a Plasma 6 image description: `wp_color_manager_v1` version 3. The frog color protocol is not used. Reference white defaults to 203 cd/m² and can be staged from 80 nits up to the caller-supplied peak. A reference above the peak is refused. MaxCLL or MaxFALL equal to the reference white is refused. HDR on uses BT.2020 primaries and PQ or HLG. UI surfaces stay sRGB. HDR off is sRGB / BT.709. Wide color without HDR is Display P3 with an sRGB transfer. Blood does not read EDID and does not program the HDMI infoframe. `OWNS_DRM_SEAT` stays false.

## Boot scene

Boot adds the four-stage scene: Firmware, Unlock, Services, Desktop. Hold clamps to 4000 ms. Dissolve clamps to 1000. The theme id stays the background theme. Plymouth is not used. The mkinitcpio preset does not name a splash bitmap. Early firmware has no Blood window. Firmware POST still belongs to the board. Once VapourOS draws, the session boot cinematic shows the theme sky on frames 0–2, then the full sky. Those frames carry no logo. The bar keeps the logo as chrome. Customisation is this loop.

## Install image

Disk stages `vapouros.iso` or a UKI. The name refuses a slash, `..`, and empty. The checksum fact comes from Arch. Blood does not hash. Mismatch is refused. Missing is refused unless the person accepted an unnamed file. The layout constants are `BOOTX64.EFI`, squashfs, and the three UKI paths in `packaging/arch/vapour.preset`. The live menu boots stock Arch `linux`. `RUNS_MKARCHISO` and `BUILDS_ISO` stay false. The media creator names `vapouros-2.0.0-x86_64.iso` for a Linux host and the same file for a Windows host. `SHIPS_WINDOWS_WRITER` stays false. A safe stick says "image ready · USB safe · not written". `executed` stays false. `WRITES_DISK` and `CALLS_DD` stay false. Polkit stays required. An AI skill forces `initiated_by_agent`, so the agent sentence is "agent refused · not written". The person's Stage button may leave that flag false. The write still does not run from Blood.

## Skills

`vapour-agent-tools` has five skills: set bind, set motion, set boot, set HDR, and stage image. Each calls the planner the sheet calls. They run only when an AI is installed, the person asked, the surface is not a game or protected, the area is not encryption, LUKS, keys, polkit, history, or signatures, and the granted caps cover the need. With no AI, the wish is unchanged. A refused HDR value returns the previous output. The image skill forces an unattended agent even when the ask is allowed.

## Copy

`Suite` and `StagedMark` are `Copy`. The desk updates with a struct copy on every message, so the search line and the staged package name live in 64-byte buffers rather than `str`. Those two structs are wider than the 64-byte copy limit (`Suite` is 208 bytes, `StagedMark` is 88). `blood-lint.json` allows `large_copy_struct` so the desk can keep copying them. Dropping `Copy` would move the desk out of every read parameter.

## Left out

Printers, scanners, NFS, Samba, mail, a DNS server, NTP, AppArmor, Xen, a certificate authority, and a sudoers editor are not rooms. The sheet does not emit an nft ruleset, match PCI IDs, name snapshots from a clock, or probe the live machine.
