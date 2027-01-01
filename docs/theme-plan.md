# VapourOS Theme Plan (Pure Blood · OKLCH / AgX)

One deep-space desk from boot to session, defined in [`packages/vapour-render/themes.blood`](../packages/vapour-render/themes.blood). The session window draws NASA/ESA JPEG plates with slow drift and crossfade — not a procedural galaxy renderer — plus boot, shutdown, and restart cinematics. Super+L locks the session. The PIN is checked with host crypt or the account authenticator.

## 1. Canonical Theme Naming

The shipped fresh desk uses **Tadpole galaxy** (`mosslight`): Hubble ACS plate UGC 10214 (Arp 188), release `heic0206a`. Cosmic cliffs and ultra deep field stay in the picker as alternates. Mosslight, Stardust, and Lily Water sit beside those skies. Super+T opens a thin flyout. Left, Right, Enter, and 1–6 switch the six listed themes. Escape dismisses the flyout. The flyout has no close or menu button.

### Three NASA sky plates (shown in picker)
| Theme | ID | Visual Archetype | Sky plate | Session motion |
| --- | --- | --- | --- | --- |
| **Tadpole galaxy** | `mosslight` | Galaxy (`ARCHETYPE_GALAXY`) | Hubble ACS Tadpole Galaxy UGC 10214 (`heic0206a`, natural colour) | **Default desk.** Slow JPEG drift and crossfade — not a GPU nebula shader |
| **Cosmic cliffs** | `stardust` | Galaxy (`ARCHETYPE_GALAXY`) | Webb NIRCam Cosmic Cliffs (representative IR colour) | Same plate motion |
| **Deep field** | `lilywater` | Galaxy (`ARCHETYPE_GALAXY`) | Hubble Ultra Deep Field (natural-colour composite) | Same plate motion |

### Restored themes beside the NASA skies
| Theme | ID | Visual Archetype | Plate | Session motion |
| --- | --- | --- | --- | --- |
| **Mosslight** | `moss` | Organic (`ARCHETYPE_ORGANIC`) | Dark moss forest. Slate `L=0.120`, aurora accent `H=152°` | Canopy drift |
| **Stardust** | `starlight` | Galaxy (`ARCHETYPE_GALAXY`) | Same Webb Cosmic Cliffs plate as Cliffs, with the older violet chrome `H=275°` | Same plate motion |
| **Lily Water** | `lily` | Monet (`ARCHETYPE_MONET`) | Water Lilies, 1906. Daylight canvas `L=0.955` | Pale ripple |

`stormglow` stays in the tree as an unlisted legacy slot (old storm art). It is not offered in the live sky picker.

The six theme names are Tadpole, Cliffs, Ultra deep, Mosslight, Stardust, and Lily Water. The three NASA plates stay on `mosslight`, `stardust`, and `lilywater`. Mosslight, Stardust, and Lily Water sit beside those skies. They do not reuse the NASA slugs and they do not replace the NASA plates.

Super+A redraws the active plate as an ASCII character wall. Look also offers Plate and ASCII. The converter downsamples the shipped JPEG, stretches luminance so dark NASA skies keep shade, marks strong edges with `|`, `-`, `/`, and `\`, and tints glyphs with the active theme ink. Lily Water inverts the ramp so the light desk stays pale. The photographic plate remains the default wallpaper, the cinematic, and the screensaver cover.

NASA chrome uses near-black ink and one restrained accent from the NASA palette (`H≈42°` dust amber), with a ≥50% bar scrim over busy nebula plates. Mosslight uses forest green, Stardust uses violet chrome, and Lily Water is the light desk. The default bar is the 26 px Slim strip. The bar mark is the transparent 512×512 PNG at `packages/vapour-render/logo-bar-512.png`, drawn from the even-stroke spiral cut in `mark-bar.svg`. Keyboard bar faces are Glyphs, Clock, Spaces, and Status. The bar shows workspace numbers 1 through 5. Other bar marks are shapes and symbols.

### Credit Theme (`listed_in_picker = false`)
Heartbeat stays out of the picker. Oxide was the Rust credit theme, and Rust is not a language of this tree.
| Theme | ID | Visual Archetype | Palette & Character | Voice-Reactive |
| --- | --- | --- | --- | --- |
| **Heartbeat** | `heartbeat` | Galaxy (`ARCHETYPE_GALAXY`) | Blood credit. Canvas `L=0.110`, crimson accent `H=22°`. Speech is a pulse, not a landscape pan | **Pulse** |

*Design rule:* no soft, featureless fog ovals. Scenes use fine ribbons, shafts of light, textured brush hairs, and sharp atmospheric horizons.

## 2. Legibility & OKLCH / AgX Guardrails
Enforced by `vapour_render.meets_oklch_legibility`:
- **Dark themes:** canvas $L \le 0.15$, body text $L \ge 0.85$.
- **Light themes:** Lily Water (`lily`) is the light picker theme. The NASA skies stay dark.
- **Accent discipline:** avoid the mid-lightness trap ($L \in [0.55, 0.65]$) on dynamic interactive chips.
- **Clear-glass chrome:** confined to shell surfaces (bar, dock, popovers) with a $\ge 35\%$ dark scrim over bright plates so worst-pixel WCAG 2.2 AA contrast ($\ge 4.5:1$ text, $\ge 3:1$ UI) always holds.
- **Tone mapping:** AgX view transforms (`Base`, `Golden`, `Punchy`) ahead of Wayland `color-management-v1`.

## 3. Five-State OLED & Power Governor
- **Active (AC):** $60\text{--}120\text{ Hz}$ full living scene (`100%` luminance).
- **Dim / Battery Eco:** $15\text{--}30\text{ Hz}$ (`70%` luminance).
- **Pixel Shift:** subtle static-chrome micro-shift (`65%` luminance).
- **Low-Hz Idle / Lock:** $1\text{--}5\text{ Hz}$ (`35%` luminance) or static baked plate under thermal throttle / Reduce Motion.
- **Fullscreen Game / Direct Scanout:** $0\text{ Hz}$ background shader pause (`OLED_ACTIVE` pass-through so games keep 100% GPU headroom).

## 4. Live Theme Bundles (Constellations TOML Format)
User and community themes ship as declarative TOML bundles (no executable code; custom animated applets stay in sandboxed `packages/applets-wasm/` with `allow_ffi: false`):
- `theme.toml`: `id`, `archetype`, `canvas_oklch`, `text_oklch`, `accent_oklch`, `scrim_percent`, `voice_reactive`, optional `.cube` LUT and FITS/EXR plate reference.
- Live-reloaded atomically on save with instant rollback if `meets_oklch_legibility` fails.

## 5. Blood-Drawn Stage Loop
`vapour-stage` walks one theme through firmware, unlock, services, and desktop. The stage theme id and the background theme id are the same value, including the theme carried by the boot handoff. Plymouth is not used. A fullscreen game sets the background rate to 0 Hz. Early stages draw at 30 Hz. The desktop draws at 60 Hz until the OLED governor takes over in the shell.
