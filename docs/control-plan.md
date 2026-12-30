# VapourOS Control Plan

One Ctrl+Space sheet. Eight rooms. One search line. The sheet plans and explains. Arch performs the effect.

The paints stay the four picker themes. Radius 12, frost 14, glass Surface. The sheet is 640px wide and the full height of the session canvas. Heartbeat stays out of the picker. Theme id 4 stays unused.

## Rooms

| Room | What the sentence answers |
| --- | --- |
| This desk | Theme, layout, display, power, gaming preset, session |
| Machine | Laptop or desktop, CPU vendor, disk class |
| Boot | First EAC failure, enrolment verdict |
| Disk | Install layout, five snapshot slots |
| Network | Strict or local, DNS over TLS, kill switch |
| Software | One installer plan, and where an admitted update lands |
| People | Free lock tries, or the wait, and the clipboard refusal |
| Stop | Power off, halt, or reboot, with unmount first |

This desk keeps today's Look, Display, Power, Gaming, Session, and About sections. Display still stages for 15 seconds, then Keep or Revert. Power still reads `vapour-policy` and does not write sysctl. Heartbeat still refuses to replace Stardust.

Escape steps back one level: a room, then the sheet. Letters append to the search line while the sheet is open. Backspace removes one letter. The line is key-fed text. It is not a new text field.

## Search

`score_query` is the same single-pass subsequence score as `vapour_index.fuzzy_score`. `vapour-control` keeps `caps: []`, so it does not depend on `vapour-index`. That package needs `Fs` and `Stdio`, which would exceed this ceiling. The score is copied for that reason.

An empty query lists all eight rooms. `ssh` and `firewall` resolve to Network only. `heartbeat` matches nothing. Desk keywords omit `theme` and `snapshot`, because those letters would make `ssh` match the wrong room.

## Installer

Software is one installer. The origins are Official (pacman), AUR, Flatpak, and AppImage. One staged plan holds one origin. Official names are not mixed with an AUR build, a Flatpak ref, or an AppImage.

The built-in seven (foot, gamescope, gamemode, steam, the portal, flatpak, firefox) search with no snapshot. AUR, Flatpak, and AppImage chips say "Catalogue not loaded." until a caller supplies a snapshot. The sheet does not fetch AUR or Flathub, and it does not keep a catalogue vector on the desk. A caller stages one row with `stage_origin`. `executed` stays false.

- AUR is one pkgbase plus the version the person saw. No version, or a second AUR package, is refused. The sentence is "Builds from a PKGBUILD. Nothing runs."
- Flatpak stages only when `is_safe` is true: filesystem closed, no X11, no device-all, Wayland and the portal on. The remote stays Flathub. `EXTRA_REMOTES` stays false.
- AppImage is one basename. A slash, `..`, or an empty name is refused. The destination is the constant `Applications`. The checksum fact is Match, Missing, or Mismatch, supplied by Arch. Blood does not hash the file. Mismatch is refused. Missing is refused unless the wish records that the person accepted an unnamed file. An already installed basename is the rollback name.
- A newer catalogue generation makes a Ready plan Outdated: "The catalogue changed. Stage again." The planner never sets Applied.

`CALLS_PACMAN`, `CALLS_FLATPAK`, `CALLS_MAKEPKG`, `RUNS_PKGBUILD`, `FETCHES_CATALOGUE`, `WRITES_APPIMAGE`, `LAUNCHES_APPIMAGE`, and `HASHES_FILE` stay false.

## Network, boot, and stop

Network DNS uses the same stage, Keep, and Revert rhythm as display. The wish does not call systemd-resolved, networkd, or iwd. The default service is Quad9, with DNS over TLS except Off.

Boot answers from caller-supplied facts. The first EAC failure wins. `WRITES_EFI` and `SIGNS_VARIABLES` stay false. A Steam Deck enrolment says "Enrolment refused · Steam Deck".

Stop names Power off, Halt, or Reboot. Unmount is first. `asks_kexec` is false for every verb. `CALLS_REBOOT` stays false. The sheet does not reboot the machine.

People says "lock clear" when the wrong count is zero. A clipboard secret is refused before it is read. `READS_SECRET_BYTES` and `STORES_KEYS` stay false.

An admitted update lands on `@update`.

## Copy

`Suite` and `StagedMark` are `Copy`. The desk updates with a struct copy on every message, so the search line and the staged package name live in 64-byte buffers rather than `str`. Those two structs are wider than the 64-byte copy limit (`Suite` is 208 bytes, `StagedMark` is 88). `blood-lint.json` allows `large_copy_struct` so the desk can keep copying them. Dropping `Copy` would move the desk out of every read parameter.

## Left out

Printers, scanners, NFS, Samba, mail, a DNS server, NTP, AppArmor, Xen, a certificate authority, and a sudoers editor are not rooms. The sheet does not emit an nft ruleset, match PCI IDs, name snapshots from a clock, or probe the live machine.
