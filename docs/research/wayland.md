# Wayland research for VapourWM and the desktop

Read on 28 December 2026 from source code and official pages. Omarchy was read as installed, version 4.6.3. The plan holds the decisions; this file holds the reasons. Check anything marked *reported* before relying on it.

## Licences: read this first

VapourOS is MIT.

| Project | Licence | What an agent may do |
| --- | --- | --- |
| Smithay, with `anvil` and `smallvil` | MIT | Use and adapt, keeping the notice |
| Omarchy, Umbriel | MIT | Adapt, keeping the notice |
| Hyprland | BSD-3-Clause | Adapt, keeping the notice |
| `xwayland-satellite` | MPL-2.0 | Ship as a separate program. Changes to its files stay MPL |
| Quickshell | LGPL-3.0 | Not used |
| **Niri, COSMIC's `cosmic-comp`, Jay** | **GPL-3.0** | Learn how they behave from their documents. **Never copy or translate their code** |

## The links to start from

| Source | Use |
| --- | --- |
| [Smithay's getting started guide](https://github.com/Smithay/smithay/blob/master/GETTING_STARTED.md) | Start here. Then `smallvil`, the smallest compositor, then `anvil`, the full example, which its authors say is not of production quality |
| [Smithay documentation for the main branch](https://smithay.github.io/smithay/) | Matches a pinned commit better than docs.rs |
| [docs.rs](https://docs.rs/crate/smithay/latest) | Released versions only. 0.7.1 is the newest, and the main branch has many breaking changes since |
| [Wayland protocol documentation](https://wayland.freedesktop.org/docs/html/ch04.html) and [the Wayland book](https://wayland-book.com/) | How clients and compositors talk |
| [Way Cooler's book](https://way-cooler.org/book/wayland_introduction.html) | The ideas only: a compositor is the display server and window manager in one. **Do not follow its code.** It uses `wlroots-rs`, archived in 2020; Way Cooler itself stopped in 2019 |

## Smithay: what is there and what is not

Smithay is a set of parts, not a framework. Its guide advises using a Git commit when many changes are unreleased, as now. Niri uses `907cdaa774f9d7d62a2767a4de98bd4c6780df12` (22 December 2026), so that commit has a large compositor testing it.

**There:** DRM, GBM, EGL, libinput, libseat and udev backends; a compositor for hardware planes with direct scanout; VRR; 10-bit pixel formats; explicit sync (`drm_syncobj`); dma-buf; DRM lease; `fifo` and `commit_timing`; `content_type`; layer shell; session lock; input methods; tablets; gestures; pointer constraints; image capture; data control; security context.

**Not there.** A search of that commit finds nothing for these, so each is our own work:

| Missing | What it takes |
| --- | --- |
| Tearing | The `tearing_control_v1` protocol, and an asynchronous page flip. `page_flip` in Smithay's atomic surface has no such option, so Smithay needs a patch. The kernel reports support as `DRM_CAP_ATOMIC_ASYNC_PAGE_FLIP` |
| HDR and colour management | The `color_management_v1` protocol, HDR metadata on the connector, and a renderer that mixes colours correctly. Smithay draws with OpenGL ES or on the processor |
| `output_management`, `ext_workspace`, `gamma_control` | Protocol code only |

HDR is the largest risk in stage 7. Jay is written in Rust without Smithay and has HDR, tearing and explicit sync, but its manual says that HDR needs its Vulkan renderer. No compositor on Smithay that was read has tearing or HDR: not Niri, not `cosmic-comp`.

Smithay's policy strongly advises against AI-written contributions and asks that AI is not used in its issues or pull requests. Agents send nothing there.

## Compositors

| Compositor | Built on | Worth learning |
| --- | --- | --- |
| Niri | Rust, Smithay | Layout behaviour, frame timing, tests |
| `cosmic-comp` | Rust, Smithay | One thread for each screen, so a slow one does not hold up the rest. Shell and compositor are separate programs |
| Jay | Rust, own code | Proof that tearing, HDR and explicit sync work in Rust. Every query has JSON output |
| Umbriel | C++, wlroots | Says *why* direct scanout is off, and counts frames that used it |
| Hyprland | C++, own code | Looks, animations, window rules, live settings |

### From Niri's design notes

[Principles](https://github.com/YaLTeR/niri/blob/main/docs/wiki/Development:-Design-Principles.md), [redraw loop](https://github.com/YaLTeR/niri/blob/main/docs/wiki/Development:-Redraw-Loop.md), [animation timing](https://github.com/YaLTeR/niri/blob/main/docs/wiki/Development:-Animation-Timing.md).

- The focused window never moves by itself. In a scrolling layout, a new window does not resize others.
- Actions take effect at once. The animation follows, and input goes to the final place without waiting for it.
- Effects that are off cost nothing. An effect that is always on must not stop direct scanout or redraw each frame.
- Each screen has a small state machine: idle, queued, waiting for the screen. When nothing changed, a timer stands in for the screen, or programs redraw without limit.
- One clock for all animation. It gives the same time throughout one event, can be set to the moment the frame will be seen, and is set by hand in tests.
- Tests run a real server and test clients in one process, with no display.
- `xwayland-satellite` starts when the first X11 program connects, and is started again if it dies.

### From Umbriel

Its [display notes](https://docs.noctalia.dev/umbriel/display-features/) list the reasons that stop direct scanout: more than one surface visible, an effect, a colour conversion, a capture, a cropped or rotated window, a mode change, a cursor drawn in software, or a refusal by the driver. `vapour gaming check` should name the same kinds of reason.

## Omarchy

Omarchy is Hyprland, one Quickshell process for the whole desktop, and several hundred commands, on Arch.

| What it does | What VapourOS takes from it |
| --- | --- |
| Shipped defaults load first and the user's small files after, so updates never rewrite the user's files | The layers in appendix S |
| Every part of the shell is a plugin with a manifest, even its own | Appendix S. Ours are also sandboxed; its plugins run inside the shell |
| Bar, lock screen and permission prompt share one process. Its restart command has to refuse while the screen is locked | Lock screen and prompts are separate programs |
| Covers hide the start, restart and shutdown of the shell. The start cover's progress is invented, as nothing reports the real figure | Appendix U does this with real progress. A restarting shell keeps a still picture until the new one is ready |
| Tearing is off for everyone. Its notes say asynchronous flips fail on Intel `i915` with full-screen VRR and freeze games | Fall back to a normal flip at the first failure, for that screen, and say so |
| Games are marked with one tag, from `content_type`, from window classes such as `steam_app_123`, and from `SteamGameId` in the process, because most games run through Xwayland and never declare themselves | The same three signs. Browsers and terminals started by a game inherit `SteamGameId`, so leave them out |
| While a game has focus: the touchpad keeps working during typing, an idle cursor hides, and the screen stays on | The same, undone when focus leaves |
| Finds NVIDIA cards from `sysfs`, as `lspci` wakes a sleeping card and is slow | `vapour-hwscan` never wakes a sleeping card |
| Sets NVIDIA video variables only if NVIDIA drives the screen, and uses OpenGL for GTK 4 there because of blank windows | Profiles in appendix F. Test again before copying, as drivers change |
| Gives systemd and D-Bus the session's variables before it starts anything; slow helpers wait for the first frame | Session start in appendix E |
| Hundreds of one-off migration scripts | A cost to avoid. Settings have a version, and layers mean that fewer files need changing |
| Commands that let an agent look at its own work | `vapour ai look` |

## Other systems

| System | What it adds | Lesson |
| --- | --- | --- |
| CachyOS | Hyprland and Niri choices, both with the Noctalia shell; tuned kernels | An update that shipped a Noctalia 5 beta is [reported](https://github.com/CachyOS/cachyos-niri-noctalia/issues/31) to have broken an existing Niri desktop. Never change a user's shell version without a snapshot and a way back |
| Garuda | Hyprland edition, Btrfs snapshots, maintenance tools | Snapshots before every change |
| ArchRiot | Began as a fork of Omarchy; its installer can roll back | The same |
| KooL's Arch-Hyprland, HyDE | Scripts and settings on top of Arch | Scripts that edit a live system drift apart from each other. An image does not |

The descriptions of Garuda, ArchRiot and KooL come from [It's FOSS](https://itsfoss.com/hyprland-distros/), not from their code. HyDE was only seen in search results.

**What none of them offers:** a compositor, shell and system designed together. They join separate projects, and much of their code smooths over the joins. That is the reason to build VapourWM, and also its cost.
